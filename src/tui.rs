use crate::{
    config::{self, number, string},
    download,
    media::{self, Pipeline},
    queue::Queue,
    settings, storage,
};
use anyhow::{Context, Result, ensure};
use crossterm::{
    event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers},
    execute,
    terminal::{self, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    Terminal,
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, List, ListItem, ListState, Paragraph, Tabs, Wrap},
};
use serde_json::{Value, json};
use std::{
    io::{self, IsTerminal, Write},
    path::PathBuf,
    sync::OnceLock,
    time::Duration,
};

struct TerminalGuard;
impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = terminal::disable_raw_mode();
        let _ = execute!(io::stdout(), LeaveAlternateScreen, crossterm::cursor::Show);
    }
}
#[derive(Clone)]
struct Action {
    command: &'static str,
    ru: &'static str,
    en: &'static str,
    category: usize,
}
fn actions() -> Vec<Action> {
    vec![
        Action {
            command: "theme",
            ru: "Сменить тему",
            en: "Change theme",
            category: 2,
        },
        Action {
            command: "clear-history",
            ru: "Очистить историю",
            en: "Clear history",
            category: 2,
        },
        Action {
            command: "download",
            ru: "Скачать видео",
            en: "Download video",
            category: 0,
        },
        Action {
            command: "playlist",
            ru: "Скачать плейлист",
            en: "Download playlist",
            category: 0,
        },
        Action {
            command: "audio-download",
            ru: "Скачать аудио",
            en: "Download audio",
            category: 0,
        },
        Action {
            command: "thumbnail",
            ru: "Скачать обложку",
            en: "Download thumbnail",
            category: 0,
        },
        Action {
            command: "convert",
            ru: "Конвертация",
            en: "Convert",
            category: 1,
        },
        Action {
            command: "trim",
            ru: "Обрезка",
            en: "Trim",
            category: 1,
        },
        Action {
            command: "aspect",
            ru: "Соотношение сторон",
            en: "Aspect ratio",
            category: 1,
        },
        Action {
            command: "mux",
            ru: "Добавить дорожки",
            en: "Mux tracks",
            category: 1,
        },
        Action {
            command: "demux",
            ru: "Извлечь дорожку",
            en: "Demux track",
            category: 1,
        },
        Action {
            command: "concat",
            ru: "Склейка",
            en: "Concatenate",
            category: 1,
        },
        Action {
            command: "filter",
            ru: "Фильтры",
            en: "Filters",
            category: 1,
        },
        Action {
            command: "audio",
            ru: "Обработка звука",
            en: "Audio processing",
            category: 1,
        },
        Action {
            command: "subtitle",
            ru: "Субтитры",
            en: "Subtitles",
            category: 1,
        },
        Action {
            command: "metadata",
            ru: "Метаданные",
            en: "Metadata",
            category: 1,
        },
        Action {
            command: "scale",
            ru: "Размер кадра",
            en: "Scale",
            category: 1,
        },
        Action {
            command: "fps",
            ru: "Частота кадров",
            en: "Frame rate",
            category: 1,
        },
        Action {
            command: "stabilize",
            ru: "Стабилизация",
            en: "Stabilize",
            category: 1,
        },
        Action {
            command: "size",
            ru: "Экспорт в заданный размер",
            en: "Export to size",
            category: 1,
        },
        Action {
            command: "ranges",
            ru: "Фрагменты / звуковая волна",
            en: "Ranges / waveform",
            category: 1,
        },
        Action {
            command: "editor",
            ru: "Универсальный редактор",
            en: "Universal editor",
            category: 1,
        },
        Action {
            command: "pipeline",
            ru: "Цепочка операций",
            en: "Pipeline",
            category: 1,
        },
        Action {
            command: "batch",
            ru: "Пакетная обработка",
            en: "Batch processing",
            category: 1,
        },
        Action {
            command: "probe",
            ru: "Информация о файле",
            en: "Inspect file",
            category: 1,
        },
        Action {
            command: "queue",
            ru: "Очередь задач",
            en: "Task queue",
            category: 2,
        },
        Action {
            command: "history",
            ru: "История",
            en: "History",
            category: 2,
        },
        Action {
            command: "settings",
            ru: "Настройки",
            en: "Settings",
            category: 2,
        },
        Action {
            command: "doctor",
            ru: "Проверить зависимости",
            en: "Check dependencies",
            category: 2,
        },
        Action {
            command: "library",
            ru: "Папка загрузок",
            en: "Download library",
            category: 2,
        },
        Action {
            command: "presets",
            ru: "Сохранённые наборы",
            en: "Saved presets",
            category: 2,
        },
    ]
}
#[derive(Clone)]
struct Field {
    key: String,
    kind: String,
    value: String,
}
impl Field {
    fn takes_text(&self, action: &str) -> bool {
        self.kind != "bool"
            && (matches!(
                self.key.as_str(),
                "http_chunk_size" | "concurrent_fragments" | "bg_queue_max"
            ) || field_choices(action, &self.key).is_empty())
    }

    fn secret(&self) -> bool {
        self.key.contains("password") || self.key == "proxy_url"
    }

    fn toggle(&mut self) {
        self.value = (self.value != "true").to_string();
    }
}

#[derive(Clone)]
struct TextInput {
    characters: Vec<char>,
    cursor: usize,
    reveal_secret: bool,
}

impl TextInput {
    fn new(value: &str) -> Self {
        let characters: Vec<_> = value.chars().collect();
        let cursor = characters.len();
        Self {
            characters,
            cursor,
            reveal_secret: false,
        }
    }

    fn move_word_left(&mut self) {
        while self.cursor > 0 && self.characters[self.cursor - 1].is_whitespace() {
            self.cursor -= 1;
        }
        while self.cursor > 0 && !self.characters[self.cursor - 1].is_whitespace() {
            self.cursor -= 1;
        }
    }

    fn move_word_right(&mut self) {
        while self.cursor < self.characters.len()
            && !self.characters[self.cursor].is_whitespace()
        {
            self.cursor += 1;
        }
        while self.cursor < self.characters.len()
            && self.characters[self.cursor].is_whitespace()
        {
            self.cursor += 1;
        }
    }

    fn insert_text(&mut self, text: &str) {
        for character in text.chars() {
            if character == '\n' || character == '\r' {
                continue;
            }
            self.characters.insert(self.cursor, character);
            self.cursor += 1;
        }
    }

    fn key(&mut self, key: KeyEvent) {
        let control = key.modifiers.contains(KeyModifiers::CONTROL);
        match key.code {
            KeyCode::Left if control => self.move_word_left(),
            KeyCode::Right if control => self.move_word_right(),
            KeyCode::Left => self.cursor = self.cursor.saturating_sub(1),
            KeyCode::Right => self.cursor = (self.cursor + 1).min(self.characters.len()),
            KeyCode::Home => self.cursor = 0,
            KeyCode::End => self.cursor = self.characters.len(),
            KeyCode::Char('a') if control => self.cursor = 0,
            KeyCode::Char('e') if control => self.cursor = self.characters.len(),
            KeyCode::Char('t') if control => self.reveal_secret = !self.reveal_secret,
            KeyCode::Char('w') if control => {
                let start = self.cursor;
                self.move_word_left();
                self.characters.drain(self.cursor..start);
            }
            KeyCode::Char('v') if control => {
                if let Ok(mut clipboard) = arboard::Clipboard::new()
                    && let Ok(text) = clipboard.get_text()
                {
                    self.insert_text(&text);
                }
            }
            KeyCode::Backspace if self.cursor > 0 => {
                self.cursor -= 1;
                self.characters.remove(self.cursor);
            }
            KeyCode::Delete if self.cursor < self.characters.len() => {
                self.characters.remove(self.cursor);
            }
            KeyCode::Char('u') if control => {
                self.characters.clear();
                self.cursor = 0;
            }
            KeyCode::Char(character) if !control && !key.modifiers.contains(KeyModifiers::ALT) => {
                self.characters.insert(self.cursor, character);
                self.cursor += 1;
            }
            _ => {}
        }
    }
}

struct Choice {
    values: Vec<String>,
    selected: usize,
}
impl Choice {
    fn new(mut values: Vec<String>, current: &str) -> Self {
        let selected = match values.iter().position(|value| value == current) {
            Some(index) => index,
            None => {
                values.push(current.to_string());
                values.len() - 1
            }
        };
        Self { values, selected }
    }
}
struct DownloadWizard {
    command: String,
    step: usize,
    mode: String,
    values: Value,
    preset_choice: Option<Choice>,
}

#[derive(Clone)]
struct Form {
    title: String,
    action: String,
    fields: Vec<Field>,
    selected: usize,
    section: Option<usize>,
    input: Option<TextInput>,
}
impl Form {
    fn visible_fields(&self) -> Vec<usize> {
        self.fields
            .iter()
            .enumerate()
            .filter(|(_, field)| {
                self.section
                    .is_none_or(|section| download_section(&field.key) == section)
            })
            .map(|(index, _)| index)
            .collect()
    }
}

const DOWNLOAD_SECTIONS: [(&str, &str); 5] = [
    ("Файлы", "Files"),
    ("Видео и звук", "Video & audio"),
    ("Субтитры", "Subtitles"),
    ("Сеть", "Network"),
    ("Дополнительно", "Advanced"),
];

fn download_section(key: &str) -> usize {
    match key {
        "url" | "download_mode" | "preset_name" | "output_dir" | "output_template"
        | "windows_filenames" | "restrict_filenames" | "force_overwrite" | "no_mtime"
        | "use_archive" => 0,
        "quality" | "video_preset" | "vcodec" | "fps_limit" | "audio_only" | "audio_format"
        | "audio_quality" | "thumbnail_format" | "custom_ext" | "custom_flags" => 1,
        "subs_enabled" | "auto_subs" | "embed_subs" | "sub_langs" => 2,
        "http_chunk_size"
        | "concurrent_fragments"
        | "retries"
        | "ratelimit"
        | "cookies_mode"
        | "cookies_browser"
        | "cookies_file"
        | "proxy_mode"
        | "proxy_url"
        | "geobypass"
        | "video_password"
        | "live_start" => 3,
        _ => 4,
    }
}

fn cycle_section(current: usize, count: usize, key: KeyCode) -> usize {
    let offset = if key == KeyCode::BackTab {
        count - 1
    } else {
        1
    };
    (current + offset) % count
}

fn draw_sections(
    frame: &mut ratatui::Frame,
    area: Rect,
    titles: &[(&str, &str)],
    selected: usize,
    russian: bool,
    highlight: Style,
) -> Rect {
    let height = area.height.min(1);
    let tabs = Rect::new(area.x, area.y, area.width, height);
    let content = Rect::new(area.x, area.y + height, area.width, area.height - height);
    let titles: Vec<_> = titles
        .iter()
        .map(|&(ru, en)| if russian { ru } else { en })
        .collect();
    let width = titles
        .iter()
        .map(|title| title.chars().count() + 2)
        .sum::<usize>()
        + titles.len().saturating_sub(1);
    if width <= usize::from(tabs.width) {
        frame.render_widget(
            Tabs::new(titles)
                .select(selected)
                .highlight_style(highlight),
            tabs,
        );
    } else {
        frame.render_widget(
            Paragraph::new(Line::from(vec![
                Span::raw(" ‹ "),
                Span::styled(titles[selected], highlight),
                Span::raw(" › "),
            ])),
            tabs,
        );
    }
    content
}

#[derive(Default)]
struct Editor {
    pipeline: Pipeline,
    undo: Vec<Pipeline>,
    redo: Vec<Pipeline>,
    name: String,
}
impl Editor {
    fn path(&self) -> PathBuf {
        config::directory().join(format!("{}_draft.json", self.name))
    }
    fn save(&self) -> Result<()> {
        storage::write_json(&self.path(), &self.pipeline)
    }
    fn capture(&mut self) {
        self.undo.push(self.pipeline.clone());
        if self.undo.len() > 100 {
            self.undo.remove(0);
        }
        self.redo.clear();
    }
    fn move_history(&mut self, redo: bool) -> Result<()> {
        let (source, destination) = if redo {
            (&mut self.redo, &mut self.undo)
        } else {
            (&mut self.undo, &mut self.redo)
        };
        if let Some(previous) = source.pop() {
            destination.push(self.pipeline.clone());
            self.pipeline = previous;
            self.save()?;
        }
        Ok(())
    }
}
struct Ranges {
    input: String,
    cursor: f64,
    start: Option<f64>,
    duration: f64,
    fps: f64,
    ranges: Vec<(f64, f64)>,
    undo: Vec<Vec<(f64, f64)>>,
    redo: Vec<Vec<(f64, f64)>>,
    wave: Vec<f64>,
}
impl Ranges {
    fn path(&self) -> PathBuf {
        let mut hash = 0_u64;
        for byte in self.input.bytes() {
            hash = hash.wrapping_mul(31).wrapping_add(u64::from(byte));
        }
        config::directory().join(format!("ranges_{hash:x}.json"))
    }
    fn save(&self) -> Result<()> {
        storage::write_json(
            &self.path(),
            &json!({"input":self.input,"ranges":self.ranges}),
        )?;
        let ranges: Vec<Value> = self
            .ranges
            .iter()
            .map(|(start, end)| json!({"start":start,"end":end}))
            .collect();
        storage::write_json(
            &config::directory().join("ranges_draft.json"),
            &json!({"Path":self.input,"Ranges":ranges}),
        )
    }
    fn capture(&mut self) {
        self.undo.push(self.ranges.clone());
        self.redo.clear();
    }
}
struct Picker {
    directory: PathBuf,
    entries: Vec<PathBuf>,
    selected: usize,
}
impl Picker {
    fn read(directory: PathBuf) -> Result<Self> {
        let mut entries = std::fs::read_dir(&directory)?
            .map(|entry| entry.map(|e| e.path()))
            .collect::<std::io::Result<Vec<_>>>()?;
        entries.sort_by_key(|path| {
            (
                !path.is_dir(),
                path.file_name().unwrap_or_default().to_os_string(),
            )
        });
        Ok(Self {
            directory,
            entries,
            selected: 0,
        })
    }
}
struct App {
    cfg: Value,
    queue: Queue,
    tab: usize,
    selected: usize,
    screen: String,
    text: String,
    title: String,
    form: Option<Form>,
    download_wizard: Option<DownloadWizard>,
    palette: Option<String>,
    palette_selected: usize,
    editor: Editor,
    ranges: Option<Ranges>,
    task: Option<u64>,
    scroll: u16,
    quit: bool,
    confirm: Option<String>,
    picker: Option<Picker>,
    choice: Option<Choice>,
    error: Option<String>,
    history_query: String,
    history_cache: Option<Vec<Value>>,
    presets_cache: Option<Vec<Value>>,
    settings: settings::Navigation,
}
impl App {
    fn new(cfg: Value, queue: Queue) -> Self {
        Self {
            cfg,
            queue,
            tab: 0,
            selected: 0,
            screen: "home".into(),
            text: String::new(),
            title: String::new(),
            form: None,
            download_wizard: None,
            palette: None,
            palette_selected: 0,
            editor: Editor::default(),
            ranges: None,
            task: None,
            scroll: 0,
            quit: false,
            confirm: None,
            picker: None,
            choice: None,
            error: None,
            history_query: String::new(),
            history_cache: None,
            presets_cache: None,
            settings: settings::Navigation::default(),
        }
    }

    fn invalidate_history(&mut self) {
        self.history_cache = None;
    }

    fn invalidate_presets(&mut self) {
        self.presets_cache = None;
    }

