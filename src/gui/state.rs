use crate::{
    config,
    gui::{i18n::I18n, theme::Palette},
    media::{self, Operation, Pipeline},
    queue::Queue,
};
use eframe::egui::TextureHandle;
use serde_json::{Value, json};
use std::{
    collections::{HashMap, HashSet},
    path::PathBuf,
    sync::mpsc::{Receiver, Sender},
    time::Instant,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    Home,
    Queue,
    Library,
    Workspace,
    Convert,
    Presets,
    History,
    Doctor,
    Settings,
}

impl View {
    pub const MAIN_NAV: [View; 8] = [
        View::Home,
        View::Queue,
        View::Library,
        View::Workspace,
        View::Convert,
        View::Presets,
        View::History,
        View::Doctor,
    ];

    pub fn title_key(self) -> &'static str {
        match self {
            View::Home => "slotsTitle",
            View::Queue => "taskQueue",
            View::Library => "libraryTitle",
            View::Workspace => "editorTitle",
            View::Convert => "convertTitle",
            View::Presets => "presetsTitle",
            View::History => "history",
            View::Doctor => "systemTitle",
            View::Settings => "settingsTitle",
        }
    }

    pub fn step_main(self, forward: bool) -> View {
        let len = Self::MAIN_NAV.len();
        let idx = Self::MAIN_NAV
            .iter()
            .position(|&view| view == self)
            .unwrap_or(0);
        let next = if forward {
            (idx + 1) % len
        } else {
            (idx + len - 1) % len
        };
        Self::MAIN_NAV[next]
    }

    pub fn shortcut_label(self) -> &'static str {
        if cfg!(target_os = "macos") {
            match self {
                View::Home => "⌘1",
                View::Queue => "⌘2",
                View::Library => "⌘3",
                View::Workspace => "⌘4",
                View::Convert => "⌘5",
                View::Presets => "⌘6",
                View::History => "⌘7",
                View::Doctor => "⌘8",
                View::Settings => "⌘,",
            }
        } else {
            match self {
                View::Home => "Ctrl+1",
                View::Queue => "Ctrl+2",
                View::Library => "Ctrl+3",
                View::Workspace => "Ctrl+4",
                View::Convert => "Ctrl+5",
                View::Presets => "Ctrl+6",
                View::History => "Ctrl+7",
                View::Doctor => "Ctrl+8",
                View::Settings => "Ctrl+,",
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TaskFilter {
    All,
    Active,
    Done,
    Issues,
}

impl TaskFilter {
    pub fn matches(self, status: &str) -> bool {
        match self {
            TaskFilter::All => true,
            TaskFilter::Active => status == "queued" || status == "running",
            TaskFilter::Done => status == "done" || status == "completed",
            TaskFilter::Issues => {
                status == "error"
                    || status == "failed"
                    || status == "cancelled"
                    || status == "interrupted"
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsTab {
    General,
    Codecs,
    Network,
    Tools,
    Interface,
}

impl SettingsTab {
    pub const ALL: [SettingsTab; 5] = [
        SettingsTab::General,
        SettingsTab::Codecs,
        SettingsTab::Network,
        SettingsTab::Tools,
        SettingsTab::Interface,
    ];

    pub fn step(self, forward: bool) -> SettingsTab {
        let len = Self::ALL.len();
        let idx = Self::ALL.iter().position(|&tab| tab == self).unwrap_or(0);
        let next = if forward {
            (idx + 1) % len
        } else {
            (idx + len - 1) % len
        };
        Self::ALL[next]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PresetTab {
    General,
    Codecs,
    Subtitles,
    Network,
    Auth,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditorSection {
    File,
    Video,
    Audio,
    Cut,
    Filter,
    Subtitles,
    Metadata,
    Inspector,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InspectorTab {
    Streams,
    Format,
    Raw,
}

pub struct SlidingIndicator<T> {
    pub active: T,
    pub from_y: f32,
    pub last_y: Option<f32>,
    pub anim_start: Option<Instant>,
}

impl<T: Copy + PartialEq> SlidingIndicator<T> {
    pub fn new(initial: T) -> Self {
        Self {
            active: initial,
            from_y: 0.0,
            last_y: None,
            anim_start: None,
        }
    }

    pub fn current_y(&mut self, target: T, target_y: f32, context: &eframe::egui::Context) -> f32 {
        if self.active != target {
            self.from_y = self.last_y.unwrap_or(target_y);
            self.anim_start = Some(Instant::now());
            self.active = target;
        }
        let current_y = if let Some(start) = self.anim_start {
            let duration = 0.24_f32;
            let raw_t = (start.elapsed().as_secs_f32() / duration).clamp(0.0, 1.0);
            if raw_t >= 1.0 {
                self.anim_start = None;
                target_y
            } else {
                let eased_t = 1.0 - (1.0 - raw_t).powi(4);
                context.request_repaint();
                self.from_y + (target_y - self.from_y) * eased_t
            }
        } else {
            target_y
        };
        self.last_y = Some(current_y);
        current_y
    }
}

pub enum BgMessage {
    Dependencies(Value),
    YtDlpUpdated(Result<String, String>),
    ToolChecked {
        name: String,
        result: String,
        ok: bool,
    },
    ProbeResult {
        path: String,
        result: Result<Value, String>,
    },
    WaveformResult(Result<Value, String>),
    ThumbnailReady {
        path: String,
        width: usize,
        height: usize,
        rgba: Vec<u8>,
    },
    PreviewReady(Result<String, String>),
}

pub struct Toast {
    pub message: String,
    pub is_error: bool,
    pub expires_at: Instant,
}

pub struct DownloadForm {
    pub urls: String,
    pub whole_playlist: bool,
    pub mode: String, // "media", "audio", "png", "jpg", "webp"
    pub panel_open: bool,
    pub output_dir: String,
    pub saved_preset_id: String,
    pub audio_only: bool,
    pub video_preset: String,
    pub quality: String,
    pub vcodec: String,
    pub fps_limit: String,
    pub audio_format: String,
    pub audio_quality: String,
    pub time_range: String,
    pub subs_enabled: bool,
    pub sponsorblock: bool,
    pub embed_metadata: bool,
    pub embed_thumbnail: bool,
    pub json_overrides: String,
    pub filter: TaskFilter,
    pub expanded_logs: HashSet<u64>,
    pub hidden_done_ids: HashSet<u64>,
}

impl Default for DownloadForm {
    fn default() -> Self {
        Self {
            urls: String::new(),
            whole_playlist: false,
            mode: "media".to_string(),
            panel_open: false,
            output_dir: String::new(),
            saved_preset_id: String::new(),
            audio_only: false,
            video_preset: "default".to_string(),
            quality: String::new(),
            vcodec: "auto".to_string(),
            fps_limit: String::new(),
            audio_format: "mp3".to_string(),
            audio_quality: "0".to_string(),
            time_range: String::new(),
            subs_enabled: false,
            sponsorblock: false,
            embed_metadata: true,
            embed_thumbnail: true,
            json_overrides: String::new(),
            filter: TaskFilter::All,
            expanded_logs: HashSet::new(),
            hidden_done_ids: HashSet::new(),
        }
    }
}

pub struct BrowseState {
    pub current_dir: PathBuf,
    pub parent_dir: String,
    pub dirs: Vec<String>,
    pub files: Vec<Value>,
}

impl BrowseState {
    pub fn empty(start: PathBuf) -> Self {
        Self {
            current_dir: start,
            parent_dir: String::new(),
            dirs: Vec::new(),
            files: Vec::new(),
        }
    }
}

pub struct EditorState {
    pub section: EditorSection,
    pub inspector_tab: InspectorTab,
    pub input_path: String,
    pub open_path_input: String,
    pub output_path: String,
    pub target_megabytes: String,
    pub two_pass: bool,
    pub overwrite: bool,
    pub operations: Vec<Operation>,
    pub command_preview: String,
    pub probe_data: Option<Value>,
    pub probe_error: String,
    pub waveform_start: String,
    pub waveform_peaks: Vec<f32>,
    pub preview_path: String,
    pub preview_busy: bool,
    pub browse: BrowseState,

    // Quick section forms
    pub video_container: String,
    pub video_codec: String,
    pub video_crf: String,
    pub video_preset: String,

    pub audio_volume: String,
    pub audio_extra: String,
    pub audio_normalize: bool,
    pub audio_shortest: bool,

    pub cut_start: String,
    pub cut_end: String,
    pub cut_copy: bool,
    pub aspect_ratio: String,
    pub aspect_mode: String,
    pub aspect_resolution: String,

    pub filter_vf: String,
    pub filter_af: String,

    pub subs_mode: String,
    pub subs_file: String,

    pub meta_title: String,
    pub meta_artist: String,

    // Dialogs
    pub json_dialog_open: bool,
    pub json_dialog_text: String,
    pub json_dialog_error: String,

    pub action_presets_open: bool,
    pub action_presets: Vec<Value>,
    pub action_preset_selected: usize,
    pub action_preset_name: String,

    pub batch_open: bool,
    pub batch_files: String,
    pub batch_dir: String,
    pub batch_template: String,
    pub batch_skip_invalid: bool,
    pub batch_report: String,
}

impl EditorState {
    pub fn new(start_dir: PathBuf) -> Self {
        Self {
            section: EditorSection::File,
            inspector_tab: InspectorTab::Streams,
            input_path: String::new(),
            open_path_input: String::new(),
            output_path: String::new(),
            target_megabytes: String::new(),
            two_pass: true,
            overwrite: false,
            operations: Vec::new(),
            command_preview: String::new(),
            probe_data: None,
            probe_error: String::new(),
            waveform_start: "0".to_string(),
            waveform_peaks: Vec::new(),
            preview_path: String::new(),
            preview_busy: false,
            browse: BrowseState::empty(start_dir.clone()),
            video_container: "mp4".to_string(),
            video_codec: "libx264".to_string(),
            video_crf: "18".to_string(),
            video_preset: "medium".to_string(),
            audio_volume: "1.0".to_string(),
            audio_extra: String::new(),
            audio_normalize: false,
            audio_shortest: true,
            cut_start: "00:00:00".to_string(),
            cut_end: "00:00:10".to_string(),
            cut_copy: false,
            aspect_ratio: "16:9".to_string(),
            aspect_mode: "pad".to_string(),
            aspect_resolution: "1080p".to_string(),
            filter_vf: String::new(),
            filter_af: String::new(),
            subs_mode: "burn".to_string(),
            subs_file: String::new(),
            meta_title: String::new(),
            meta_artist: String::new(),
            json_dialog_open: false,
            json_dialog_text: String::new(),
            json_dialog_error: String::new(),
            action_presets_open: false,
            action_presets: Vec::new(),
            action_preset_selected: 0,
            action_preset_name: String::new(),
            batch_open: false,
            batch_files: String::new(),
            batch_dir: media::text_path(&start_dir),
            batch_template: "%(basename)s_converted.%(ext)s".to_string(),
            batch_skip_invalid: false,
            batch_report: String::new(),
        }
    }

    pub fn build_pipeline(&self) -> Pipeline {
        let mut inputs = Vec::new();
        if !self.input_path.trim().is_empty() {
            inputs.push(self.input_path.trim().to_string());
        }
        let target_mb = self.target_megabytes.trim().parse::<f64>().unwrap_or(0.0);
        Pipeline {
            id: String::new(),
            name: "MediaGUI Pipeline".to_string(),
            inputs,
            operations: self.operations.clone(),
            output: media::Output {
                path: self.output_path.trim().to_string(),
                overwrite: self.overwrite,
                target_megabytes: if target_mb.is_finite() && target_mb > 0.0 {
                    target_mb
                } else {
                    0.0
                },
                two_pass: self.two_pass,
                ..Default::default()
            },
        }
    }
}

pub struct ConvertState {
    pub browse: BrowseState,
    pub input_path: String,
    pub output_path: String,
    pub preset_index: usize,
}

pub struct PresetEditorState {
    pub open: bool,
    pub tab: PresetTab,
    pub editing_id: Option<String>,
    pub name: String,
    pub fields: Value,
}

impl PresetEditorState {
    pub fn closed() -> Self {
        Self {
            open: false,
            tab: PresetTab::General,
            editing_id: None,
            name: String::new(),
            fields: config::download_fields(),
        }
    }
}

pub struct MediaGuiApp {
    pub runtime: tokio::runtime::Runtime,
    pub queue: Queue,
    pub config: Value,
    pub settings_draft: Value,
    pub metadata: Value,
    pub video_presets: Vec<Value>,
    pub convert_presets: Vec<Value>,
    pub palette: Palette,
    pub i18n: I18n,
    pub view: View,
    pub prev_view: View,
    pub sidebar_collapsed: bool,
    pub view_anim_start: Instant,
    pub main_indicator: SlidingIndicator<View>,
    pub settings_indicator: SlidingIndicator<SettingsTab>,
    pub settings_tab: SettingsTab,
    pub queue_filter: TaskFilter,

    pub download: DownloadForm,
    pub library_folder: String,
    pub library_search: String,
    pub library_browse: BrowseState,
    pub thumbs: HashMap<String, TextureHandle>,
    pub thumbs_in_flight: HashSet<String>,

    pub editor: EditorState,
    pub convert: ConvertState,
    pub preset_editor: PresetEditorState,

    pub history_entries: Vec<Value>,

    pub palette_open: bool,
    pub palette_query: String,

    pub log_dialog_task_id: Option<u64>,

    pub dependencies: Option<Value>,
    pub ytdlp_updating: bool,
    pub ffmpeg_status: String,
    pub ffmpeg_ok: bool,
    pub ffprobe_status: String,
    pub ffprobe_ok: bool,

    pub logo_texture: Option<TextureHandle>,
    pub toasts: Vec<Toast>,
    pub bg_tx: Sender<BgMessage>,
    pub bg_rx: Receiver<BgMessage>,
}

impl MediaGuiApp {
    pub fn new(
        runtime: tokio::runtime::Runtime,
        queue: Queue,
        cfg: Value,
        cc: &eframe::CreationContext<'_>,
    ) -> Self {
        let (bg_tx, bg_rx) = std::sync::mpsc::channel();
        let accent = config::string(&cfg, "accent_color");
        let square = config::boolean(&cfg, "square_corners");
        let palette = Palette::from_config(&accent, square);
        crate::gui::theme::apply_visuals(&cc.egui_ctx, &palette);

        let language = config::string(&cfg, "language");
        let i18n = I18n::new(&language);
        let download_dir = config::user_path(&config::string(&cfg, "download_dir"));

        let video_presets = config::video_presets()
            .as_array()
            .cloned()
            .unwrap_or_default();
        let convert_presets = config::convert_presets()
            .as_array()
            .cloned()
            .unwrap_or_default();

        let logo_texture = load_logo_texture(&cc.egui_ctx);

        let mut download = DownloadForm::default();
        let default_vp = config::string(&cfg, "video_preset");
        if !default_vp.is_empty() {
            download.video_preset = default_vp;
        }
        let default_af = config::string(&cfg, "audio_format");
        if !default_af.is_empty() {
            download.audio_format = default_af;
        }

        let mut app = Self {
            runtime,
            queue,
            settings_draft: cfg.clone(),
            config: cfg,
            metadata: config::metadata(),
            video_presets,
            convert_presets,
            palette,
            i18n,
            view: View::Home,
            prev_view: View::Home,
            sidebar_collapsed: false,
            view_anim_start: Instant::now(),
            main_indicator: SlidingIndicator::new(View::Home),
            settings_indicator: SlidingIndicator::new(SettingsTab::General),
            settings_tab: SettingsTab::General,
            queue_filter: TaskFilter::All,
            download,
            library_folder: String::new(),
            library_search: String::new(),
            library_browse: BrowseState::empty(download_dir.clone()),
            thumbs: HashMap::new(),
            thumbs_in_flight: HashSet::new(),
            editor: EditorState::new(download_dir.clone()),
            convert: ConvertState {
                browse: BrowseState::empty(download_dir),
                input_path: String::new(),
                output_path: String::new(),
                preset_index: 0,
            },
            preset_editor: PresetEditorState::closed(),
            history_entries: Vec::new(),
            palette_open: false,
            palette_query: String::new(),
            log_dialog_task_id: None,
            dependencies: None,
            ytdlp_updating: false,
            ffmpeg_status: String::new(),
            ffmpeg_ok: true,
            ffprobe_status: String::new(),
            ffprobe_ok: true,
            logo_texture,
            toasts: Vec::new(),
            bg_tx,
            bg_rx,
        };

        app.refresh_library();
        app.refresh_convert_browse();
        app.refresh_editor_browse();
        app.refresh_history();
        app.refresh_action_presets();
        app.check_dependencies();
        app
    }

    pub fn switch_view(&mut self, target: View) {
        if self.view != target {
            if target == View::Settings && self.view != View::Settings {
                self.prev_view = self.view;
            }
            self.view = target;
            self.view_anim_start = Instant::now();
        }
        match target {
            View::Library => self.refresh_library(),
            View::Convert => self.refresh_convert_browse(),
            View::Workspace => self.refresh_editor_browse(),
            View::History => self.refresh_history(),
            View::Doctor => self.check_dependencies(),
            View::Settings => self.settings_draft = self.config.clone(),
            _ => {}
        }
    }

    pub fn switch_settings_tab(&mut self, tab: SettingsTab) {
        if self.settings_tab != tab {
            self.settings_tab = tab;
            self.view_anim_start = Instant::now();
        }
    }

    pub fn has_open_modal(&self) -> bool {
        self.palette_open
            || self.log_dialog_task_id.is_some()
            || self.preset_editor.open
            || self.editor.json_dialog_open
            || self.editor.action_presets_open
            || self.editor.batch_open
    }

    pub fn step_tab(&mut self, forward: bool) {
        if self.view == View::Settings {
            self.switch_settings_tab(self.settings_tab.step(forward));
        } else {
            self.switch_view(self.view.step_main(forward));
        }
    }

    pub fn toggle_settings(&mut self) {
        if self.view == View::Settings {
            self.switch_view(self.prev_view);
        } else {
            self.switch_view(View::Settings);
        }
    }

    pub fn refresh_current_view(&mut self) {
        match self.view {
            View::Library => self.refresh_library(),
            View::Convert => self.refresh_convert_browse(),
            View::Workspace => self.refresh_editor_browse(),
            View::History => self.refresh_history(),
            View::Doctor => self.check_dependencies(),
            _ => {
                self.refresh_library();
                self.refresh_history();
            }
        }
    }

    pub fn toast(&mut self, message: impl Into<String>, is_error: bool) {
        let now = Instant::now();
        self.toasts.retain(|toast| toast.expires_at > now);
        if self.toasts.len() >= 4 {
            self.toasts.remove(0);
        }
        self.toasts.push(Toast {
            message: message.into(),
            is_error,
            expires_at: now + std::time::Duration::from_secs(if is_error { 6 } else { 3 }),
        });
    }

    pub fn reload_theme(&mut self, context: &eframe::egui::Context) {
        let accent = config::string(&self.config, "accent_color");
        let square = config::boolean(&self.config, "square_corners");
        self.palette = Palette::from_config(&accent, square);
        crate::gui::theme::apply_visuals(context, &self.palette);
        self.i18n
            .set_language(&config::string(&self.config, "language"));
    }

    pub fn refresh_library(&mut self) {
        let root = config::user_path(&config::string(&self.config, "download_dir"));
        let target = if self.library_folder.is_empty() {
            root.clone()
        } else {
            root.join(&self.library_folder)
        };
        if !target.exists() {
            self.library_browse = BrowseState::empty(target);
            return;
        }
        if let Ok(listing) = crate::daemon::browse(target.clone()) {
            self.library_browse = browse_from_json(target, listing);
        }
    }

    pub fn refresh_convert_browse(&mut self) {
        let target = self.convert.browse.current_dir.clone();
        if let Ok(listing) = crate::daemon::browse(target.clone()) {
            self.convert.browse = browse_from_json(target, listing);
        }
    }

    pub fn refresh_editor_browse(&mut self) {
        let target = self.editor.browse.current_dir.clone();
        if let Ok(listing) = crate::daemon::browse(target.clone()) {
            self.editor.browse = browse_from_json(target, listing);
        }
    }

    pub fn refresh_history(&mut self) {
        self.history_entries = config::history()
            .ok()
            .and_then(|value| value.as_array().cloned())
            .unwrap_or_default();
    }

    pub fn refresh_action_presets(&mut self) {
        self.editor.action_presets = config::media_presets()
            .ok()
            .and_then(|value| value.as_array().cloned())
            .unwrap_or_default();
    }

    pub fn check_dependencies(&self) {
        let tx = self.bg_tx.clone();
        let cfg = self.config.clone();
        self.runtime.spawn_blocking(move || {
            let deps = crate::cli::dependencies(&cfg);
            let _ = tx.send(BgMessage::Dependencies(deps));
        });
    }

    pub fn check_tool(&self, tool_name: &str, candidate: String) {
        let tx = self.bg_tx.clone();
        let name = tool_name.to_string();
        let mut cfg = self.config.clone();
        if !candidate.trim().is_empty() {
            cfg[format!("{name}_path")] = json!(candidate.trim());
        }
        self.runtime.spawn_blocking(move || {
            let binary = config::tool(&cfg, &name);
            let output = media::capture(
                &[binary.clone(), "-version".to_string()],
                std::time::Duration::from_secs(5),
            );
            let (result, ok) = match output {
                Ok(bytes) => {
                    let first_line = String::from_utf8_lossy(&bytes)
                        .lines()
                        .next()
                        .unwrap_or("")
                        .to_string();
                    (format!("OK: {first_line}"), true)
                }
                Err(error) => (format!("Error: {error}"), false),
            };
            let _ = tx.send(BgMessage::ToolChecked { name, result, ok });
        });
    }

    pub fn trigger_probe(&mut self, path: String) {
        let trimmed = path.trim().to_string();
        if trimmed.is_empty() {
            return;
        }
        self.editor.probe_error.clear();
        let tx = self.bg_tx.clone();
        let cfg = self.config.clone();
        self.runtime.spawn_blocking(move || {
            let result = media::probe(&trimmed, &cfg).map_err(|error| format!("{error:#}"));
            let _ = tx.send(BgMessage::ProbeResult {
                path: trimmed,
                result,
            });
        });
    }

    pub fn request_thumbnail(&mut self, full_path: String) {
        if self.thumbs.contains_key(&full_path) || self.thumbs_in_flight.contains(&full_path) {
            return;
        }
        self.thumbs_in_flight.insert(full_path.clone());
        let tx = self.bg_tx.clone();
        let cfg = self.config.clone();
        self.runtime.spawn_blocking(move || {
            let source = PathBuf::from(&full_path);
            let Ok(metadata) = std::fs::metadata(&source) else {
                return;
            };
            let directory = config::directory().join("thumbs");
            if std::fs::create_dir_all(&directory).is_err() {
                return;
            }
            use std::hash::{Hash, Hasher};
            let mut hasher = std::collections::hash_map::DefaultHasher::new();
            full_path.hash(&mut hasher);
            metadata.len().hash(&mut hasher);
            if let Ok(modified) = metadata.modified() {
                modified.hash(&mut hasher);
            }
            let target = directory.join(format!("{:x}.jpg", hasher.finish()));
            if !target.is_file() {
                let captured = media::capture(
                    &[
                        config::tool(&cfg, "ffmpeg"),
                        "-nostdin".into(),
                        "-v".into(),
                        "error".into(),
                        "-y".into(),
                        "-i".into(),
                        full_path.clone(),
                        "-frames:v".into(),
                        "1".into(),
                        "-vf".into(),
                        "scale=320:-2".into(),
                        media::text_path(&target),
                    ],
                    std::time::Duration::from_secs(12),
                );
                if captured.is_err() {
                    return;
                }
            }
            if let Ok(img) = image::open(&target) {
                let rgba_image = img.to_rgba8();
                let width = rgba_image.width() as usize;
                let height = rgba_image.height() as usize;
                let rgba = rgba_image.into_raw();
                let _ = tx.send(BgMessage::ThumbnailReady {
                    path: full_path,
                    width,
                    height,
                    rgba,
                });
            }
        });
    }

    pub fn poll_background(&mut self, context: &eframe::egui::Context) {
        while let Ok(message) = self.bg_rx.try_recv() {
            match message {
                BgMessage::Dependencies(deps) => {
                    self.dependencies = Some(deps);
                }
                BgMessage::YtDlpUpdated(result) => {
                    self.ytdlp_updating = false;
                    match result {
                        Ok(path) => {
                            self.toast(format!("yt-dlp: {path}"), false);
                            self.check_dependencies();
                        }
                        Err(error) => self.toast(error, true),
                    }
                }
                BgMessage::ToolChecked { name, result, ok } => {
                    if name == "ffmpeg" {
                        self.ffmpeg_status = result;
                        self.ffmpeg_ok = ok;
                    } else {
                        self.ffprobe_status = result;
                        self.ffprobe_ok = ok;
                    }
                }
                BgMessage::ProbeResult { path, result } => {
                    if self.editor.input_path == path {
                        match result {
                            Ok(data) => {
                                self.editor.probe_data = Some(data);
                                self.editor.probe_error.clear();
                            }
                            Err(error) => {
                                self.editor.probe_data = None;
                                self.editor.probe_error = error;
                            }
                        }
                    }
                }
                BgMessage::WaveformResult(result) => match result {
                    Ok(value) => {
                        let peaks = value["peaks"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .filter_map(|item| item.as_f64().map(|v| v as f32))
                            .collect();
                        self.editor.waveform_peaks = peaks;
                    }
                    Err(error) => self.toast(error, true),
                },
                BgMessage::ThumbnailReady {
                    path,
                    width,
                    height,
                    rgba,
                } => {
                    self.thumbs_in_flight.remove(&path);
                    let color_image =
                        eframe::egui::ColorImage::from_rgba_unmultiplied([width, height], &rgba);
                    let handle = context.load_texture(
                        format!("thumb:{path}"),
                        color_image,
                        eframe::egui::TextureOptions::LINEAR,
                    );
                    self.thumbs.insert(path, handle);
                }
                BgMessage::PreviewReady(result) => {
                    self.editor.preview_busy = false;
                    match result {
                        Ok(path) => {
                            self.editor.preview_path = path.clone();
                            open_with_system(&path);
                            self.toast(format!("Preview: {path}"), false);
                        }
                        Err(error) => self.toast(error, true),
                    }
                }
            }
        }
    }
}

fn browse_from_json(current: PathBuf, listing: Value) -> BrowseState {
    let path = listing["path"]
        .as_str()
        .map(PathBuf::from)
        .unwrap_or(current);
    let parent_dir = config::string(&listing, "parent");
    let dirs = listing["dirs"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| item.as_str().map(str::to_string))
        .collect();
    let files = listing["files"].as_array().cloned().unwrap_or_default();
    BrowseState {
        current_dir: path,
        parent_dir,
        dirs,
        files,
    }
}

fn load_logo_texture(context: &eframe::egui::Context) -> Option<TextureHandle> {
    let bytes = include_bytes!("../../resources/gui_logo.png");
    let decoded = image::load_from_memory(bytes).ok()?;
    let rgba_image = decoded.to_rgba8();
    let size = [rgba_image.width() as usize, rgba_image.height() as usize];
    let color_image = eframe::egui::ColorImage::from_rgba_unmultiplied(size, rgba_image.as_raw());
    Some(context.load_texture(
        "mediacli_logo",
        color_image,
        eframe::egui::TextureOptions::NEAREST,
    ))
}

pub fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    let value = bytes as f64;
    if value >= GB {
        format!("{:.2} GB", value / GB)
    } else if value >= MB {
        format!("{:.1} MB", value / MB)
    } else if value >= KB {
        format!("{:.0} KB", value / KB)
    } else {
        format!("{bytes} B")
    }
}

pub fn open_with_system(path: &str) {
    #[cfg(target_os = "linux")]
    let command = ("xdg-open", vec![path]);
    #[cfg(target_os = "macos")]
    let command = ("open", vec![path]);
    #[cfg(target_os = "windows")]
    let command = ("cmd", vec!["/C", "start", "", path]);
    let _ = std::process::Command::new(command.0)
        .args(command.1)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn();
}

pub fn localized_field(item: &Value, base: &str, is_russian: bool) -> String {
    let preferred = if is_russian {
        format!("{base}_ru")
    } else {
        format!("{base}_en")
    };
    let text = config::string(item, &preferred);
    if !text.is_empty() {
        return text;
    }
    let fallback = config::string(item, &format!("{base}_en"));
    if !fallback.is_empty() {
        return fallback;
    }
    config::string(item, "id")
}

#[cfg(test)]
mod tests {
    use super::{SettingsTab, View};

    #[test]
    fn view_tab_stepping_cycles_in_sidebar_order() {
        assert_eq!(View::Home.step_main(true), View::Queue);
        assert_eq!(View::Doctor.step_main(true), View::Home);
        assert_eq!(View::Home.step_main(false), View::Doctor);
        assert_eq!(View::Queue.step_main(false), View::Home);
        // Settings is outside MAIN_NAV, stepping starts from index 0 (Home).
        assert_eq!(View::Settings.step_main(true), View::Queue);
    }

    #[test]
    fn settings_tab_stepping_cycles_and_wraps() {
        assert_eq!(SettingsTab::General.step(true), SettingsTab::Codecs);
        assert_eq!(SettingsTab::Interface.step(true), SettingsTab::General);
        assert_eq!(SettingsTab::General.step(false), SettingsTab::Interface);
        assert_eq!(SettingsTab::Codecs.step(false), SettingsTab::General);
    }
}