    fn select_tab(&mut self, tab: usize) {
        self.tab = tab;
        self.selected = 0;
        self.screen = if tab == 2 { "settings" } else { "home" }.into();
    }
    fn edit_setting(&mut self, key: &str) -> Result<()> {
        if key == "reset" {
            self.confirm = Some("reset-settings".into());
            return Ok(());
        }
        if self.cfg[key].is_boolean() {
            let mut updated = self.cfg.clone();
            updated[key] = json!(!config::boolean(&self.cfg, key));
            config::save(&updated)?;
            self.cfg = updated;
            return Ok(());
        }
        let fields = settings::edit_keys(key)
            .into_iter()
            .map(|key| {
                Self::field(
                    key,
                    if self.cfg[key].is_number() {
                        "int"
                    } else {
                        "string"
                    },
                    self.cfg[key].clone(),
                )
            })
            .collect();
        self.form(&settings::label(&self.cfg, key), "setting", fields);
        if let Some(form) = &self.form {
            let field = &form.fields[0];
            if field.takes_text(&form.action) {
                self.form.as_mut().unwrap().input = Some(TextInput::new(&field.value));
            } else {
                let choices = field_choices(&form.action, &field.key);
                if !choices.is_empty() {
                    self.choice = Some(Choice::new(choices, &field.value));
                }
            }
        }
        Ok(())
    }
    fn ru(&self) -> bool {
        string(&self.cfg, "language").starts_with("ru")
    }
    fn tr<'a>(&self, ru: &'a str, en: &'a str) -> &'a str {
        if self.ru() { ru } else { en }
    }
    fn field_label(&self, action: &str, key: &str) -> String {
        if action == "setting" {
            settings::label(&self.cfg, key)
        } else {
            setting_label(key, self.ru()).into()
        }
    }
    fn message(&mut self, title: &str, text: String) {
        self.title = title.into();
        self.text = text;
        self.screen = "text".into();
        self.scroll = 0;
    }
    fn field(key: &str, kind: &str, value: Value) -> Field {
        Field {
            key: key.into(),
            kind: kind.into(),
            value: if let Some(text) = value.as_str() {
                text.into()
            } else if value.is_null() {
                String::new()
            } else {
                value.to_string()
            },
        }
    }
    fn form(&mut self, title: &str, action: &str, fields: Vec<Field>) {
        self.form = Some(Form {
            title: title.into(),
            action: action.into(),
            fields,
            selected: 0,
            section: None,
            input: None,
        });
    }
    fn open(&mut self, command: &str) -> Result<()> {
        self.selected = 0;
        self.scroll = 0;
        self.task = None;
        match command {
            "queue" => self.screen = "queue".into(),
            "history" => {
                self.invalidate_history();
                self.screen = "history".into();
            }
            "theme" => self.form(
                self.tr("Тема", "Theme"),
                "theme",
                vec![Self::field("theme", "string", self.cfg["theme"].clone())],
            ),
            "clear-history" => self.confirm = Some("clear-history".into()),
            "doctor" => self.message(
                self.tr("Зависимости", "Dependencies"),
                serde_json::to_string_pretty(&crate::cli::dependencies(&self.cfg))?,
            ),
            "library" => self.message(
                self.tr("Загрузки", "Downloads"),
                serde_json::to_string_pretty(&crate::daemon::library(&self.cfg)?)?,
            ),
            "presets" => {
                self.invalidate_presets();
                self.screen = "presets".into();
            }
            "settings" => {
                self.tab = 2;
                self.screen = "settings".into();
                self.form = None;
            }
            "download" | "playlist" | "audio-download" | "thumbnail" => {
                let mut values = config::download_fields_for(&self.cfg);
                if self.cfg["preset_defaults"].is_object() {
                    config::merge(&mut values, &self.cfg["preset_defaults"])?;
                }
                values["url"] = json!("");
                values["output_dir"] = self.cfg["download_dir"].clone();
                values["preset_name"] = json!("");
                if command == "audio-download" {
                    values["audio_only"] = json!(true);
                }
                if command == "thumbnail" {
                    values["thumbnail_format"] = self.cfg["thumbnail_format"].clone();
                }
                self.download_wizard = Some(DownloadWizard {
                    command: command.into(),
                    step: 0,
                    mode: String::new(),
                    values,
                    preset_choice: None,
                });
                self.download_step()?;
            }
            "editor" | "pipeline" => {
                self.editor = Editor {
                    name: command.into(),
                    ..Default::default()
                };
                if self.editor.path().exists() {
                    self.confirm = Some("restore-editor".into());
                }
                self.screen = "editor".into();
            }
            "ranges" => self.form(
                self.tr("Фрагменты", "Ranges"),
                "open-ranges",
                vec![Self::field("input", "string", json!(""))],
            ),
            "batch" => self.form(
                self.tr("Пакетная обработка", "Batch"),
                "batch",
                vec![
                    Self::field("directory", "string", json!("")),
                    Self::field("output_dir", "string", json!("")),
                    Self::field("project", "string", json!("")),
                    Self::field("preset", "string", json!("standard_mp4")),
                    Self::field("skip_invalid", "bool", json!(false)),
                ],
            ),
            "probe" => self.form(
                self.tr("Информация о файле", "Inspect"),
                "probe",
                vec![Self::field("input", "string", json!(""))],
            ),
            "convert" => {
                let presets = config::convert_presets();
                self.form(
                    self.tr("Конвертация", "Convert"),
                    "convert",
                    vec![
                        Self::field("input", "string", json!("")),
                        Self::field("preset", "string", presets[0]["id"].clone()),
                        Self::field("output", "string", json!("")),
                    ],
                );
            }
            "size" => self.form(
                self.tr("Экспорт в размер", "Export size"),
                "size",
                vec![
                    Self::field("input", "string", json!("")),
                    Self::field("size_mb", "number", json!(50)),
                    Self::field("two_pass", "bool", json!(true)),
                    Self::field("output", "string", json!("")),
                ],
            ),
            other => self.operation_form(other, false)?,
        }
        Ok(())
    }
    fn operation_form(&mut self, kind: &str, editor: bool) -> Result<()> {
        let mut fields = Vec::new();
        if !editor {
            fields.push(Self::field("source", "string", json!("")));
            fields.push(Self::field("output", "string", json!("")));
        }
        let schema = config::schema();
        for (key, ty) in schema[kind].as_object().context("unknown operation")? {
            let default = match (kind, key.as_str()) {
                ("trim", "start") => json!("0"),
                ("trim", "end") => json!("5"),
                ("trim", "mode") => json!("reencode"),
                ("aspect", "ratio_w") => json!(9),
                ("aspect", "ratio_h") => json!(16),
                ("aspect", "mode") => json!("crop"),
                ("aspect", "size_preset") => json!("1080p"),
                ("demux", "stream_type") => json!("audio"),
                ("subtitle", "mode") => json!("burn"),
                ("scale", "width") => json!(1280),
                ("fps", "fps") => json!("30"),
                ("transcode", "container") => json!("mp4"),
                ("transcode", "vcodec") => json!("libx264"),
                ("transcode", "acodec") => json!("aac"),
                ("transcode", "crf") => json!("20"),
                _ => Value::Null,
            };
            fields.push(Self::field(key, ty.as_str().unwrap(), default));
        }
        self.form(
            kind,
            &if editor {
                format!("add:{kind}")
            } else {
                format!("media:{kind}")
            },
            fields,
        );
        Ok(())
    }
    fn enqueue(&mut self, pipeline: Pipeline, title: &str) -> Result<()> {
        let plan = media::build(&pipeline, &self.cfg)?;
        let id = self
            .queue
            .enqueue(plan, title, &pipeline.inputs.join(","), "")?;
        self.screen = "queue".into();
        self.task = Some(id);
        self.selected = self.queue.list().len().saturating_sub(1);
        Ok(())
    }
    fn download_step(&mut self) -> Result<()> {
        let wizard = self
            .download_wizard
            .as_mut()
            .context("download wizard is closed")?;
        let step = wizard.step;
        wizard.preset_choice = None;
        if step == 1 {
            let mut values = vec!["manual".into(), "create".into()];
            if let Some(presets) = self.cfg["download_presets"].as_array() {
                values.extend(presets.iter().map(|preset| string(preset, "id")));
            }
            let selected = values
                .iter()
                .position(|mode| mode == &wizard.mode)
                .unwrap_or(0);
            wizard.preset_choice = Some(Choice { values, selected });
            self.form = None;
            return Ok(());
        }

        let values = wizard.values.clone();
        let mode = wizard.mode.clone();
        let fields = match step {
            0 => vec![Self::field("url", "string", values["url"].clone())],
            2 => {
                let defaults = config::download_fields();
                let download_field = |key: &str, value: &Value| {
                    if let Some(default) = defaults[key].as_bool() {
                        let enabled = value
                            .as_bool()
                            .or_else(|| {
                                value
                                    .as_str()
                                    .and_then(|text| text.trim().parse::<bool>().ok())
                            })
                            .unwrap_or(default);
                        Self::field(key, "bool", json!(enabled))
                    } else {
                        let kind = if value.is_boolean() { "bool" } else { "string" };
                        Self::field(key, kind, value.clone())
                    }
                };
                let mut fields = Vec::new();
                if mode == "create" {
                    fields.push(Self::field(
                        "preset_name",
                        "string",
                        values["preset_name"].clone(),
                    ));
                }
                for key in [
                    "output_dir",
                    "quality",
                    "video_preset",
                    "audio_only",
                    "audio_format",
                    "http_chunk_size",
                ] {
                    fields.push(download_field(key, &values[key]));
                }
                for (key, value) in values.as_object().unwrap() {
                    if fields.iter().any(|field| field.key == *key)
                        || ["url", "preset_name", "download_mode"].contains(&key.as_str())
                    {
                        continue;
                    }
                    fields.push(download_field(key, value));
                }
                fields
            }
            _ => {
                let plan = self.download_plan(&values)?;
                let mut fields = vec![
                    Self::field("url", "string", values["url"].clone()),
                    Self::field("output_dir", "string", json!(plan.target)),
                    Self::field("download_mode", "string", json!(mode)),
                ];
                if mode == "create" {
                    fields.push(Self::field(
                        "preset_name",
                        "string",
                        values["preset_name"].clone(),
                    ));
                }
                // Include every selected parameter; secrets use the same masking as other forms.
                for (key, value) in values.as_object().unwrap() {
                    if config::download_fields().get(key).is_some() || key == "thumbnail_format" {
                        let kind = if value.is_boolean() { "bool" } else { "string" };
                        fields.push(Self::field(key, kind, value.clone()));
                    }
                }
                fields
            }
        };
        let title = match step {
            0 => "1/4 — URL",
            2 => self.tr("3/4 — Параметры", "3/4 — Parameters"),
            _ => self.tr("4/4 — Проверка и запуск", "4/4 — Review and start"),
        };
        self.form(title, "download-wizard", fields);
        if step >= 2 {
            let form = self.form.as_mut().unwrap();
            form.section = Some(0);
            form.selected = form.visible_fields()[0];
        }
        Ok(())
    }

    fn download_plan(&self, values: &Value) -> Result<media::Plan> {
        let wizard = self
            .download_wizard
            .as_ref()
            .context("download wizard is closed")?;
        let format = string(values, "thumbnail_format");
        download::build(
            &string(values, "url"),
            values,
            &self.cfg,
            &string(values, "output_dir"),
            wizard.command == "playlist",
            if wizard.command == "thumbnail" {
                Some(format.as_str())
            } else {
                None
            },
        )
    }

    fn advance_download(&mut self, values: &Value) -> Result<()> {
        let wizard = self
            .download_wizard
            .as_ref()
            .context("download wizard is closed")?;
        let step = wizard.step;
        let mut updated = wizard.values.clone();
        if step != 3 {
            config::merge(&mut updated, values)?;
        }
        let mut mode = wizard.mode.clone();
        if step == 0 {
            let url = string(&updated, "url").trim().to_string();
            let parsed = reqwest::Url::parse(&url).context("Enter a valid HTTP(S) URL")?;
            ensure!(
                ["http", "https"].contains(&parsed.scheme()) && parsed.host_str().is_some(),
                "Enter a valid HTTP(S) URL"
            );
            updated["url"] = json!(url);
        } else if step == 1 {
            mode = string(&updated, "download_mode");
            ensure!(
                !mode.is_empty(),
                "Select an existing preset, create, or manual"
            );
            if mode != wizard.mode {
                let mut initial = config::download_fields_for(&self.cfg);
                if mode == "manual" {
                    // Manual setup starts with clean fields, without a saved download preset.
                    initial["video_preset"] = json!("default");
                } else if mode == "create" {
                    if self.cfg["preset_defaults"].is_object() {
                        config::merge(&mut initial, &self.cfg["preset_defaults"])?;
                    }
                } else {
                    let preset = self.cfg["download_presets"]
                        .as_array()
                        .and_then(|presets| {
                            presets.iter().find(|preset| string(preset, "id") == mode)
                        })
                        .context("Select an existing preset, create, or manual")?;
                    config::merge(&mut initial, &preset["fields"])?;
                }
                if wizard.command == "audio-download" {
                    initial["audio_only"] = json!(true);
                }
                config::merge(&mut updated, &initial)?;
            }
        } else if step == 2 {
            if mode == "create" {
                ensure!(
                    !string(&updated, "preset_name").trim().is_empty(),
                    "Preset name is required"
                );
            }
            self.download_plan(&updated)?;
        } else {
            let plan = self.download_plan(&updated)?;
            if mode == "create" {
                let mut fields = json!({});
                for (key, value) in updated.as_object().unwrap() {
                    if config::download_fields().get(key).is_some()
                        || ["custom_ext", "custom_flags"].contains(&key.as_str())
                    {
                        fields[key] = value.clone();
                    }
                }
                let mut cfg = self.cfg.clone();
                let preset_id = format!("dp_{}", uuid::Uuid::new_v4());
                let preset_name = string(&updated, "preset_name").trim().to_string();
                let preset = json!({"id":preset_id, "name":preset_name, "fields":fields});
                let presets = cfg["download_presets"]
                    .as_array_mut()
                    .context("invalid download presets")?;
                presets.push(preset);
                config::save(&cfg)?;
                self.cfg = cfg;
                self.invalidate_presets();
            }
            let url = string(&updated, "url");
            let id = self.queue.enqueue(plan, "Download", &url, "")?;
            self.screen = "queue".into();
            self.selected = self.queue.list().len().saturating_sub(1);
            self.task = Some(id);
            self.download_wizard = None;
            return Ok(());
        }
        let wizard = self.download_wizard.as_mut().unwrap();
        wizard.values = updated;
        wizard.mode = mode;
        wizard.step += 1;
        self.download_step()
    }

    fn remember_download_form(&mut self, form: &Form) {
        if let Some(wizard) = self.download_wizard.as_mut() {
            for field in &form.fields {
                wizard.values[&field.key] = if field.kind == "bool" {
                    json!(field.value == "true")
                } else {
                    json!(field.value)
                };
            }
        }
    }

    fn submit(&mut self, form: Form) -> Result<()> {
        let mut values = json!({});
        for field in &form.fields {
            if field.value.is_empty()
                && form.action != "download-wizard"
                && !(form.action == "setting" && self.cfg[&field.key].is_string())
            {
                continue;
            }
            let value = match field.kind.as_str() {
                "string" => json!(field.value),
                "[]string" => {
                    if field.value.starts_with('[') {
                        serde_json::from_str(&field.value)?
                    } else {
                        json!(field.value.lines().map(str::to_string).collect::<Vec<_>>())
                    }
                }
                _ => serde_json::from_str(&field.value).with_context(|| {
                    let label = self.field_label(&form.action, &field.key);
                    format!(
                        "{} {label}",
                        self.tr("Некорректное значение в поле", "Invalid value in field")
                    )
                })?,
            };
            values[&field.key] = value;
        }
        let value = |key: &str| string(&values, key);
        match form.action.as_str() {
            "download-wizard" => return self.advance_download(&values),
            "rename-preset" => {
                let id = value("id");
                let name = value("name");
                if value("kind") == "download" {
                    if let Some(presets) = self.cfg["download_presets"].as_array_mut()
                        && let Some(preset) = presets.iter_mut().find(|p| p["id"] == id)
                    {
                        preset["name"] = json!(name);
                    }
                    config::save(&self.cfg)?;
                } else {
                    storage::update_json(
                        &config::directory().join("media_presets.json"),
                        json!([]),
                        |presets| {
                            if let Some(preset) = presets
                                .as_array_mut()
                                .context("invalid presets")?
                                .iter_mut()
                                .find(|p| p["id"] == id)
                            {
                                preset["name"] = json!(name);
                            }
                            Ok(())
                        },
                    )?;
                }
                self.invalidate_presets();
            }
            "theme" => {
                let mut updated = self.cfg.clone();
                updated["theme"] = values["theme"].clone();
                config::save(&updated)?;
                self.cfg = updated;
            }
            "history-search" => {
                self.history_query = value("query");
                self.invalidate_history();
                self.selected = 0;
                self.screen = "history".into();
            }
            "settings" | "setting" => {
                let mut updated = self.cfg.clone();
                config::merge(&mut updated, &values)?;
                config::save(&updated)?;
                self.queue
                    .set_maximum(number(&updated, "bg_queue_max", 3.0) as usize);
                self.cfg = updated;
            }
            "download" | "playlist" | "audio-download" | "thumbnail" => {
                let url = value("url");
                let format = value("thumbnail_format");
                let plan = download::build(
                    &url,
                    &values,
                    &self.cfg,
                    &value("output_dir"),
                    form.action == "playlist",
                    if form.action == "thumbnail" {
                        Some(format.as_str())
                    } else {
                        None
                    },
                )?;
                let id = self.queue.enqueue(plan, "Download", &url, "")?;
                self.screen = "queue".into();
                self.selected = self.queue.list().len().saturating_sub(1);
                self.task = Some(id);
            }
            "convert" => {
                let input = value("input");
                let plan =
                    media::conversion_plan(&value("preset"), &input, &value("output"), &self.cfg)?;
                let id = self.queue.enqueue(plan, "Convert", &input, "")?;
                self.screen = "queue".into();
                self.task = Some(id);
                self.selected = self.queue.list().len().saturating_sub(1);
            }
            "size" => {
                let pipeline = Pipeline {
                    inputs: vec![value("input")],
                    output: media::Output {
                        path: value("output"),
                        target_megabytes: number(&values, "size_mb", 50.0),
                        two_pass: config::boolean(&values, "two_pass"),
                        ..Default::default()
                    },
                    ..Default::default()
                };
                self.enqueue(pipeline, "Size")?;
            }
            "probe" => self.message(
                "Inspect",
                serde_json::to_string_pretty(&media::probe(&value("input"), &self.cfg)?)?,
            ),
            "editor-files" => {
                self.editor.capture();
                self.editor.pipeline.inputs = vec![value("input")];
                self.editor.pipeline.output.path = value("output");
                self.editor.save()?;
            }
            "editor-size" => {
                self.editor.capture();
                self.editor.pipeline.output.target_megabytes = number(&values, "size_mb", 0.0);
                self.editor.pipeline.output.two_pass = config::boolean(&values, "two_pass");
                self.editor.save()?;
            }
            "save-project" => {
                storage::write_json(&config::user_path(&value("path")), &self.editor.pipeline)?
            }
            "load-project" => {
                let loaded = crate::cli::read_project(&value("path"))?;
                self.editor.capture();
                self.editor.pipeline = loaded;
                self.editor.save()?;
            }
            "save-preset" => {
                let preset = json!({"id":format!("mp_{}",media::timestamp()),"name":value("name"),"operations":self.editor.pipeline.operations,"created_at":crate::queue::now()});
                storage::update_json(
                    &config::directory().join("media_presets.json"),
                    json!([]),
                    |entries| {
                        entries
                            .as_array_mut()
                            .context("invalid presets")?
                            .push(preset);
                        Ok(())
                    },
                )?;
                self.invalidate_presets();
            }
            "batch" => {
                let mut inputs = Vec::new();
                for entry in std::fs::read_dir(config::user_path(&value("directory")))? {
                    let path = entry?.path();
                    if path.is_file() {
                        inputs.push(media::text_path(&path));
                    }
                }
                let pipeline = if value("project").is_empty() {
                    media::preset_pipeline(
                        &value("preset"),
                        inputs.first().context("empty directory")?,
                    )?
                } else {
                    crate::cli::read_project(&value("project"))?
                };
                let (report, plans) = crate::cli::batch_report(
                    &inputs,
                    &pipeline,
                    &value("output_dir"),
                    "",
                    &self.cfg,
                )?;
                ensure!(
                    report["invalid_count"] == 0 || config::boolean(&values, "skip_invalid"),
                    "{}",
                    serde_json::to_string_pretty(&report)?
                );
                self.message("Batch validation", serde_json::to_string_pretty(&report)?);
                self.confirm = Some(format!("batch:{}", serde_json::to_string(&plans)?));
            }
            "open-ranges" => {
                let input = value("input");
                let info = media::probe(&input, &self.cfg)?;
                let fps = info["streams"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|s| s["codec_type"] == "video")
                    .map(|s| number(s, "fps", 25.0))
                    .unwrap_or(25.0);
                let mut ranges = Ranges {
                    input,
                    cursor: 0.0,
                    start: None,
                    duration: number(&info["format"], "duration", 0.0),
                    fps: fps.max(1.0),
                    ranges: Vec::new(),
                    undo: Vec::new(),
                    redo: Vec::new(),
                    wave: Vec::new(),
                };
                if let Ok(saved) = storage::read_json(&ranges.path(), json!({})) {
                    ranges.ranges =
                        serde_json::from_value(saved["ranges"].clone()).unwrap_or_default();
                }
                if ranges.ranges.is_empty() {
                    let legacy = storage::read_json(
                        &config::directory().join("ranges_draft.json"),
                        json!({}),
                    )?;
                    if legacy["Path"] == ranges.input {
                        ranges.ranges = legacy["Ranges"]
                            .as_array()
                            .map(|items| {
                                items
                                    .iter()
                                    .filter_map(|item| {
                                        Some((item["start"].as_f64()?, item["end"].as_f64()?))
                                    })
                                    .filter(|(start, end)| {
                                        *start >= 0.0 && *end > *start && *end <= ranges.duration
                                    })
                                    .collect()
                            })
                            .unwrap_or_default();
                    }
                }
                ranges.wave =
                    media::waveform(&ranges.input, 0.0, 80, &self.cfg).unwrap_or_default();
                self.ranges = Some(ranges);
                self.screen = "ranges".into();
            }
            "range-jump" => {
                let position = media::parse_time(&value("time"))?;
                let ranges = self.ranges.as_mut().unwrap();
                ranges.cursor = position.min(ranges.duration);
                ranges.wave = media::waveform(
                    &ranges.input,
                    (ranges.cursor - 30.0).max(0.0),
                    80,
                    &self.cfg,
                )?;
            }
            "export-ranges" => {
                let ranges = self.ranges.as_ref().unwrap();
                let mut args = vec![ranges.input.clone()];
                for (start, end) in &ranges.ranges {
                    args.extend(["--range".into(), format!("{start}..{end}")]);
                }
                if !value("output").is_empty() {
                    args.extend(["-o".into(), value("output")]);
                }
                if config::boolean(&values, "join") {
                    args.push("--join".into());
                }
                let parsed = crate::cli::Arguments::parse(&args, "ranges")?;
                let plans = crate::cli::ranges_plans(&parsed, &self.cfg)?;
                for plan in plans {
                    self.queue
                        .enqueue(plan, "Ranges", &ranges_source(&parsed), "")?;
                }
                self.screen = "queue".into();
            }
            action
                if action.starts_with("add:")
                    || action.starts_with("media:")
                    || action.starts_with("edit:") =>
            {
                let editor = !action.starts_with("media:");
                let parts: Vec<_> = action.split(':').collect();
                let kind = parts[1];
                let mut options = values.clone();
                let source = value("source");
                let output = value("output");
                options.as_object_mut().unwrap().remove("source");
                options.as_object_mut().unwrap().remove("output");
                let operation = media::operation(kind, options);
                media::validate_operation(&operation)?;
                if editor {
                    self.editor.capture();
                    if action.starts_with("edit:") {
                        let index = parts[2].parse::<usize>()?;
                        *self
                            .editor
                            .pipeline
                            .operations
                            .get_mut(index)
                            .context("operation no longer exists")? = operation;
                    } else {
                        self.editor.pipeline.operations.push(operation);
                    }
                    self.editor.save()?;
                } else {
                    let inputs = if kind == "concat" {
                        serde_json::from_value(operation.config["inputs"].clone())?
                    } else {
                        vec![source]
                    };
                    let pipeline = Pipeline {
                        inputs,
                        operations: vec![operation],
                        output: media::Output {
                            path: output,
                            ..Default::default()
                        },
                        ..Default::default()
                    };
                    self.enqueue(pipeline, kind)?;
                }
            }
            _ => {}
        }
        Ok(())
    }
    fn key(&mut self, key: KeyEvent) -> Result<()> {
        if self.error.take().is_some() {
            return Ok(());
        }
        if key.kind == KeyEventKind::Release {
            return Ok(());
        }
        let control = key.modifiers.contains(KeyModifiers::CONTROL);
        if self.confirm.is_some() {
            let confirm = self.confirm.take().unwrap();
            if matches!(
                key.code,
                KeyCode::Char('y') | KeyCode::Char('д') | KeyCode::Enter
            ) {
                if confirm == "quit" {
                    self.quit = true;
                } else if confirm == "reset-settings" {
                    let defaults = config::defaults();
                    config::save(&defaults)?;
                    self.cfg = defaults;
                    self.queue.set_maximum(3);
                } else if confirm == "clear-history" {
                    storage::write_json(&config::directory().join("history.json"), &json!([]))?;
                    self.invalidate_history();
                } else if confirm == "restore-editor" {
                    self.editor.pipeline =
                        crate::cli::read_project(&media::text_path(&self.editor.path()))?;
                } else if let Some(payload) = confirm.strip_prefix("delete-preset:") {
                    let payload: Value = serde_json::from_str(payload)?;
                    let id = string(&payload, "id");
                    if payload["kind"] == "download" {
                        self.cfg["download_presets"]
                            .as_array_mut()
                            .context("invalid presets")?
                            .retain(|p| p["id"] != id);
                        config::save(&self.cfg)?;
                    } else {
                        storage::update_json(
                            &config::directory().join("media_presets.json"),
                            json!([]),
                            |presets| {
                                presets
                                    .as_array_mut()
                                    .context("invalid presets")?
                                    .retain(|p| p["id"] != id);
                                Ok(())
                            },
                        )?;
                    }
                    self.invalidate_presets();
                } else if let Some(plans) = confirm.strip_prefix("batch:") {
                    let plans: Vec<media::Plan> = serde_json::from_str(plans)?;
                    let group = media::timestamp();
                    for plan in plans {
                        self.queue.enqueue(plan, "Batch", "", &group)?;
                    }
                    self.screen = "queue".into();
                }
            }
            return Ok(());
        }
        if let Some(mut picker) = self.picker.take() {
            match key.code {
                KeyCode::Esc => return Ok(()),
                KeyCode::Up | KeyCode::Char('k') => {
                    picker.selected = picker.selected.saturating_sub(1)
                }
                KeyCode::Down | KeyCode::Char('j') => {
                    picker.selected =
                        (picker.selected + 1).min(picker.entries.len().saturating_sub(1))
                }
                KeyCode::Backspace => {
                    if let Some(parent) = picker.directory.parent() {
                        picker = Picker::read(parent.into())?;
                    }
                }
                KeyCode::Enter => {
                    let selected = if key.modifiers.contains(KeyModifiers::ALT) {
                        Some(picker.directory.clone())
                    } else {
                        picker.entries.get(picker.selected).cloned()
                    };
                    if let Some(path) = selected {
                        if path.is_dir() && !key.modifiers.contains(KeyModifiers::ALT) {
                            self.picker = Some(Picker::read(path)?);
                            return Ok(());
                        }
                        if let Some(form) = self.form.as_mut() {
                            form.fields[form.selected].value = media::text_path(&path);
                        }
                        return Ok(());
                    }
                }
                _ => {}
            }
            self.picker = Some(picker);
            return Ok(());
        }
        if let Some(mut choice) = self.choice.take() {
            match key.code {
                KeyCode::Esc => return Ok(()),
                KeyCode::Up | KeyCode::Left | KeyCode::Char('k') => {
                    choice.selected = choice.selected.saturating_sub(1)
                }
                KeyCode::Down | KeyCode::Right | KeyCode::Char('j') => {
                    choice.selected = (choice.selected + 1).min(choice.values.len() - 1)
                }
                KeyCode::Home => choice.selected = 0,
                KeyCode::End => choice.selected = choice.values.len() - 1,
                KeyCode::Enter => {
                    if let Some(form) = self.form.as_mut() {
                        form.fields[form.selected].value = choice.values[choice.selected].clone();
                    }
                    if self
                        .form
                        .as_ref()
                        .is_some_and(|form| form.action == "setting" && form.fields.len() == 1)
                    {
                        let form = self.form.take().unwrap();
                        self.submit(form)?;
                    }
                    return Ok(());
                }
                _ => {}
            }
            self.choice = Some(choice);
            return Ok(());
        }
        if let Some(wizard) = self.download_wizard.as_mut()
            && let Some(choice) = wizard.preset_choice.as_mut()
        {
            match key.code {
                KeyCode::Up => choice.selected = choice.selected.saturating_sub(1),
                KeyCode::Down => {
                    choice.selected = (choice.selected + 1).min(choice.values.len() - 1)
                }
                KeyCode::Enter => {
                    let mode = choice.values[choice.selected].clone();
                    return self.advance_download(&json!({"download_mode": mode}));
                }
                KeyCode::Esc => {
                    wizard.step -= 1;
                    return self.download_step();
                }
                _ => {}
            }
            return Ok(());
        }
        if let Some(mut form) = self.form.take() {
            if let Some(mut input) = form.input.take() {
                match key.code {
                    KeyCode::Enter => {
                        form.fields[form.selected].value = input.characters.iter().collect();
                        let wizard_url = form.action == "download-wizard"
                            && self
                                .download_wizard
                                .as_ref()
                                .is_some_and(|wizard| wizard.step == 0);
                        if wizard_url || (form.action == "setting" && form.fields.len() == 1) {
                            let mut backup = form.clone();
                            backup.input = Some(input);
                            if let Err(error) = self.submit(form) {
                                self.form = Some(backup);
                                return Err(error);
                            }
                            return Ok(());
                        }
                    }
                    KeyCode::Esc => {}
                    _ => {
                        input.key(key);
                        form.input = Some(input);
                    }
                }
                self.form = Some(form);
                return Ok(());
            }
            if form.action == "download-wizard" {
                let step = self.download_wizard.as_ref().unwrap().step;
                if key.code == KeyCode::Esc {
                    if step == 0 {
                        self.download_wizard = None;
                    } else {
                        if step != 3 {
                            self.remember_download_form(&form);
                        }
                        self.download_wizard.as_mut().unwrap().step -= 1;
                        self.download_step()?;
                    }
                    return Ok(());
                }
                let advance = (control && matches!(key.code, KeyCode::Char('s') | KeyCode::Enter))
                    || (key.code == KeyCode::Enter && step == 3);
                if advance {
                    let backup = form.clone();
                    if let Err(error) = self.submit(form) {
                        self.form = Some(backup);
                        return Err(error);
                    }
                    return Ok(());
                }
                if step == 3
                    && !matches!(
                        key.code,
                        KeyCode::Up | KeyCode::Down | KeyCode::Tab | KeyCode::BackTab
                    )
                {
                    self.form = Some(form);
                    return Ok(());
                }
            }
            if let Some(section) = form.section
                && matches!(key.code, KeyCode::Tab | KeyCode::BackTab)
            {
                form.section = Some(cycle_section(section, DOWNLOAD_SECTIONS.len(), key.code));
                form.selected = form.visible_fields()[0];
                self.form = Some(form);
                return Ok(());
            }
            let fields = form.visible_fields();
            let position = fields
                .iter()
                .position(|&index| index == form.selected)
                .unwrap_or(0);
            let next = fields[(position + 1).min(fields.len() - 1)];
            let previous = fields[position.saturating_sub(1)];
            match key.code {
                KeyCode::Esc => return Ok(()),
                KeyCode::F(5)
                    if ["download", "playlist", "audio-download"]
                        .contains(&form.action.as_str())
                        || (form.action == "download-wizard"
                            && self
                                .download_wizard
                                .as_ref()
                                .is_some_and(|w| w.step == 2)) =>
                {
                    let mut fields = json!({});
                    for field in &form.fields {
                        if config::download_fields().get(&field.key).is_some() {
                            fields[&field.key] = if field.kind == "bool" {
                                json!(field.value == "true")
                            } else {
                                json!(field.value)
                            };
                        }
                    }
                    let id = format!("dp_{}", media::timestamp());
                    let name = format!(
                        "Preset {}",
                        self.cfg["download_presets"]
                            .as_array()
                            .map(Vec::len)
                            .unwrap_or(0)
                            + 1
                    );
                    self.cfg["download_presets"]
                        .as_array_mut()
                        .context("invalid download presets")?
                        .push(json!({"id":id,"name":name,"fields":fields}));
                    config::save(&self.cfg)?;
                    self.invalidate_presets();
                    self.download_wizard = None;
                    self.screen = "presets".into();
                    return Ok(());
                }
                KeyCode::F(2) if form.fields[form.selected].takes_text(&form.action) => {
                    let current = config::user_path(&form.fields[form.selected].value);
                    let directory = if current.is_dir() {
                        current
                    } else {
                        current
                            .parent()
                            .filter(|p| p.is_dir())
                            .map(PathBuf::from)
                            .unwrap_or(std::env::current_dir()?)
                    };
                    self.picker = Some(Picker::read(directory)?);
                }
                KeyCode::Left | KeyCode::Right => {
                    let field = &mut form.fields[form.selected];
                    let choices = field_choices(&form.action, &field.key);
                    if !choices.is_empty() {
                        let current = choices.iter().position(|value| value == &field.value);
                        let next = match (current, key.code) {
                            (Some(index), KeyCode::Right) => (index + 1) % choices.len(),
                            (Some(index), _) => (index + choices.len() - 1) % choices.len(),
                            (None, KeyCode::Right) => 0,
                            (None, _) => choices.len() - 1,
                        };
                        field.value = choices[next].clone();
                    }
                }
                KeyCode::Char('s') if control => {
                    let backup = form.clone();
                    if let Err(error) = self.submit(form) {
                        self.form = Some(backup);
                        return Err(error);
                    }
                    return Ok(());
                }
                KeyCode::Enter if control => {
                    self.submit(form)?;
                    return Ok(());
                }
                KeyCode::Enter => {
                    let field = &mut form.fields[form.selected];
                    if field.kind == "bool" {
                        field.toggle();
                    } else if field.takes_text(&form.action) {
                        form.input = Some(TextInput::new(&field.value));
                    } else {
                        let values = field_choices(&form.action, &field.key);
                        self.choice = Some(Choice::new(values, &field.value));
                    }
                }
                KeyCode::Tab | KeyCode::Down => form.selected = next,
                KeyCode::BackTab | KeyCode::Up => form.selected = previous,
                KeyCode::Char(' ') if form.fields[form.selected].kind == "bool" => {
                    form.fields[form.selected].toggle();
                }
                _ => {}
            }
            self.form = Some(form);
            return Ok(());
        }
        if let Some(mut search) = self.palette.take() {
            match key.code {
                KeyCode::Esc | KeyCode::F(12) => return Ok(()),
                KeyCode::Char('p') if control => return Ok(()),
                KeyCode::Char('u') if control => {
                    search.clear();
                    self.palette_selected = 0;
                }
                KeyCode::Backspace => {
                    search.pop();
                    self.palette_selected = 0;
                }
                KeyCode::Up => self.palette_selected = self.palette_selected.saturating_sub(1),
                KeyCode::Down => {
                    let count = self.filtered(&search).len();
                    self.palette_selected =
                        (self.palette_selected + 1).min(count.saturating_sub(1));
                }
                KeyCode::Enter => {
                    let filtered = self.filtered(&search);
                    if let Some(action) =
                        filtered.get(self.palette_selected.min(filtered.len().saturating_sub(1)))
                    {
                        let command = action.command;
                        self.open(command)?;
                    }
                    return Ok(());
                }
                KeyCode::Char(c) if !control => {
                    search.push(c);
                    self.palette_selected = 0;
                }
                _ => {}
            }
            self.palette = Some(search);
            return Ok(());
        }
        if key.code == KeyCode::F(12) || (control && key.code == KeyCode::Char('p')) {
            self.palette = Some(String::new());
            self.palette_selected = 0;
            return Ok(());
        }
        if key.modifiers.contains(KeyModifiers::ALT) && key.code == KeyCode::Char('3') {
            return self.open("editor");
        }
        if control && key.code == KeyCode::Char('c') {
            if self.screen == "queue" {
                if let Some(task) = self.queue.list().get(self.selected) {
                    self.queue.cancel(task.id);
                }
            } else {
                self.quit_or_confirm();
            }
            return Ok(());
        }
        if control
            && (key.code == KeyCode::Char('z') || key.code == KeyCode::Char('y'))
            && self.screen == "editor"
        {
            return self.editor.move_history(key.code == KeyCode::Char('y'));
        }
        if self.screen == "home" && matches!(key.code, KeyCode::Tab | KeyCode::BackTab) {
            self.select_tab(cycle_section(self.tab, 3, key.code));
            return Ok(());
        }
        match self.screen.as_str() {
            "settings" => {
                let rows = settings::rows(self.settings.category, &self.cfg);
                match key.code {
                    KeyCode::Tab | KeyCode::BackTab => {
                        self.settings.category = cycle_section(
                            self.settings.category,
                            settings::CATEGORIES.len(),
                            key.code,
                        );
                        self.settings.selected = 0;
                    }
                    KeyCode::Up | KeyCode::Char('k') => {
                        self.settings.selected = self.settings.selected.saturating_sub(1);
                    }
                    KeyCode::Down | KeyCode::Char('j') => {
                        self.settings.selected = (self.settings.selected + 1).min(rows.len() - 1);
                    }
                    KeyCode::Enter => {
                        let row = &rows[self.settings.selected.min(rows.len() - 1)];
                        self.edit_setting(row.key)?;
                    }
                    KeyCode::Esc | KeyCode::Left | KeyCode::Char('h' | 'q') => self.select_tab(1),
                    KeyCode::Right | KeyCode::Char('l') => self.select_tab(0),
                    _ => {}
                }
            }
            "home" => match key.code {
                KeyCode::Left | KeyCode::Char('h') => {
                    self.select_tab((self.tab + 2) % 3);
                }
                KeyCode::Right | KeyCode::Char('l') => {
                    self.select_tab((self.tab + 1) % 3);
                }
                KeyCode::Up | KeyCode::Char('k') => self.selected = self.selected.saturating_sub(1),
                KeyCode::Down | KeyCode::Char('j') => {
                    let count = actions().iter().filter(|a| a.category == self.tab).count();
                    self.selected = (self.selected + 1).min(count.saturating_sub(1));
                }
                KeyCode::Enter => {
                    let items: Vec<_> = actions()
                        .into_iter()
                        .filter(|a| a.category == self.tab)
                        .collect();
                    if let Some(action) =
                        items.get(self.selected.min(items.len().saturating_sub(1)))
                    {
                        self.open(action.command)?;
                    }
                }
                KeyCode::Esc | KeyCode::Char('q') => self.quit_or_confirm(),
                _ => {}
            },
            "queue" => match key.code {
                KeyCode::Esc | KeyCode::Char('q') => {
                    self.screen = "home".into();
                    self.task = None;
                }
                KeyCode::Up | KeyCode::Char('k') => {
                    self.selected = self.selected.saturating_sub(1);
                    self.scroll = 0;
                }
                KeyCode::Down | KeyCode::Char('j') => {
                    self.selected =
                        (self.selected + 1).min(self.queue.list().len().saturating_sub(1));
                    self.scroll = 0;
                }
                KeyCode::Char('c') | KeyCode::Delete => {
                    if let Some(task) = self.queue.list().get(self.selected) {
                        self.queue.cancel(task.id);
                    }
                }
                KeyCode::Char('r') => {
                    if let Some(task) = self.queue.list().get(self.selected) {
                        self.queue.retry(task.id)?;
                    }
                }
                KeyCode::F(10) | KeyCode::Enter => {
                    if self.task.is_some() {
                        self.task = None;
                    } else {
                        self.task = self.queue.list().get(self.selected).map(|t| t.id);
                    }
                }
                KeyCode::PageUp => self.scroll = self.scroll.saturating_sub(10),
                KeyCode::PageDown => self.scroll = self.scroll.saturating_add(10),
                _ => {}
            },
            "presets" => {
                let presets = self.preset_items()?;
                self.selected = self.selected.min(presets.len().saturating_sub(1));
                match key.code {
                    KeyCode::Esc | KeyCode::Char('q') => self.screen = "home".into(),
                    KeyCode::Up | KeyCode::Char('k') => {
                        self.selected = self.selected.saturating_sub(1)
                    }
                    KeyCode::Down | KeyCode::Char('j') => {
                        self.selected = (self.selected + 1).min(presets.len().saturating_sub(1))
                    }
                    KeyCode::Enter => {
                        if let Some(preset) = presets.get(self.selected) {
                            if preset["_kind"] == "download" {
                                self.open("download")?;
                                let wizard = self.download_wizard.as_mut().unwrap();
                                wizard.mode = string(preset, "id");
                                config::merge(&mut wizard.values, &preset["fields"])?;
                            } else {
                                self.editor = Editor {
                                    name: "editor".into(),
                                    pipeline: Pipeline {
                                        operations: serde_json::from_value(
                                            preset["operations"].clone(),
                                        )?,
                                        ..Default::default()
                                    },
                                    ..Default::default()
                                };
                                self.screen = "editor".into();
                                self.form(
                                    self.tr("Вход / выход", "Input / output"),
                                    "editor-files",
                                    vec![
                                        Self::field("input", "string", json!("")),
                                        Self::field("output", "string", json!("")),
                                    ],
                                );
                            }
                        }
                    }
                    KeyCode::Char('e') => {
                        if let Some(preset) = presets.get(self.selected) {
                            self.form(
                                self.tr("Переименовать пресет", "Rename preset"),
                                "rename-preset",
                                vec![
                                    Self::field("name", "string", preset["name"].clone()),
                                    Self::field("id", "string", preset["id"].clone()),
                                    Self::field("kind", "string", preset["_kind"].clone()),
                                ],
                            );
                        }
                    }
                    KeyCode::Delete => {
                        if let Some(preset) = presets.get(self.selected) {
                            self.confirm = Some(format!(
                                "delete-preset:{}",
                                json!({"id":preset["id"],"kind":preset["_kind"]})
                            ));
                        }
                    }
                    _ => {}
                }
            }
            "history" => match key.code {
                KeyCode::Char('/') => self.form(
                    self.tr("Поиск в истории", "Search history"),
                    "history-search",
                    vec![Self::field("query", "string", json!(self.history_query))],
                ),
                KeyCode::Esc | KeyCode::Char('q') => self.screen = "home".into(),
                KeyCode::Up | KeyCode::Char('k') => self.selected = self.selected.saturating_sub(1),
                KeyCode::Down | KeyCode::Char('j') => {
                    let count = self.history_entries().unwrap_or_default().len();
                    self.selected = (self.selected + 1).min(count.saturating_sub(1));
                }
                KeyCode::Char('c') => self.confirm = Some("clear-history".into()),
                KeyCode::Delete => {
                    let history = self.history_entries()?;
                    if let Some(entry) = history.get(self.selected) {
                        crate::daemon::delete_history(entry, false, &self.cfg)?;
                        self.invalidate_history();
                    }
                }
                KeyCode::Enter => {
                    let history = self.history_entries()?;
                    if let Some(entry) = history.get(self.selected) {
                        let summary = format!(
                            "{}: {}\n{}: {}\n{}: {}\n{}: {}\n{}: {}",
                            self.tr("Время", "Time"),
                            string(entry, "time"),
                            self.tr("Статус", "Status"),
                            string(entry, "status"),
                            self.tr("Тип", "Type"),
                            string(entry, "type"),
                            self.tr("Источник", "Source"),
                            string(entry, "source"),
                            self.tr("Результат", "Target"),
                            string(entry, "target"),
                        );
                        self.message(self.tr("История", "History"), summary);
                    }
                }
                KeyCode::Char('r') => {
                    let history = self.history_entries()?;
                    if let Some(entry) = history.get(self.selected) {
                        let commands = serde_json::from_value(entry["commands"].clone())
                            .context("no saved command")?;
                        self.queue.replay(
                            media::Plan {
                                commands,
                                target: string(entry, "target"),
                                replacement: None,
                                external: None,
                                duration_seconds: 0.0,
                            },
                            &string(entry, "type"),
                            &string(entry, "source"),
                        )?;
                        self.screen = "queue".into();
                    }
                }
                _ => {}
            },
            "editor" => match key.code {
                KeyCode::Esc | KeyCode::Char('q') => self.screen = "home".into(),
                KeyCode::Up | KeyCode::Char('k') => self.selected = self.selected.saturating_sub(1),
                KeyCode::Down | KeyCode::Char('j') => {
                    let count = self.editor.pipeline.operations.len();
                    self.selected = (self.selected + 1).min(count.saturating_sub(1));
                }
                KeyCode::Char('i') => self.form(
                    self.tr("Вход / выход", "Input / output"),
                    "editor-files",
                    vec![
                        Self::field(
                            "input",
                            "string",
                            json!(
                                self.editor
                                    .pipeline
                                    .inputs
                                    .first()
                                    .cloned()
                                    .unwrap_or_default()
                            ),
                        ),
                        Self::field("output", "string", json!(self.editor.pipeline.output.path)),
                    ],
                ),
                KeyCode::Char('e') => {
                    if let Some(operation) =
                        self.editor.pipeline.operations.get(self.selected).cloned()
                    {
                        self.operation_form(&operation.kind, true)?;
                        let form = self.form.as_mut().unwrap();
                        form.action = format!("edit:{}:{}", operation.kind, self.selected);
                        for field in &mut form.fields {
                            if let Some(value) = operation.config.get(&field.key) {
                                field.value = if let Some(text) = value.as_str() {
                                    text.into()
                                } else {
                                    value.to_string()
                                };
                            }
                        }
                    }
                }
                KeyCode::Char('[') | KeyCode::Char(']') => {
                    let len = self.editor.pipeline.operations.len();
                    if self.selected < len {
                        let next = if key.code == KeyCode::Char('[') {
                            self.selected.saturating_sub(1)
                        } else {
                            (self.selected + 1).min(len - 1)
                        };
                        self.editor.capture();
                        self.editor.pipeline.operations.swap(self.selected, next);
                        self.selected = next;
                        self.editor.save()?;
                    }
                }
                KeyCode::Char('v') => {
                    let mut pipeline = self.editor.pipeline.clone();
                    pipeline.output.path = media::text_path(
                        &std::env::temp_dir()
                            .join(format!("mediacli_preview_{}.mp4", media::timestamp())),
                    );
                    pipeline.output.target_megabytes = 0.0;
                    pipeline.output.two_pass = false;
                    let mut plan = media::build(&pipeline, &self.cfg)?;
                    let command = plan.commands.last_mut().unwrap();
                    let output = command.pop().unwrap();
                    command.extend([
                        "-t".into(),
                        "5".into(),
                        "-c:v".into(),
                        "libx264".into(),
                        "-c:a".into(),
                        "aac".into(),
                        "-pix_fmt".into(),
                        "yuv420p".into(),
                        output,
                    ]);
                    self.queue
                        .enqueue(plan, "Preview", &pipeline.inputs.join(","), "")?;
                    self.screen = "queue".into();
                }
                KeyCode::Char('a') => {
                    self.screen = "add-operation".into();
                    self.selected = 0;
                }
                KeyCode::Delete => {
                    if self.selected < self.editor.pipeline.operations.len() {
                        self.editor.capture();
                        self.editor.pipeline.operations.remove(self.selected);
                        self.editor.save()?;
                    }
                }
                KeyCode::Char('s') => self.form(
                    self.tr("Сохранить проект", "Save project"),
                    "save-project",
                    vec![Self::field("path", "string", json!("project.json"))],
                ),
                KeyCode::Char('l') => self.form(
                    self.tr("Загрузить проект", "Load project"),
                    "load-project",
                    vec![Self::field("path", "string", json!("project.json"))],
                ),
                KeyCode::Char('p') => self.form(
                    self.tr("Сохранить пресет", "Save preset"),
                    "save-preset",
                    vec![Self::field("name", "string", json!(""))],
                ),
                KeyCode::Char('m') => self.form(
                    self.tr("Экспорт в размер", "Export size"),
                    "editor-size",
                    vec![
                        Self::field(
                            "size_mb",
                            "number",
                            json!(self.editor.pipeline.output.target_megabytes),
                        ),
                        Self::field(
                            "two_pass",
                            "bool",
                            json!(self.editor.pipeline.output.two_pass),
                        ),
                    ],
                ),
                KeyCode::Char('d') => {
                    let plan = media::build(&self.editor.pipeline, &self.cfg)?;
                    self.message(
                        self.tr("Команды", "Commands"),
                        plan.commands
                            .iter()
                            .map(|c| media::display_command(c))
                            .collect::<Vec<_>>()
                            .join("\n\n"),
                    );
                }
                KeyCode::Enter => self.enqueue(self.editor.pipeline.clone(), "Pipeline")?,
                _ => {}
            },
            "add-operation" => {
                let kinds: Vec<_> = config::schema()
                    .as_object()
                    .unwrap()
                    .keys()
                    .cloned()
                    .collect();
                match key.code {
                    KeyCode::Esc => self.screen = "editor".into(),
                    KeyCode::Up | KeyCode::Char('k') => {
                        self.selected = self.selected.saturating_sub(1)
                    }
                    KeyCode::Down | KeyCode::Char('j') => {
                        self.selected = (self.selected + 1).min(kinds.len() - 1)
                    }
                    KeyCode::Enter => {
                        let kind = &kinds[self.selected.min(kinds.len() - 1)];
                        self.operation_form(kind, true)?;
                        self.screen = "editor".into();
                    }
                    _ => {}
                }
            }
            "ranges" => {
                let ranges = self.ranges.as_mut().unwrap();
                match key.code {
                    KeyCode::Esc | KeyCode::Char('q') => self.screen = "home".into(),
                    KeyCode::Home => ranges.cursor = 0.0,
                    KeyCode::End => ranges.cursor = ranges.duration,
                    KeyCode::Left => ranges.cursor = (ranges.cursor - 1.0 / ranges.fps).max(0.0),
                    KeyCode::Right => {
                        ranges.cursor = (ranges.cursor + 1.0 / ranges.fps).min(ranges.duration)
                    }
                    KeyCode::Up => ranges.cursor = (ranges.cursor + 1.0).min(ranges.duration),
                    KeyCode::Down => ranges.cursor = (ranges.cursor - 1.0).max(0.0),
                    KeyCode::Char('i' | 'I') => ranges.start = Some(ranges.cursor),
                    KeyCode::Char('o' | 'O') => {
                        let start = ranges.start.context("mark start with I")?;
                        ensure!(ranges.cursor > start, "end must be after start");
                        ranges.capture();
                        ranges.ranges.push((start, ranges.cursor));
                        ranges.start = None;
                        ranges.save()?;
                    }
                    KeyCode::Char('d' | 'D') => {
                        ranges.capture();
                        ranges.ranges.pop();
                        ranges.save()?;
                    }
                    KeyCode::Char('z') if control => {
                        if let Some(previous) = ranges.undo.pop() {
                            ranges.redo.push(ranges.ranges.clone());
                            ranges.ranges = previous;
                            ranges.save()?;
                        }
                    }
                    KeyCode::Char('y') if control => {
                        if let Some(next) = ranges.redo.pop() {
                            ranges.undo.push(ranges.ranges.clone());
                            ranges.ranges = next;
                            ranges.save()?;
                        }
                    }
                    KeyCode::Char('g' | 'G') => self.form(
                        self.tr("Перейти ко времени", "Jump to time"),
                        "range-jump",
                        vec![Self::field("time", "string", json!("0"))],
                    ),
                    KeyCode::Enter => {
                        ensure!(!ranges.ranges.is_empty(), "mark at least one range");
                        self.form(
                            self.tr("Экспорт фрагментов", "Export ranges"),
                            "export-ranges",
                            vec![
                                Self::field("join", "bool", json!(false)),
                                Self::field("output", "string", json!("")),
                            ],
                        );
                    }
                    _ => {}
                }
            }
            _ => match key.code {
                KeyCode::Esc | KeyCode::Char('q') => self.screen = "home".into(),
                KeyCode::Up => self.scroll = self.scroll.saturating_sub(1),
                KeyCode::Down => self.scroll = self.scroll.saturating_add(1),
                KeyCode::PageUp => self.scroll = self.scroll.saturating_sub(10),
                KeyCode::PageDown => self.scroll = self.scroll.saturating_add(10),
                _ => {}
            },
        }
        Ok(())
    }
    fn preset_items(&mut self) -> Result<Vec<Value>> {
        if let Some(cached) = &self.presets_cache {
            return Ok(cached.clone());
        }
        let mut presets = self.cfg["download_presets"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        for preset in &mut presets {
            preset["_kind"] = json!("download");
        }
        let mut media = config::media_presets()?
            .as_array()
            .cloned()
            .context("invalid media presets")?;
        for preset in &mut media {
            preset["_kind"] = json!("media");
        }
        presets.extend(media);
        self.presets_cache = Some(presets.clone());
        Ok(presets)
    }
    fn history_entries(&mut self) -> Result<Vec<Value>> {
        if let Some(cached) = &self.history_cache {
            return Ok(cached.clone());
        }
        let query = self.history_query.to_lowercase();
        let entries: Vec<Value> = config::history()?
            .as_array()
            .context("invalid history")?
            .iter()
            .filter(|entry| {
                query.is_empty()
                    || [
                        string(entry, "time"),
                        string(entry, "status"),
                        string(entry, "type"),
                        string(entry, "source"),
                        string(entry, "target"),
                    ]
                    .iter()
                    .any(|field| field.to_lowercase().contains(&query))
            })
            .cloned()
            .collect();
        self.history_cache = Some(entries.clone());
        Ok(entries)
    }
    fn filtered(&self, search: &str) -> Vec<Action> {
        let query = search.to_lowercase();
        let terms: Vec<_> = query.split_whitespace().collect();
        actions()
            .into_iter()
            .filter(|action| {
                let searchable =
                    format!("{} {} {}", action.command, action.ru, action.en).to_lowercase();
                terms.iter().all(|term| searchable.contains(term))
            })
            .collect()
    }
    fn quit_or_confirm(&mut self) {
        if self.queue.list().iter().any(|t| t.active()) {
            self.confirm = Some("quit".into());
        } else {
            self.quit = true;
        }
    }
    fn ascii_logo(&self) -> String {
        if string(&self.cfg, "logo_mode") == "image"
            && config::user_path(&string(&self.cfg, "logo_image_path")).is_file()
        {
            return "\n".repeat(8);
        }
        if string(&self.cfg, "logo_mode") == "none" {
            return String::new();
        }
        static LOGOS: OnceLock<Value> = OnceLock::new();
        let logos =
            LOGOS.get_or_init(|| serde_json::from_str(include_str!("../resources/logos.json")).unwrap());
        let preset = string(&self.cfg, "logo_ascii_preset");
        logos[&preset]
            .as_array()
            .map(|lines| {
                lines
                    .iter()
                    .filter_map(Value::as_str)
                    .collect::<Vec<_>>()
                    .join("\n")
            })
            .unwrap_or("MediaCLI".into())
    }
    fn draw(&mut self, frame: &mut ratatui::Frame) {
        let area = frame.area();
        if area.width < 24 || area.height < 8 {
            frame.render_widget(Paragraph::new("MediaCLI: enlarge terminal"), area);
            return;
        }
        let colors = crate::theme::colors(&self.cfg);
        let base_style = Style::default().fg(colors.foreground).bg(colors.background);
        frame.render_widget(Block::default().style(base_style), area);
        let style = base_style.fg(colors.accent);
        let highlight = style.add_modifier(Modifier::BOLD | Modifier::REVERSED);
        let layout = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),
                Constraint::Min(1),
                Constraint::Length(2),
            ])
            .split(area);
        let tabs = if self.ru() {
            vec!["Загрузки", "Медиа", "Настройки"]
        } else {
            vec!["Downloads", "Media", "Settings"]
        };
        frame.render_widget(
            Tabs::new(tabs)
                .select(self.tab)
                .highlight_style(highlight)
                .block(
                    Block::default()
                        .borders(Borders::BOTTOM)
                        .title(format!(" MediaCLI {} ", crate::VERSION)),
                ),
            layout[0],
        );
        let body = layout[1];
        let mut footer = self
            .tr(
                "↑↓ Выбрать  Enter Открыть  Ctrl+P Палитра  Esc Назад",
                "↑↓ Select  Enter Open  Ctrl+P Palette  Esc Back",
            )
            .to_string();
        match self.screen.as_str() {
            "settings" => {
                let content = draw_sections(
                    frame,
                    body,
                    &settings::CATEGORIES,
                    self.settings.category,
                    self.ru(),
                    highlight,
                );
                settings::draw(frame, content, &self.cfg, &mut self.settings);
                footer = self
                    .tr(
                        "Tab / Shift+Tab Вкладки  ↑↓ Выбор  Enter Изменить\n←→ Главные экраны  Esc Назад",
                        "Tab / Shift+Tab Tabs  ↑↓ Select  Enter Edit\n←→ Main screens  Esc Back",
                    )
                    .into();
            }
            "home" => {
                let columns = Layout::default()
                    .direction(Direction::Horizontal)
                    .constraints([
                        Constraint::Length(tools_width(body.width, self.ru())),
                        Constraint::Min(1),
                    ])
                    .split(body);
                let items: Vec<_> = actions()
                    .into_iter()
                    .filter(|a| a.category == self.tab)
                    .map(|a| ListItem::new(if self.ru() { a.ru } else { a.en }))
                    .collect();
                self.selected = self.selected.min(items.len().saturating_sub(1));
                let tools_area = Rect::new(
                    columns[0].x,
                    columns[0].y,
                    columns[0].width,
                    columns[0].height.min(items.len() as u16 + 2),
                );
                frame.render_stateful_widget(
                    List::new(items)
                        .block(
                            Block::default()
                                .borders(Borders::ALL)
                                .title(self.tr(" Инструменты ", " Tools ")),
                        )
                        .highlight_style(highlight)
                        .highlight_symbol("› "),
                    tools_area,
                    &mut ListState::default().with_selected(Some(self.selected)),
                );
                let tasks = self.queue.list();
                let running = tasks.iter().filter(|t| t.active()).count();
                let description = format!(
                    "{}\n\n{}: {running}\n\n{}\n\nyt-dlp · FFmpeg\n\n{}",
                    self.ascii_logo(),
                    self.tr("Активных задач", "Active tasks"),
                    self.tr(
                        "Выберите инструмент слева.\nAlt+3 — универсальный редактор.",
                        "Choose a tool on the left.\nAlt+3 — universal editor."
                    ),
                    self.tr(
                        "Ctrl+P / F12 — поиск действий",
                        "Ctrl+P / F12 — search actions"
                    )
                );
                frame.render_widget(
                    Paragraph::new(description)
                        .block(
                            Block::default()
                                .borders(Borders::ALL)
                                .title(self.tr(" Состояние ", " Status ")),
                        )
                        .wrap(Wrap { trim: false }),
                    columns[1],
                );
            }
            "queue" => {
                let tasks = self.queue.list();
                self.selected = self.selected.min(tasks.len().saturating_sub(1));
                let regions = Layout::default()
                    .constraints([Constraint::Percentage(45), Constraint::Percentage(55)])
                    .split(body);
                if tasks.is_empty() {
                    frame.render_widget(
                        Paragraph::new(self.tr("Очередь пуста", "Queue is empty"))
                            .style(base_style.fg(colors.muted))
                            .block(
                                Block::default()
                                    .borders(Borders::ALL)
                                    .title(self.tr(" Очередь ", " Queue ")),
                            ),
                        body,
                    );
                } else {
                    let items: Vec<_> = tasks
                        .iter()
                        .map(|t| {
                            ListItem::new(format!(
                                "#{} {:10} {:5.1}% {}",
                                t.id, t.status, t.progress, t.title
                            ))
                        })
                        .collect();
                    frame.render_stateful_widget(
                        List::new(items)
                            .block(
                                Block::default()
                                    .borders(Borders::ALL)
                                    .title(self.tr(" Очередь ", " Queue ")),
                            )
                            .highlight_style(highlight),
                        regions[0],
                        &mut ListState::default().with_selected(Some(self.selected)),
                    );
                    if let Some(task) = tasks.get(self.selected) {
                        let bar = render_progress_bar(
                            task.progress,
                            regions[1].width.saturating_sub(12).min(44) as usize,
                            &string(&self.cfg, "progress_style"),
                        );
                        let text = if self.task.is_some() {
                            format!(
                                "{} [{}] {} {:.1}%\n{}\n{}",
                                task.title,
                                task.status,
                                bar,
                                task.progress,
                                task.stage,
                                task.log_tail.join("\n")
                            )
                        } else {
                            format!(
                                "{}\n{}\n\n{} → {}\n\n{} {:.1}%\n{}",
                                task.title,
                                task.stage,
                                task.source,
                                task.target,
                                bar,
                                task.progress,
                                task.log_tail
                                    .iter()
                                    .rev()
                                    .take(5)
                                    .cloned()
                                    .collect::<Vec<_>>()
                                    .into_iter()
                                    .rev()
                                    .collect::<Vec<_>>()
                                    .join("\n")
                            )
                        };
                        frame.render_widget(
                            Paragraph::new(text)
                                .scroll((self.scroll, 0))
                                .wrap(Wrap { trim: false })
                                .block(Block::default().borders(Borders::ALL).title(
                                    self.tr(" Задача / журнал ", " Task / logs "),
                                )),
                            regions[1],
                        );
                    }
                }
                footer = self
                    .tr(
                        "C / Ctrl+C Отменить  R Повторить  F10 Журнал  Esc В фон",
                        "C / Ctrl+C Cancel  R Retry  F10 Logs  Esc Background",
                    )
                    .into();
            }
            "presets" => {
                let presets = self.preset_items().unwrap_or_default();
                self.selected = self.selected.min(presets.len().saturating_sub(1));
                let block = Block::default()
                    .borders(Borders::ALL)
                    .title(self.tr(" Сохранённые наборы ", " Saved presets "));
                if presets.is_empty() {
                    frame.render_widget(
                        Paragraph::new(self.tr("Нет сохранённых пресетов", "No saved presets"))
                            .style(base_style.fg(colors.muted))
                            .block(block),
                        body,
                    );
                } else {
                    let items: Vec<_> = presets
                        .iter()
                        .map(|preset| {
                            ListItem::new(format!(
                                "[{}] {}",
                                string(preset, "_kind"),
                                string(preset, "name")
                            ))
                        })
                        .collect();
                    frame.render_stateful_widget(
                        List::new(items).block(block).highlight_style(highlight),
                        body,
                        &mut ListState::default().with_selected(Some(self.selected)),
                    );
                }
                footer = self
                    .tr(
                        "Enter Использовать  E Переименовать  Delete Удалить  Esc Назад",
                        "Enter Use  E Rename  Delete Remove  Esc Back",
                    )
                    .into();
            }
            "history" => {
                let entries = self.history_entries().unwrap_or_default();
                self.selected = self.selected.min(entries.len().saturating_sub(1));
                let block = Block::default()
                    .borders(Borders::ALL)
                    .title(self.tr(" История ", " History "));
                if entries.is_empty() {
                    let empty = if self.history_query.is_empty() {
                        self.tr("История пуста", "History is empty")
                    } else {
                        self.tr("Ничего не найдено", "No matching entries")
                    };
                    frame.render_widget(
                        Paragraph::new(empty)
                            .style(base_style.fg(colors.muted))
                            .block(block),
                        body,
                    );
                } else {
                    let items: Vec<_> = entries
                        .iter()
                        .map(|e| {
                            ListItem::new(format!(
                                "{} {} {} → {}",
                                string(e, "time"),
                                string(e, "status"),
                                string(e, "source"),
                                string(e, "target")
                            ))
                        })
                        .collect();
                    frame.render_stateful_widget(
                        List::new(items).block(block).highlight_style(highlight),
                        body,
                        &mut ListState::default().with_selected(Some(self.selected)),
                    );
                }
                footer = self
                    .tr(
                        "/ Поиск  R Повторить  Delete Удалить запись  C Очистить  Esc Назад",
                        "/ Search  R Retry  Delete Remove entry  C Clear  Esc Back",
                    )
                    .into();
            }
            "editor" => {
                let input = self.editor.pipeline.inputs.join(", ");
                let regions = Layout::default()
                    .constraints([Constraint::Length(5), Constraint::Min(1)])
                    .split(body);
                let header = vec![
                    Line::from(format!("{}: {input}", self.tr("Вход", "Input"))),
                    Line::from(format!(
                        "{}: {}",
                        self.tr("Выход", "Output"),
                        self.editor.pipeline.output.path
                    )),
                    Line::from(format!(
                        "{}: {}",
                        self.tr("Целевой МБ", "Target MB"),
                        self.editor.pipeline.output.target_megabytes
                    )),
                ];
                frame.render_widget(
                    Paragraph::new(header).block(
                        Block::default()
                            .borders(Borders::ALL)
                            .title(format!(" {} ", self.editor.name)),
                    ),
                    regions[0],
                );
                let ops_block = Block::default()
                    .borders(Borders::ALL)
                    .title(self.tr(" Операции ", " Operations "));
                if self.editor.pipeline.operations.is_empty() {
                    frame.render_widget(
                        Paragraph::new(self.tr(
                            "Нет операций — нажмите A, чтобы добавить",
                            "No operations — press A to add",
                        ))
                        .style(base_style.fg(colors.muted))
                        .block(ops_block),
                        regions[1],
                    );
                } else {
                    self.selected = self
                        .selected
                        .min(self.editor.pipeline.operations.len().saturating_sub(1));
                    let items: Vec<_> = self
                        .editor
                        .pipeline
                        .operations
                        .iter()
                        .enumerate()
                        .map(|(index, op)| {
                            ListItem::new(format!("{}. {} {}", index + 1, op.kind, op.config))
                        })
                        .collect();
                    frame.render_stateful_widget(
                        List::new(items)
                            .block(ops_block)
                            .highlight_style(highlight)
                            .highlight_symbol("› "),
                        regions[1],
                        &mut ListState::default().with_selected(Some(self.selected)),
                    );
                }
                footer=self.tr("I Файлы  A Добавить  E Изменить  [ ] Порядок  Del Удалить\nS/L Проект  M Размер  P Набор  V Превью  Ctrl+Z/Y  Enter Экспорт","I Files  A Add  E Edit  [ ] Reorder  Del Remove\nS/L Project  M Size  P Preset  V Preview  Ctrl+Z/Y  Enter Export").into();
            }
            "add-operation" => {
                let schema = config::schema();
                let items: Vec<_> = schema
                    .as_object()
                    .unwrap()
                    .keys()
                    .map(|k| ListItem::new(k.clone()))
                    .collect();
                frame.render_stateful_widget(
                    List::new(items)
                        .block(
                            Block::default()
                                .borders(Borders::ALL)
                                .title(self.tr(" Операция ", " Operation ")),
                        )
                        .highlight_style(highlight),
                    body,
                    &mut ListState::default().with_selected(Some(self.selected)),
                );
            }
            "ranges" => {
                if let Some(ranges) = &self.ranges {
                    let levels: Vec<char> = " ▁▂▃▄▅▆▇█".chars().collect();
                    let wave_len = ranges.wave.len();
                    let cursor_idx = if ranges.duration > 0.0 && wave_len > 0 {
                        Some(
                            ((ranges.cursor / ranges.duration) * wave_len.saturating_sub(1) as f64)
                                .round()
                                .clamp(0.0, wave_len.saturating_sub(1) as f64)
                                as usize,
                        )
                    } else {
                        None
                    };
                    let waveform: String = ranges
                        .wave
                        .iter()
                        .enumerate()
                        .map(|(i, v)| {
                            if Some(i) == cursor_idx {
                                '│'
                            } else {
                                levels[(v * 8.0).round().clamp(0.0, 8.0) as usize]
                            }
                        })
                        .collect();
                    let start_label = match ranges.start {
                        Some(start) => format!("{start:.3}s"),
                        None => self.tr("не отмечено", "not set").into(),
                    };
                    let mut text = format!(
                        "{}\n\n{:.3} / {:.3}s    {:.3} fps\n{}: {start_label}\n\n{waveform}\n\n",
                        ranges.input,
                        ranges.cursor,
                        ranges.duration,
                        ranges.fps,
                        self.tr("Начало", "Start"),
                    );
                    for (index, (start, end)) in ranges.ranges.iter().enumerate() {
                        text.push_str(&format!("{}. {start:.3} .. {end:.3}\n", index + 1));
                    }
                    frame.render_widget(
                        Paragraph::new(text).wrap(Wrap { trim: false }).block(
                            Block::default()
                                .borders(Borders::ALL)
                                .title(self.tr(" Фрагменты / волна ", " Ranges / waveform ")),
                        ),
                        body,
                    );
                }
                footer=self.tr("←→ Кадр  ↑↓ Секунда  I Начало  O Конец  D Удалить\nHome/End Края  G Перейти  Ctrl+Z/Y Отмена/повтор  Enter Экспорт","←→ Frame  ↑↓ Second  I Start  O End  D Remove\nHome/End Edges  G Jump  Ctrl+Z/Y Undo/redo  Enter Export").into();
            }
            _ => frame.render_widget(
                Paragraph::new(self.text.clone())
                    .scroll((self.scroll, 0))
                    .wrap(Wrap { trim: false })
                    .block(
                        Block::default()
                            .borders(Borders::ALL)
                            .title(format!(" {} ", self.title)),
                    ),
                body,
            ),
        }
        frame.render_widget(Paragraph::new(footer).style(style), layout[2]);
        if let Some(choice) = self
            .download_wizard
            .as_ref()
            .and_then(|wizard| wizard.preset_choice.as_ref())
        {
            frame.render_widget(Clear, body);
            let items: Vec<_> = choice
                .values
                .iter()
                .map(|mode| ListItem::new(download_mode_label(mode, &self.cfg)))
                .collect();
            frame.render_stateful_widget(
                List::new(items)
                    .style(base_style)
                    .block(
                        Block::bordered()
                            .title(self.tr(" 2/4 — Выбор пресета ", " 2/4 — Choose preset ")),
                    )
                    .highlight_style(highlight)
                    .highlight_symbol("› "),
                body,
                &mut ListState::default().with_selected(Some(choice.selected)),
            );
            frame.render_widget(Clear, layout[2]);
            frame.render_widget(
                Paragraph::new(self.tr(
                    "↑↓ Выбор  Enter Далее\nEsc Назад",
                    "↑↓ Select  Enter Next\nEsc Back",
                ))
                .style(style),
                layout[2],
            );
        }
        if let Some(form) = &self.form {
            frame.render_widget(Clear, body);
            frame.render_widget(Block::default().style(base_style), body);
            let content = if let Some(section) = form.section {
                draw_sections(
                    frame,
                    body,
                    &DOWNLOAD_SECTIONS,
                    section,
                    self.ru(),
                    highlight,
                )
            } else {
                body
            };
            let indices = form.visible_fields();
            let position = indices
                .iter()
                .position(|&index| index == form.selected)
                .unwrap_or(0);
            let borders = if content.height == 2 {
                Borders::ALL.difference(Borders::BOTTOM)
            } else {
                Borders::ALL
            };
            let form_block = Block::default()
                .borders(borders)
                .title(format!(" {} ", form.title));
            let visible = usize::from(form_block.inner(content).height);
            let first = position.saturating_sub(visible.saturating_sub(1));
            let labels: Vec<_> = indices
                .iter()
                .map(|&index| self.field_label(&form.action, &form.fields[index].key))
                .collect();
            let review = form.action == "download-wizard"
                && self
                    .download_wizard
                    .as_ref()
                    .is_some_and(|wizard| wizard.step == 3);
            let placeholder = self.tr("Впишите…", "Type here…");
            let label_width = labels
                .iter()
                .map(|label| label.chars().count())
                .max()
                .unwrap_or(0)
                .min((content.width.saturating_sub(8) * 3 / 5) as usize);
            let lines: Vec<_> = indices
                .iter()
                .zip(labels)
                .skip(first)
                .take(visible)
                .map(|(&index, label)| {
                    let field = &form.fields[index];
                    let empty_input =
                        !review && field.value.is_empty() && field.takes_text(&form.action);
                    let value = if empty_input {
                        placeholder.into()
                    } else if form.action == "download-wizard" {
                        download_field_value(
                            &field.key,
                            &field.value,
                            field.kind == "bool",
                            &self.cfg,
                        )
                    } else if field.secret() {
                        "•".repeat(field.value.chars().count())
                    } else {
                        field.value.clone()
                    };
                    let label: String = label.chars().take(label_width).collect();
                    let padded = format!(" {:width$} │ ", label, width = label_width);
                    Line::from(vec![
                        Span::styled(padded, style),
                        Span::styled(
                            value,
                            if index == form.selected {
                                highlight
                            } else if empty_input {
                                base_style.fg(colors.muted)
                            } else {
                                base_style
                            },
                        ),
                    ])
                })
                .collect();
            if form.action == "settings" && body.width >= 8 && body.height >= 2 {
                let version = Rect::new(body.x + 2, body.y + body.height - 2, body.width - 4, 1);
                frame.render_widget(
                    Paragraph::new(crate::VERSION).style(base_style.fg(colors.muted)),
                    version,
                );
            }
            frame.render_widget(Paragraph::new(lines).block(form_block), content);
            let form_help = if review {
                self.tr(
                    "Tab / Shift+Tab Вкладки  ↑↓ Поля\nEnter Запустить  Esc Назад",
                    "Tab / Shift+Tab Tabs  ↑↓ Fields\nEnter Start  Esc Back",
                )
            } else if form.section.is_some() {
                self.tr("Tab / Shift+Tab Вкладки  ↑↓ Поля  Enter Изменить / переключить\nF2 Файлы  Ctrl+S Далее  Esc Назад", "Tab / Shift+Tab Tabs  ↑↓ Fields  Enter Edit / toggle\nF2 Files  Ctrl+S Next  Esc Back")
            } else if form.action == "download-wizard" {
                self.tr(
                    "Enter Ввести ссылку  Esc Назад",
                    "Enter Edit link  Esc Back",
                )
            } else {
                self.tr("↑↓ Поле  Enter Изменить / переключить  ←→ Вариант\nF2 Файлы  Ctrl+S Применить  Esc Отмена", "↑↓ Field  Enter Edit / toggle  ←→ Choice\nF2 Files  Ctrl+S Apply  Esc Cancel")
            };
            frame.render_widget(Clear, layout[2]);
            let warning = self
                .download_wizard
                .as_ref()
                .filter(|wizard| wizard.step == 2 && form.action == "download-wizard")
                .and_then(|wizard| {
                    let mut values = wizard.values.clone();
                    for field in &form.fields {
                        values[&field.key] = if field.kind == "bool" {
                            json!(field.value == "true")
                        } else {
                            json!(field.value)
                        };
                    }
                    download::checked_options(&values, &self.cfg, wizard.command == "thumbnail")
                        .err()
                });
            if let Some(warning) = warning {
                let warning = warning.to_string();
                let first = warning.lines().next().unwrap_or_default();
                frame.render_widget(
                    Paragraph::new(format!("⚠ {first}"))
                        .wrap(Wrap { trim: true })
                        .style(base_style.fg(colors.warning)),
                    layout[2],
                );
            } else {
                frame.render_widget(Paragraph::new(form_help).style(style), layout[2]);
            }
            if let Some(input) = &form.input {
                let field = &form.fields[form.selected];
                let mut popup = centered(area, 88, 75);
                popup.height = 3;
                popup.y = body.y + body.height.saturating_sub(3) / 2;
                let block = Block::bordered().title(self.field_label(&form.action, &field.key));
                let inner = block.inner(popup);
                let (value, cursor_column) = if field.secret() && !input.reveal_secret {
                    ("•".repeat(input.characters.len()), input.cursor)
                } else {
                    let value: String = input.characters.iter().collect();
                    let prefix: String = input.characters[..input.cursor].iter().collect();
                    (value, Line::raw(prefix).width())
                };
                let scroll =
                    cursor_column.saturating_sub(usize::from(inner.width.saturating_sub(1)));
                let line = if value.is_empty() {
                    Span::styled(placeholder, base_style.fg(colors.muted))
                } else {
                    Span::raw(value)
                };
                frame.render_widget(Clear, popup);
                frame.render_widget(
                    Paragraph::new(line)
                        .block(block)
                        .style(base_style)
                        .scroll((0, scroll.min(u16::MAX as usize) as u16)),
                    popup,
                );
                if self.error.is_none() && inner.width > 0 {
                    frame.set_cursor_position((inner.x + (cursor_column - scroll) as u16, inner.y));
                }
                frame.render_widget(Clear, layout[2]);
                frame.render_widget(
                    Paragraph::new(if field.secret() {
                        self.tr(
                            "Enter Подтвердить  Esc Отмена  Ctrl+V Вставить  Ctrl+T Показать  Ctrl+U Очистить",
                            "Enter Confirm  Esc Cancel  Ctrl+V Paste  Ctrl+T Reveal  Ctrl+U Clear",
                        )
                    } else {
                        self.tr(
                            "Enter Подтвердить  Esc Отмена  Ctrl+V Вставить  Ctrl+U Очистить",
                            "Enter Confirm  Esc Cancel  Ctrl+V Paste  Ctrl+U Clear",
                        )
                    })
                    .style(style),
                    layout[2],
                );
            }
        }
        if let Some(choice) = &self.choice {
            let mut popup = centered(area, 65, 70);
            let field = self.form.as_ref().map(|form| &form.fields[form.selected]);
            let title = field.map_or("", |field| field.key.as_str());
            if title == "progress_style" {
                popup.height = popup.height.min(choice.values.len() as u16 + 7);
                popup.y = area.y + (area.height - popup.height) / 2;
            }
            frame.render_widget(Clear, popup);
            frame.render_widget(Block::default().style(base_style), popup);
            let show_preview = title == "progress_style" && popup.height >= 8;
            let wizard_choice = self
                .form
                .as_ref()
                .is_some_and(|form| form.action == "download-wizard");
            let regions = if show_preview {
                Layout::default()
                    .constraints([
                        Constraint::Min(3),
                        Constraint::Length(5.min(popup.height - 4)),
                    ])
                    .split(popup)
                    .to_vec()
            } else {
                vec![popup]
            };
            let items: Vec<_> = choice
                .values
                .iter()
                .map(|value| {
                    let mut config = self.cfg.clone();
                    config[title] = if value == "true" {
                        json!(true)
                    } else if value == "false" {
                        json!(false)
                    } else {
                        json!(value)
                    };
                    ListItem::new(if wizard_choice {
                        download_field_value(
                            title,
                            value,
                            field.is_some_and(|field| field.kind == "bool"),
                            &self.cfg,
                        )
                    } else {
                        settings::value(&config, title)
                    })
                })
                .collect();
            frame.render_stateful_widget(
                List::new(items)
                    .block(
                        Block::default().borders(Borders::ALL).title(
                            if self
                                .form
                                .as_ref()
                                .is_some_and(|form| form.action == "setting")
                            {
                                settings::label(&self.cfg, title)
                            } else if wizard_choice {
                                setting_label(title, self.ru()).into()
                            } else {
                                title.into()
                            },
                        ),
                    )
                    .highlight_style(highlight)
                    .highlight_symbol("› "),
                regions[0],
                &mut ListState::default().with_selected(Some(choice.selected)),
            );
            if show_preview {
                let preview = regions[1];
                let selected_style = &choice.values[choice.selected];
                let width = preview.width.saturating_sub(12).min(44) as usize;
                let bar = render_progress_bar(65.0, width, selected_style);
                let padding = if preview.height >= 5 { "\n" } else { "" };
                frame.render_widget(
                    Paragraph::new(format!("{padding}{bar} 65%"))
                        .style(style)
                        .alignment(ratatui::layout::Alignment::Center)
                        .block(
                            Block::default()
                                .borders(Borders::ALL)
                                .title(self.tr(" Пример ", " Preview ")),
                        ),
                    preview,
                );
            }
        }
        if let Some(search) = &self.palette {
            let popup = centered(area, 80, 80);
            frame.render_widget(Clear, popup);
            frame.render_widget(Block::default().style(base_style), popup);
            let regions = Layout::default()
                .constraints([Constraint::Length(3), Constraint::Min(1)])
                .split(popup);
            frame.render_widget(
                Paragraph::new(search.as_str()).block(
                    Block::default()
                        .borders(Borders::ALL)
                        .title(self.tr(" Поиск действий ", " Search actions ")),
                ),
                regions[0],
            );
            let filtered = self.filtered(search);
            self.palette_selected = self.palette_selected.min(filtered.len().saturating_sub(1));
            let items: Vec<_> = filtered
                .iter()
                .map(|a| ListItem::new(if self.ru() { a.ru } else { a.en }))
                .collect();
            frame.render_stateful_widget(
                List::new(items)
                    .block(Block::default().borders(Borders::ALL))
                    .highlight_style(highlight),
                regions[1],
                &mut ListState::default().with_selected(Some(self.palette_selected)),
            );
        }
        if let Some(picker) = &self.picker {
            frame.render_widget(Clear, body);
            frame.render_widget(Block::default().style(base_style), body);
            let items: Vec<_> = picker
                .entries
                .iter()
                .map(|path| {
                    ListItem::new(format!(
                        "{} {}",
                        if path.is_dir() { "▸" } else { " " },
                        path.file_name().unwrap_or_default().to_string_lossy()
                    ))
                })
                .collect();
            frame.render_stateful_widget(
                List::new(items)
                    .block(
                        Block::default()
                            .borders(Borders::ALL)
                            .title(media::text_path(&picker.directory)),
                    )
                    .highlight_style(highlight),
                body,
                &mut ListState::default().with_selected(Some(picker.selected)),
            );
            frame.render_widget(
                Paragraph::new(self.tr(
                    "Enter Открыть/выбрать  Alt+Enter Выбрать папку  Backspace Вверх  Esc Назад",
                    "Enter Open/select  Alt+Enter Select folder  Backspace Parent  Esc Back",
                ))
                .style(style),
                layout[2],
            );
        }
        if let Some(error) = &self.error {
            let popup = centered(area, 85, 65);
            frame.render_widget(Clear, popup);
            frame.render_widget(Block::default().style(base_style), popup);
            frame.render_widget(
                Paragraph::new(format!("{error}\n\nEnter / Esc"))
                    .wrap(Wrap { trim: false })
                    .block(
                        Block::default()
                            .borders(Borders::ALL)
                            .title(self.tr(" Ошибка ", " Error ")),
                    ),
                popup,
            );
        }
        if let Some(confirm) = &self.confirm {
            let text = if confirm == "reset-settings" {
                self.tr(
                    "Сбросить все настройки к заводским?",
                    "Reset all settings to defaults?",
                )
            } else if confirm == "restore-editor" {
                self.tr("Восстановить сохранённый проект?", "Restore saved project?")
            } else if confirm.starts_with("batch:") {
                self.tr("Запустить проверенные файлы?", "Start validated files?")
            } else if confirm.starts_with("delete-preset:") {
                self.tr("Удалить сохранённый набор?", "Delete saved preset?")
            } else if confirm == "clear-history" {
                self.tr(
                    "Очистить историю? Файлы сохранятся.",
                    "Clear history? Media files are retained.",
                )
            } else {
                self.tr(
                    "Прервать активные задачи и выйти?",
                    "Interrupt active tasks and quit?",
                )
            };
            let popup = centered(area, 75, 35);
            frame.render_widget(Clear, popup);
            frame.render_widget(Block::default().style(base_style), popup);
            frame.render_widget(
                Paragraph::new(format!(
                    "{text}\n\n{}",
                    self.tr(
                        "Enter / Д / Y — Да    Esc / Н / N — Нет",
                        "Enter / Y — Yes    Esc / N — No",
                    )
                ))
                .wrap(Wrap { trim: false })
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .title(self.tr(" Подтверждение ", " Confirm ")),
                ),
                popup,
            );
        }
    }
}
fn centered(area: Rect, width: u16, height: u16) -> Rect {
    let columns = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - width) / 2),
            Constraint::Percentage(width),
            Constraint::Percentage((100 - width) / 2),
        ])
        .split(area);
    Layout::default()
        .constraints([
            Constraint::Percentage((100 - height) / 2),
            Constraint::Percentage(height),
            Constraint::Percentage((100 - height) / 2),
        ])
        .split(columns[1])[1]
}
fn ranges_source(args: &crate::cli::Arguments) -> String {
    args.positionals.first().cloned().unwrap_or_default()
}
pub async fn run() -> Result<()> {
    run_with_action(None).await
}

pub async fn run_download(command: &str) -> Result<()> {
    run_with_action(Some(command)).await
}

async fn run_with_action(action: Option<&str>) -> Result<()> {
    ensure!(
        io::stdin().is_terminal() && io::stdout().is_terminal(),
        "no interactive terminal detected (stdin/stdout is not a TTY); use --help for CLI commands"
    );
    let cfg = config::load()?;
    let queue = Queue::new(
        number(&cfg, "bg_queue_max", 3.0) as usize,
        Some(config::directory().join("tui_queue.json")),
    )?;
    terminal::enable_raw_mode()?;
    let _guard = TerminalGuard;
    execute!(io::stdout(), EnterAlternateScreen, crossterm::cursor::Hide)?;
    let mut terminal = Terminal::new(CrosstermBackend::new(io::stdout()))?;
    let mut app = App::new(cfg, queue.clone());
    if let Some(action) = action {
        app.open(action)?;
    }
    let mut previous_image = String::new();
    let mut announced = app
        .queue
        .list()
        .iter()
        .filter(|task| task.finalized)
        .map(|task| task.id)
        .collect::<std::collections::BTreeSet<_>>();
    let result = (|| -> Result<()> {
        while !app.quit {
            let size = terminal::size()?;
            let image = if app.screen == "home"
                && app.form.is_none()
                && app.palette.is_none()
                && app.choice.is_none()
                && app.error.is_none()
                && app.confirm.is_none()
            {
                terminal_image(&app.cfg, size.0, size.1).ok().flatten()
            } else {
                None
            };
            let stamp = image
                .as_ref()
                .map(|(stamp, _)| stamp.clone())
                .unwrap_or_default();
            let changed = stamp != previous_image;
            if changed && !previous_image.is_empty() {
                if string(&app.cfg, "logo_protocol") != "iterm2" {
                    execute!(
                        io::stdout(),
                        crossterm::style::Print("\x1b_Ga=d,d=A;\x1b\\")
                    )?;
                }
                terminal.clear()?;
            }
            terminal.draw(|frame| app.draw(frame))?;
            if changed {
                if let Some((_, escape)) = image {
                    print!("{escape}");
                    io::stdout().flush()?;
                }
                previous_image = stamp;
            }
            for task in app.queue.list() {
                if task.finalized && announced.insert(task.id) {
                    app.invalidate_history();
                    if config::boolean(&app.cfg, "notify_bell") {
                        print!("\x07");
                        io::stdout().flush()?;
                    }
                    if task.title == "Preview" && task.status == "done" {
                        let opener = if cfg!(target_os = "windows") {
                            "explorer.exe"
                        } else if cfg!(target_os = "macos") {
                            "open"
                        } else {
                            "xdg-open"
                        };
                        let _ = std::process::Command::new(opener)
                            .arg(&task.target)
                            .stdin(std::process::Stdio::null())
                            .stdout(std::process::Stdio::null())
                            .stderr(std::process::Stdio::null())
                            .spawn();
                    }
                }
            }
            if event::poll(Duration::from_millis(100))? {
                match event::read()? {
                    Event::Key(key) => {
                        if let Err(error) = app.key(key) {
                            app.error = Some(format!("{error:#}"));
                        }
                    }
                    Event::Resize(..) => {}
                    _ => {}
                }
            }
        }
        Ok(())
    })();
    queue.shutdown().await;
    result
}

fn download_mode_label(mode: &str, cfg: &Value) -> String {
    let russian = string(cfg, "language").starts_with("ru");
    match mode {
        "manual" => if russian {
            "Без пресета — настроить вручную"
        } else {
            "Without preset — manual setup"
        }
        .into(),
        "create" => if russian {
            "Создать пресет"
        } else {
            "Create preset"
        }
        .into(),
        _ => cfg["download_presets"]
            .as_array()
            .and_then(|presets| presets.iter().find(|preset| string(preset, "id") == mode))
            .map(|preset| string(preset, "name"))
            .unwrap_or_else(|| mode.into()),
    }
}

fn download_field_value(key: &str, value: &str, boolean: bool, cfg: &Value) -> String {
    let russian = string(cfg, "language").starts_with("ru");
    if key == "download_mode" {
        return download_mode_label(value, cfg);
    }
    if key == "proxy_url" || key == "video_password" {
        return "•".repeat(value.chars().count());
    }
    if boolean {
        return match (value == "true", russian) {
            (true, true) => "Вкл.",
            (false, true) => "Выкл.",
            (true, false) => "On",
            (false, false) => "Off",
        }
        .into();
    }
    if key == "quality" && !value.is_empty() {
        return match value {
            "1440" => "2K (1440p)".into(),
            "2160" => "4K (2160p)".into(),
            "4320" => "8K (4320p)".into(),
            _ => format!("{value}p"),
        };
    }
    if [
        "video_preset",
        "thumbnail_format",
        "cookies_mode",
        "proxy_mode",
    ]
    .contains(&key)
    {
        let config = json!({"language": cfg["language"], key: value});
        return settings::value(&config, key);
    }
    let label = match (key, value) {
        ("vcodec", "auto") => ("Авто", "Auto"),
        ("http_chunk_size", "" | "0") | ("sponsorblock", "off") => ("Выкл.", "Off"),
        ("quality", "") => ("Лучшая доступная", "Best available"),
        ("sponsorblock", "remove") => ("Вырезать сегменты", "Remove segments"),
        ("sponsorblock", "mark") => ("Отметить сегменты", "Mark segments"),
        _ => return value.into(),
    };
    if russian { label.0 } else { label.1 }.into()
}

fn field_choices(action: &str, key: &str) -> Vec<String> {
    if action == "download-wizard" && key == "vcodec" {
        return ["auto", "h264", "vp9", "av1"]
            .into_iter()
            .map(str::to_string)
            .collect();
    }
    let metadata = config::metadata();
    let group = match key {
        "theme" => "themes",
        "audio_format" => "audio_formats",
        "quality" if action == "download-wizard" => "video_heights",
        "thumbnail_format" => "thumbnail_format",
        "cookies_browser" => "browsers",
        "progress_style" => "progress_styles",
        "user_goal" => "user_goals",
        "logo_protocol" => "logo_protocols",
        "logo_ascii_preset" => "logo_ascii",
        _ => "",
    };
    if let Some(values) = metadata[group].as_array() {
        return values
            .iter()
            .filter_map(|v| v.as_str().or_else(|| v["id"].as_str()))
            .map(str::to_string)
            .collect();
    }
    if key == "preset" && action == "convert" {
        return config::convert_presets()
            .as_array()
            .unwrap()
            .iter()
            .map(|p| string(p, "id"))
            .collect();
    }
    if key == "video_preset" {
        return config::video_presets()
            .as_array()
            .unwrap()
            .iter()
            .map(|p| string(p, "id"))
            .collect();
    }
    let values: Vec<&str> = match key {
        "bg_queue_max" => vec!["1", "2", "3", "4"],
        "concurrent_fragments" => vec!["2", "4", "8", "16"],
        "http_chunk_size" => vec!["", "1M", "5M", "10M", "20M"],
        "language" => vec!["ru", "en", "en-US", "en-GB"],
        "cookies_mode" if action == "download-wizard" => vec!["default", "none", "file", "browser"],
        "cookies_mode" => vec!["none", "file", "browser"],
        "proxy_mode" if action == "download-wizard" => vec!["default", "system", "none", "custom"],
        "proxy_mode" => vec!["system", "none", "custom"],
        "sponsorblock" if action == "download-wizard" => vec!["off", "remove", "mark"],
        "transcode_mode" => vec!["embedded", "external"],
        "logo_mode" => vec!["ascii", "image", "none"],
        "vcodec" => vec![
            "copy",
            "libx264",
            "libx265",
            "libsvtav1",
            "prores_ks",
            "dnxhd",
        ],
        "acodec" => vec!["copy", "aac", "libopus", "flac", "pcm_s16le"],
        "container" => vec!["mp4", "mkv", "mov", "webm", "mp3", "flac", "wav"],
        "mode" if action.ends_with("aspect") => {
            vec!["crop", "letterbox", "blur", "stretch", "rotate", "flip"]
        }
        "mode" if action.ends_with("trim") => vec!["reencode", "copy"],
        "mode" if action.ends_with("subtitle") => vec!["burn", "embed", "extract"],
        "mode" if action.ends_with("concat") => vec!["filter", "demuxer"],
        "stream_type" => vec!["audio", "video", "subtitle"],
        _ => vec![],
    };
    values.into_iter().map(str::to_string).collect()
}

fn terminal_image(cfg: &Value, width: u16, height: u16) -> Result<Option<(String, String)>> {
    use base64::Engine;
    if string(cfg, "logo_mode") != "image" || width < 82 || height < 24 {
        return Ok(None);
    }
    let path = config::user_path(&string(cfg, "logo_image_path"));
    let metadata = std::fs::metadata(&path)?;
    ensure!(
        metadata.len() <= 16 * 1024 * 1024,
        "logo image is too large"
    );
    let bytes = std::fs::read(&path)?;
    let encoded = base64::engine::general_purpose::STANDARD.encode(&bytes);
    let column = tools_width(width, string(cfg, "language").starts_with("ru")) + 2;
    let mut escape = format!("\x1b7\x1b[5;{column}H");
    if string(cfg, "logo_protocol") == "iterm2" {
        escape.push_str(&format!(
            "\x1b]1337;File=inline=1;height=8;preserveAspectRatio=1:{encoded}\x07"
        ));
    } else {
        ensure!(
            bytes.starts_with(b"\x89PNG\r\n\x1a\n"),
            "Kitty logo must be PNG"
        );
        let chunks = encoded.as_bytes().chunks(4096).collect::<Vec<_>>();
        for (index, chunk) in chunks.iter().enumerate() {
            let more = usize::from(index + 1 < chunks.len());
            if index == 0 {
                escape.push_str(&format!("\x1b_Ga=T,f=100,t=d,r=8,m={more};"));
            } else {
                escape.push_str(&format!("\x1b_Gm={more};"));
            }
            escape.push_str(std::str::from_utf8(chunk)?);
            escape.push_str("\x1b\\");
        }
    }
    escape.push_str("\x1b8");
    let stamp = format!(
        "{width}:{height}:{}:{:?}:{}",
        path.display(),
        metadata.modified()?,
        string(cfg, "logo_protocol")
    );
    Ok(Some((stamp, escape)))
}

fn tools_width(width: u16, russian: bool) -> u16 {
    let longest = actions()
        .iter()
        .filter(|action| action.category < 2)
        .map(|action| if russian { action.ru } else { action.en })
        .map(|label| label.chars().count() as u16)
        .max()
        .unwrap_or(20);
    (longest + 4).clamp(24, 34).min((width * 2 / 5).max(10))
}

fn setting_label(key: &str, russian: bool) -> &str {
    match (key, russian) {
        ("url", _) => "URL",
        ("output_dir", true) => "Куда сохранить",
        ("output_dir", false) => "Save to",
        ("output_template", true) => "Шаблон имени файла",
        ("output_template", false) => "File name template",
        ("quality", true) => "Макс. разрешение видео",
        ("quality", false) => "Max video resolution",
        ("video_preset", true) => "Профиль обработки видео",
        ("video_preset", false) => "Video conversion profile",
        ("vcodec", true) => "Предпочитаемый видеокодек",
        ("vcodec", false) => "Preferred video codec",
        ("fps_limit", true) => "Макс. частота кадров",
        ("fps_limit", false) => "Max frame rate",
        ("audio_only", true) => "Только аудио",
        ("audio_only", false) => "Audio only",
        ("audio_format", true) => "Формат аудио",
        ("audio_format", false) => "Audio format",
        ("audio_quality", true) => "Качество аудио",
        ("audio_quality", false) => "Audio quality",
        ("thumbnail_format", true) => "Формат обложки",
        ("thumbnail_format", false) => "Thumbnail format",
        ("http_chunk_size", true) => "Размер блока HTTP",
        ("http_chunk_size", false) => "HTTP chunk size",
        ("preset_name", true) => "Название пресета",
        ("preset_name", false) => "Preset name",
        ("windows_filenames", true) => "Имена файлов для Windows",
        ("windows_filenames", false) => "Windows-compatible names",
        ("restrict_filenames", true) => "Простые имена файлов",
        ("restrict_filenames", false) => "Simple file names",
        ("force_overwrite", true) => "Заменять существующие файлы",
        ("force_overwrite", false) => "Overwrite existing files",
        ("no_mtime", true) => "Использовать дату загрузки",
        ("no_mtime", false) => "Use download date",
        ("use_archive", true) => "Пропускать скачанное",
        ("use_archive", false) => "Skip items already downloaded",
        ("subs_enabled", true) => "Скачивать субтитры",
        ("subs_enabled", false) => "Download subtitles",
        ("auto_subs", true) => "Автоматические субтитры",
        ("auto_subs", false) => "Auto-generated subtitles",
        ("embed_subs", true) => "Встраивать субтитры",
        ("embed_subs", false) => "Embed subtitles",
        ("sub_langs", true) => "Языки субтитров",
        ("sub_langs", false) => "Subtitle languages",
        ("concurrent_fragments", true) => "Фрагментов одновременно",
        ("concurrent_fragments", false) => "Concurrent fragments",
        ("retries", true) => "Повторные попытки",
        ("retries", false) => "Retry attempts",
        ("ratelimit", true) => "Ограничение скорости",
        ("ratelimit", false) => "Speed limit",
        ("cookies_mode", true) => "Авторизация через cookies",
        ("cookies_mode", false) => "Sign in with cookies",
        ("cookies_browser", true) => "Браузер для cookies",
        ("cookies_browser", false) => "Browser for cookies",
        ("cookies_file", true) => "Файл cookies",
        ("cookies_file", false) => "Cookies file",
        ("proxy_mode", true) => "Подключение через прокси",
        ("proxy_mode", false) => "Proxy connection",
        ("proxy_url", true) => "Адрес прокси",
        ("proxy_url", false) => "Proxy address",
        ("geobypass", true) => "Обход ограничений по региону",
        ("geobypass", false) => "Bypass region restrictions",
        ("video_password", true) => "Пароль видео",
        ("video_password", false) => "Video password",
        ("live_start", true) => "Скачать трансляцию с начала",
        ("live_start", false) => "Download stream from beginning",
        ("embed_metadata", true) => "Встраивать метаданные",
        ("embed_metadata", false) => "Embed metadata",
        ("embed_thumbnail", true) => "Встраивать обложку",
        ("embed_thumbnail", false) => "Embed thumbnail",
        ("embed_chapters", true) => "Встраивать главы",
        ("embed_chapters", false) => "Embed chapters",
        ("split_chapters", true) => "Делить файл по главам",
        ("split_chapters", false) => "Split file by chapter",
        ("write_extra", true) => "Сохранять описание и обложку",
        ("write_extra", false) => "Save description and thumbnail",
        ("sponsorblock", true) => "Рекламные сегменты (SponsorBlock)",
        ("sponsorblock", false) => "SponsorBlock segments",
        ("download_section", true) => "Отрезок по времени",
        ("download_section", false) => "Time range to download",
        ("custom_ext", true) => "Расширение файла",
        ("custom_ext", false) => "File extension",
        ("custom_flags", true) => "Аргументы FFmpeg",
        ("custom_flags", false) => "FFmpeg arguments",
        ("download_mode", true) => "Пресет / ручная настройка",
        ("download_mode", false) => "Preset / manual setup",
        ("use_terminal_palette", true) => "Палитра цветов терминала",
        ("use_terminal_palette", false) => "Terminal color palette",
        ("use_terminal_bg", true) => "Фон терминала",
        ("use_terminal_bg", false) => "Terminal background",
        ("theme", true) => "Тема",
        ("theme", false) => "Theme",
        _ => key,
    }
}

// Keep the preview and real task display identical to the original TUI styles.
fn render_progress_bar(percent: f64, width: usize, style: &str) -> String {
    let percent = if percent.is_finite() {
        percent.clamp(0.0, 100.0)
    } else {
        0.0
    };
    let inner_width = width.saturating_sub(2).max(1);
    let filled = (inner_width as f64 * percent / 100.0) as usize;
    let unfilled = inner_width - filled;
    let bar = match style {
        "dots" => format!("{}{}", "●".repeat(filled), "○".repeat(unfilled)),
        "minimal" => format!("{}{}", "#".repeat(filled), "-".repeat(unfilled)),
        "classic" => {
            let arrow = if filled > 0 && unfilled > 0 { ">" } else { "" };
            format!(
                "{}{}{}",
                "=".repeat(filled),
                arrow,
                " ".repeat(unfilled.saturating_sub(arrow.len()))
            )
        }
        _ => format!("{}{}", "█".repeat(filled), "░".repeat(unfilled)),
    };
    format!("[{bar}]")
}

#[cfg(test)]
mod tests {
    use super::*;
    fn app() -> App {
        App::new(config::defaults(), Queue::new(3, None).unwrap())
    }
    fn next_download(app: &mut App) {
        app.key(KeyEvent::new(KeyCode::Char('s'), KeyModifiers::CONTROL))
            .unwrap();
    }

    #[test]
    fn download_wizard_selects_presets_and_keeps_edits_when_going_back() {
        let mut app = app();
        app.cfg["download_presets"] = json!([{"id":"saved", "name":"VK", "fields":{"quality":"1080", "http_chunk_size":"10M", "embed_thumbnail":false, "auto_subs":"falses"}}]);
        app.open("download").unwrap();
        assert_eq!(app.form.as_ref().unwrap().fields.len(), 1);
        app.form.as_mut().unwrap().fields[0].value = " https://example.com/video ".into();
        next_download(&mut app);
        assert!(app.form.is_none());
        assert!(app.choice.is_none());
        let mut terminal = Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
        terminal.draw(|frame| app.draw(frame)).unwrap();
        let rendered = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|cell| cell.symbol())
            .collect::<String>();
        for label in ["Without preset", "Create preset", "VK", "Enter Next"] {
            assert!(rendered.contains(label), "{label}");
        }
        for key in [
            KeyCode::Down,
            KeyCode::Down,
            KeyCode::Up,
            KeyCode::Down,
            KeyCode::Enter,
        ] {
            app.key(KeyEvent::new(key, KeyModifiers::NONE)).unwrap();
        }
        assert_eq!(app.download_wizard.as_ref().unwrap().step, 2);
        app.key(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE))
            .unwrap();
        app.key(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE))
            .unwrap();
        assert_eq!(
            app.form.as_ref().unwrap().fields[app.form.as_ref().unwrap().selected].key,
            "auto_subs"
        );
        app.key(KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE))
            .unwrap();
        app.key(KeyEvent::new(KeyCode::Backspace, KeyModifiers::NONE))
            .unwrap();
        app.key(KeyEvent::new(KeyCode::F(2), KeyModifiers::NONE))
            .unwrap();
        app.key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
            .unwrap();
        assert!(app.choice.is_none());
        assert!(app.picker.is_none());
        let fields = &mut app.form.as_mut().unwrap().fields;
        assert!(
            fields
                .iter()
                .any(|field| field.key == "http_chunk_size" && field.value == "10M")
        );
        fields
            .iter_mut()
            .find(|field| field.key == "quality")
            .unwrap()
            .value = "720".into();
        assert!(
            app.key(KeyEvent::new(KeyCode::Char('s'), KeyModifiers::CONTROL))
                .unwrap_err()
                .to_string()
                .contains("Enable subtitle downloads")
        );
        app.form
            .as_mut()
            .unwrap()
            .fields
            .iter_mut()
            .find(|field| field.key == "subs_enabled")
            .unwrap()
            .toggle();
        next_download(&mut app);
        assert_eq!(app.download_wizard.as_ref().unwrap().step, 3);
        assert_eq!(
            app.download_wizard.as_ref().unwrap().values["auto_subs"],
            true
        );
        assert_eq!(
            app.download_wizard.as_ref().unwrap().values["embed_thumbnail"],
            false
        );
        app.key(KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE))
            .unwrap();
        app.key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE))
            .unwrap();
        assert_eq!(app.download_wizard.as_ref().unwrap().step, 2);
        assert!(
            app.form
                .as_ref()
                .unwrap()
                .fields
                .iter()
                .any(|field| field.key == "quality" && field.value == "720")
        );
        assert!(
            app.form
                .as_ref()
                .unwrap()
                .fields
                .iter()
                .any(|field| field.key == "embed_thumbnail" && field.kind == "bool")
        );
        assert_eq!(app.cfg["download_presets"][0]["fields"]["quality"], "1080");
        for _ in 0..3 {
            app.key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE))
                .unwrap();
        }
        assert!(app.download_wizard.is_none());
        assert!(app.queue.list().is_empty());
    }

    #[test]
    fn download_wizard_validates_url_new_preset_and_chunk_size_before_review() {
        let mut app = app();
        app.open("audio-download").unwrap();
        app.key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
            .unwrap();
        assert!(
            app.key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
                .is_err()
        );
        assert!(app.form.as_ref().unwrap().input.is_some());
        for character in "https://example.com/audio".chars() {
            app.key(KeyEvent::new(KeyCode::Char(character), KeyModifiers::NONE))
                .unwrap();
        }
        app.key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
            .unwrap();
        next_download(&mut app);
        assert_eq!(app.download_wizard.as_ref().unwrap().step, 1);
        app.key(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE))
            .unwrap();
        app.key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
            .unwrap();
        assert!(
            app.download_wizard.as_ref().unwrap().values["audio_only"]
                .as_bool()
                .unwrap()
        );
        assert!(
            app.key(KeyEvent::new(KeyCode::Char('s'), KeyModifiers::CONTROL))
                .is_err()
        );
        let fields = &mut app.form.as_mut().unwrap().fields;
        fields
            .iter_mut()
            .find(|field| field.key == "preset_name")
            .unwrap()
            .value = "Audio".into();
        fields
            .iter_mut()
            .find(|field| field.key == "http_chunk_size")
            .unwrap()
            .value = "bad".into();
        assert!(
            app.key(KeyEvent::new(KeyCode::Char('s'), KeyModifiers::CONTROL))
                .is_err()
        );
        app.form
            .as_mut()
            .unwrap()
            .fields
            .iter_mut()
            .find(|field| field.key == "http_chunk_size")
            .unwrap()
            .value = "10M".into();
        next_download(&mut app);
        assert_eq!(app.download_wizard.as_ref().unwrap().step, 3);
        assert!(app.cfg["download_presets"].as_array().unwrap().is_empty());
        assert!(app.queue.list().is_empty());
        for (width, height) in [(80, 24), (40, 12)] {
            let mut terminal =
                Terminal::new(ratatui::backend::TestBackend::new(width, height)).unwrap();
            terminal.draw(|frame| app.draw(frame)).unwrap();
        }
    }

    #[test]
    fn manual_download_starts_without_saved_defaults_and_exposes_download_codecs() {
        let mut app = app();
        app.cfg["preset_defaults"]["quality"] = json!("240");
        app.open("playlist").unwrap();
        app.form.as_mut().unwrap().fields[0].value = "https://example.com/playlist".into();
        next_download(&mut app);
        app.key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
            .unwrap();
        assert_eq!(app.download_wizard.as_ref().unwrap().values["quality"], "");
        assert_eq!(
            field_choices("download-wizard", "vcodec"),
            ["auto", "h264", "vp9", "av1"]
        );
    }

    #[test]
    fn choices_start_at_current_values_and_cancel_preserves_them() {
        let mut app = app();
        app.cfg["language"] = json!("en-US");
        app.cfg["theme"] = json!("rose_pine");
        app.open("settings").unwrap();
        for key in [
            "theme",
            "language",
            "audio_format",
            "video_preset",
            "thumbnail_format",
            "transcode_mode",
            "logo_mode",
            "progress_style",
        ] {
            let saved = string(&app.cfg, key);
            app.edit_setting(key).unwrap();
            let choice = app.choice.as_ref().unwrap();
            assert_eq!(choice.values[choice.selected], saved, "{key}");
            app.key(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE))
                .unwrap();
            app.key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE))
                .unwrap();
            assert_eq!(app.form.as_ref().unwrap().fields[0].value, saved);
            app.key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE))
                .unwrap();
            assert_eq!(string(&app.cfg, key), saved);
        }
        let choice = Choice::new(vec!["one".into(), "two".into()], "custom");
        assert_eq!(choice.values[choice.selected], "custom");
    }

    #[test]
    fn settings_version_is_gray_and_remains_visible_when_scrolling() {
        let mut app = app();
        app.open("settings").unwrap();
        let mut terminal = Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
        for category in 0..settings::CATEGORIES.len() {
            app.settings.category = category;
            app.settings.selected = settings::rows(category, &app.cfg).len() - 1;
            terminal.draw(|frame| app.draw(frame)).unwrap();
            let buffer = terminal.backend().buffer();
            for (offset, character) in crate::VERSION.chars().enumerate() {
                let cell = &buffer[(2 + offset as u16, 21)];
                assert_eq!(cell.symbol(), character.to_string());
                assert_eq!(cell.fg, ratatui::style::Color::DarkGray);
            }
        }
    }

    #[test]
    fn progress_style_preview_tracks_highlight_without_saving() {
        let mut app = app();
        app.open("settings").unwrap();
        let saved = app.cfg["progress_style"].clone();
        app.edit_setting("progress_style").unwrap();
        let mut terminal = Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
        for style in ["blocks", "classic", "dots", "minimal"] {
            terminal.draw(|frame| app.draw(frame)).unwrap();
            let buffer = terminal.backend().buffer();
            let rendered = buffer
                .content
                .iter()
                .map(|cell| cell.symbol())
                .collect::<String>();
            assert!(rendered.contains("Preview"));
            assert!(rendered.contains(&render_progress_bar(65.0, 40, style)));
            assert_eq!(app.cfg["progress_style"], saved);
            app.key(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE))
                .unwrap();
        }
        for (width, height) in [(24, 8), (40, 12)] {
            let mut small =
                Terminal::new(ratatui::backend::TestBackend::new(width, height)).unwrap();
            small.draw(|frame| app.draw(frame)).unwrap();
        }
        app.key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE))
            .unwrap();
        assert_eq!(app.cfg["progress_style"], saved);
    }

    #[test]
    fn settings_tabs_cycle_locally_and_open_the_selected_field() {
        let mut app = app();
        app.cfg["language"] = json!("ru");
        for _ in 0..2 {
            app.key(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE))
                .unwrap();
        }
        assert_eq!(app.screen, "settings");
        assert_eq!(app.tab, 2);
        app.key(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE))
            .unwrap();
        assert_eq!(app.settings.category, 0);
        assert_eq!(app.settings.selected, 1);
        app.key(KeyEvent::new(KeyCode::BackTab, KeyModifiers::SHIFT))
            .unwrap();
        assert_eq!(app.settings.category, 3);
        assert_eq!(app.settings.selected, 0);
        for _ in 0..2 {
            app.key(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE))
                .unwrap();
        }
        assert_eq!(app.settings.category, 1);
        app.key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
            .unwrap();
        assert_eq!(app.form.as_ref().unwrap().fields[0].key, "video_preset");
        assert!(app.choice.is_some());
        for _ in 0..3 {
            app.key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE))
                .unwrap();
        }
        assert_eq!(app.screen, "home");
        assert_eq!(app.tab, 1);
    }

    #[test]
    fn settings_render_command_line_flags_only_when_enabled() {
        let mut app = app();
        app.cfg["language"] = json!("ru");
        app.open("settings").unwrap();
        let mut terminal = Terminal::new(ratatui::backend::TestBackend::new(140, 30)).unwrap();
        for show_flags in [true, false] {
            app.cfg["show_cli_flags"] = json!(show_flags);
            terminal.draw(|frame| app.draw(frame)).unwrap();
            let buffer = terminal.backend().buffer();
            let rendered = buffer
                .content
                .iter()
                .map(|cell| cell.symbol())
                .collect::<String>();
            assert_eq!(rendered.contains("[--download-archive]"), show_flags);
            assert!(rendered.contains("Общие"));
            assert!(rendered.contains("Интерфейс"));
            let value_column = (0..140).find(|x| buffer[(*x, 6)].symbol() == "Р").unwrap();
            assert_eq!(buffer[(value_column, 5)].symbol(), "/");
        }
        assert_eq!(tools_width(140, true), 30);
        app.select_tab(0);
        terminal.draw(|frame| app.draw(frame)).unwrap();
        assert_eq!(terminal.backend().buffer()[(0, 8)].symbol(), "└");
    }

    #[test]
    fn download_tabs_keep_changes_and_show_them_in_review() {
        let mut app = app();
        app.open("download").unwrap();
        app.form.as_mut().unwrap().fields[0].value = "https://example.com/video".into();
        next_download(&mut app);
        app.key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
            .unwrap();

        let form = app.form.as_ref().unwrap();
        assert_eq!(form.fields[form.selected].key, "output_dir");
        app.key(KeyEvent::new(KeyCode::BackTab, KeyModifiers::SHIFT))
            .unwrap();
        assert_eq!(app.form.as_ref().unwrap().section, Some(4));
        app.key(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE))
            .unwrap();
        app.key(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE))
            .unwrap();
        app.key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
            .unwrap();
        let choice = app.choice.as_ref().unwrap();
        for height in ["420", "480", "720", "1080", "1440", "2160"] {
            assert!(choice.values.iter().any(|value| value == height));
        }
        for _ in 0..choice
            .values
            .iter()
            .position(|value| value == "720")
            .unwrap()
        {
            app.key(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE))
                .unwrap();
        }
        app.key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
            .unwrap();
        app.key(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE))
            .unwrap();
        app.key(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE))
            .unwrap();
        let form = app.form.as_ref().unwrap();
        assert_eq!(form.fields[form.selected].key, "http_chunk_size");
        app.key(KeyEvent::new(KeyCode::Right, KeyModifiers::NONE))
            .unwrap();
        app.key(KeyEvent::new(KeyCode::BackTab, KeyModifiers::SHIFT))
            .unwrap();
        app.key(KeyEvent::new(KeyCode::BackTab, KeyModifiers::SHIFT))
            .unwrap();
        let form = app.form.as_ref().unwrap();
        assert_eq!(form.fields[form.selected].value, "720");
        app.key(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE))
            .unwrap();
        let form = app.form.as_ref().unwrap();
        assert_eq!(form.fields[form.selected].key, "video_preset");
        next_download(&mut app);

        let wizard = app.download_wizard.as_ref().unwrap();
        assert_eq!(wizard.step, 3);
        assert_eq!(wizard.values["quality"], "720");
        assert_eq!(wizard.values["http_chunk_size"], "1M");
        app.key(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE))
            .unwrap();
        for (width, height) in [(24, 8), (80, 24)] {
            let mut terminal =
                Terminal::new(ratatui::backend::TestBackend::new(width, height)).unwrap();
            terminal.draw(|frame| app.draw(frame)).unwrap();
            let rendered = terminal
                .backend()
                .buffer()
                .content
                .iter()
                .map(|cell| cell.symbol())
                .collect::<String>();
            assert!(rendered.contains("Video & audio"));
            if width == 80 {
                assert!(rendered.contains("Max video resolution"));
                assert!(rendered.contains("720"));
                assert!(!rendered.contains("HTTP chunk size"));
            }
        }
    }

    #[test]
    fn every_screen_and_modal_fits_small_terminals() {
        for (width, height) in [(1, 1), (23, 7), (24, 8), (40, 12), (80, 24), (160, 50)] {
            for screen in [
                "home",
                "settings",
                "queue",
                "editor",
                "add-operation",
                "text",
            ] {
                let mut app = app();
                app.screen = screen.into();
                app.selected = usize::MAX;
                app.palette_selected = usize::MAX;
                let mut terminal =
                    Terminal::new(ratatui::backend::TestBackend::new(width, height)).unwrap();
                terminal.draw(|frame| app.draw(frame)).unwrap();
                app.palette = Some("не найдено".into());
                terminal.draw(|frame| app.draw(frame)).unwrap();
                app.palette = None;
                app.open("settings").unwrap();
                terminal.draw(|frame| app.draw(frame)).unwrap();
                app.error = Some("Invalid value".into());
                terminal.draw(|frame| app.draw(frame)).unwrap();
                app.confirm = Some("quit".into());
                terminal.draw(|frame| app.draw(frame)).unwrap();
            }
        }
    }
    #[test]
    fn palette_searches_russian_english_and_multiple_terms() {
        let app = app();
        assert!(
            app.filtered("video")
                .iter()
                .any(|a| a.command == "download")
        );
        assert!(
            app.filtered("скачать видео")
                .iter()
                .any(|a| a.command == "download")
        );
        assert!(app.filtered("QUEUE").iter().any(|a| a.command == "queue"));
        assert!(app.filtered("nonexistent").is_empty());
    }
    #[test]
    fn keyboard_forms_support_choices_and_preserve_validation_errors() {
        let mut app = app();
        app.open("theme").unwrap();
        let before = app.form.as_ref().unwrap().fields[0].value.clone();
        app.key(KeyEvent::new(KeyCode::Right, KeyModifiers::NONE))
            .unwrap();
        assert_ne!(app.form.as_ref().unwrap().fields[0].value, before);
        app.error = Some("invalid input".into());
        app.key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE))
            .unwrap();
        assert!(app.error.is_none());
        assert!(app.form.is_some());
        app.key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE))
            .unwrap();
        assert!(app.form.is_none());
    }

    #[test]
    fn text_input_supports_word_editing_and_secret_toggle() {
        let mut input = TextInput::new("one two three");
        input.key(KeyEvent::new(KeyCode::Char('w'), KeyModifiers::CONTROL));
        assert_eq!(input.characters.iter().collect::<String>(), "one two ");
        input.key(KeyEvent::new(KeyCode::Char('a'), KeyModifiers::CONTROL));
        assert_eq!(input.cursor, 0);
        input.key(KeyEvent::new(KeyCode::Right, KeyModifiers::CONTROL));
        assert_eq!(input.cursor, 4);
        input.key(KeyEvent::new(KeyCode::Char('e'), KeyModifiers::CONTROL));
        assert_eq!(input.cursor, input.characters.len());
        assert!(!input.reveal_secret);
        input.key(KeyEvent::new(KeyCode::Char('t'), KeyModifiers::CONTROL));
        assert!(input.reveal_secret);
        input.insert_text("four\nfive");
        assert_eq!(
            input.characters.iter().collect::<String>(),
            "one two fourfive"
        );
    }

    #[test]
    fn down_navigation_clamps_and_ranges_show_cursor_and_clean_start() {
        let mut app = app();
        for _ in 0..25 {
            app.key(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE))
                .unwrap();
        }
        let max_home = actions().iter().filter(|a| a.category == app.tab).count() - 1;
        assert_eq!(app.selected, max_home);

        app.ranges = Some(Ranges {
            input: "clip.mp4".into(),
            cursor: 5.0,
            start: None,
            duration: 10.0,
            fps: 25.0,
            ranges: Vec::new(),
            undo: Vec::new(),
            redo: Vec::new(),
            wave: vec![0.2; 11],
        });
        app.screen = "ranges".into();
        let mut terminal = Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
        terminal.draw(|frame| app.draw(frame)).unwrap();
        let rendered = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|cell| cell.symbol())
            .collect::<String>();
        assert!(rendered.contains("Start: not set"));
        assert!(!rendered.contains("None"));
        assert!(rendered.contains('│'));

        app.key(KeyEvent::new(KeyCode::End, KeyModifiers::NONE))
            .unwrap();
        assert_eq!(app.ranges.as_ref().unwrap().cursor, 10.0);
        app.key(KeyEvent::new(KeyCode::Home, KeyModifiers::NONE))
            .unwrap();
        assert_eq!(app.ranges.as_ref().unwrap().cursor, 0.0);
    }
}
