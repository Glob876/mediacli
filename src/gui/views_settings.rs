use crate::{
    config,
    gui::{
        icons::{self, Icon},
        state::{MediaGuiApp, PresetTab, SettingsTab, View},
        theme,
    },
    media, storage,
};
use eframe::egui::{self, Color32, RichText, Stroke, Vec2};
use serde_json::json;

pub fn draw_settings(app: &mut MediaGuiApp, ui: &mut egui::Ui, context: &egui::Context) {
    let palette = app.palette;

    ui.horizontal_top(|ui| {
        // Left tabs with Lucide icons
        ui.vertical(|ui| {
            ui.set_width(186.0);
            let tabs = [
                (
                    SettingsTab::General,
                    Icon::Settings,
                    app.i18n.tr("setTabGen"),
                ),
                (SettingsTab::Codecs, Icon::Film, app.i18n.tr("setTabCodecs")),
                (
                    SettingsTab::Network,
                    Icon::Activity,
                    app.i18n.tr("setTabNet"),
                ),
                (
                    SettingsTab::Tools,
                    Icon::Terminal,
                    app.i18n.tr("setTabTools"),
                ),
                (
                    SettingsTab::Interface,
                    Icon::Sparkles,
                    app.i18n.tr("setTabIface"),
                ),
            ];
            for (tab, icon, label) in tabs {
                let active = app.settings_tab == tab;
                let fill = if active {
                    palette.accent
                } else {
                    palette.panel
                };
                let hover_fill = if active {
                    palette.accent
                } else {
                    palette.panel_elevated
                };
                let stroke = if active {
                    Stroke::new(1.0_f32, palette.accent)
                } else {
                    Stroke::new(1.0_f32, palette.border)
                };
                let text_color = if active {
                    palette.accent_contrast_text()
                } else {
                    palette.foreground
                };
                let icon_color = if active {
                    palette.accent_contrast_text()
                } else {
                    palette.muted
                };
                if icons::icon_label_button(
                    ui,
                    icon,
                    label,
                    34.0,
                    182.0,
                    fill,
                    hover_fill,
                    stroke,
                    icon_color,
                    text_color,
                    palette.control_radius(),
                    false,
                )
                .clicked()
                {
                    app.settings_tab = tab;
                }
                ui.add_space(2.0);
            }
        });

        ui.add_space(12.0);

        // Right pane
        ui.vertical(|ui| {
            palette.card_frame().show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                match app.settings_tab {
                    SettingsTab::General => draw_settings_general(app, ui),
                    SettingsTab::Codecs => draw_settings_codecs(app, ui),
                    SettingsTab::Network => draw_settings_network(app, ui),
                    SettingsTab::Tools => draw_settings_tools(app, ui),
                    SettingsTab::Interface => draw_settings_interface(app, ui),
                }
            });

            ui.add_space(10.0);
            let hover_fill = Color32::from_rgb(
                palette.accent.r().saturating_sub(14),
                palette.accent.g().saturating_sub(14),
                palette.accent.b(),
            );
            if icons::action_button(
                ui,
                Icon::Save,
                app.i18n.tr("save"),
                32.0,
                palette.accent,
                hover_fill,
                Stroke::new(1.0_f32, palette.accent),
                palette.accent_contrast_text(),
                palette.accent_contrast_text(),
                palette.control_radius(),
                true,
            )
            .clicked()
            {
                if let Err(error) = config::validate(&app.settings_draft) {
                    app.toast(format!("{error:#}"), true);
                } else if let Err(error) = config::save(&app.settings_draft) {
                    app.toast(format!("{error:#}"), true);
                } else {
                    app.config = app.settings_draft.clone();
                    let max_jobs = config::number(&app.config, "bg_queue_max", 3.0) as usize;
                    app.queue.set_maximum(max_jobs);
                    app.reload_theme(context);
                    app.refresh_library();
                    let saved_message = app.i18n.tr("save").to_string();
                    app.toast(saved_message, false);
                }
            }
        });
    });
}

fn draw_settings_general(app: &mut MediaGuiApp, ui: &mut egui::Ui) {
    let palette = app.palette;
    let label_width = 210.0;
    let field_width = (ui.available_width() - label_width - 20.0).max(240.0);

    egui::Grid::new("settings_general_grid")
        .num_columns(2)
        .spacing(Vec2::new(14.0, 10.0))
        .min_col_width(label_width)
        .show(ui, |ui| {
            // Download folder
            ui.label(app.i18n.tr("dlDir"));
            let mut dl_dir = config::string(&app.settings_draft, "download_dir");
            let btn_width = 36.0;
            let gap = 6.0;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                ui.add(
                    egui::TextEdit::singleline(&mut dl_dir)
                        .desired_width((field_width - btn_width - gap).max(160.0))
                        .margin(egui::Margin::symmetric(8, 6)),
                );
                if icons::button(
                    ui,
                    Icon::FolderOpen,
                    Vec2::new(btn_width, 28.0),
                    palette.panel_elevated,
                    Stroke::new(1.0_f32, palette.border),
                    palette.foreground,
                    palette.control_radius(),
                )
                .on_hover_text(app.i18n.tr("chooseFolder"))
                .clicked()
                    && let Some(folder) = rfd::FileDialog::new().pick_folder()
                {
                    dl_dir = media::text_path(&folder);
                }
            });
            app.settings_draft["download_dir"] = json!(dl_dir);
            ui.end_row();

            // Language
            ui.label(app.i18n.tr("language"));
            let mut lang = config::string(&app.settings_draft, "language");
            egui::ComboBox::from_id_salt("set_lang_combo")
                .selected_text(&lang)
                .width(field_width)
                .show_ui(ui, |ui| {
                    for option in ["ru", "en", "en-US", "en-GB"] {
                        ui.selectable_value(&mut lang, option.to_string(), option);
                    }
                });
            app.settings_draft["language"] = json!(lang);
            ui.end_row();

            // User goal
            ui.label(app.i18n.tr("userGoal"));
            let mut goal = config::string(&app.settings_draft, "user_goal");
            egui::ComboBox::from_id_salt("set_goal_combo")
                .selected_text(&goal)
                .width(field_width)
                .show_ui(ui, |ui| {
                    for option in ["editing", "downloading", "audio", "transcoding"] {
                        ui.selectable_value(&mut goal, option.to_string(), option);
                    }
                });
            app.settings_draft["user_goal"] = json!(goal);
            ui.end_row();

            // Cookies mode
            ui.label(app.i18n.tr("cookiesMode"));
            let mut mode = config::string(&app.settings_draft, "cookies_mode");
            egui::ComboBox::from_id_salt("set_cookies_mode_combo")
                .selected_text(&mode)
                .width(field_width)
                .show_ui(ui, |ui| {
                    for option in ["none", "browser", "file"] {
                        ui.selectable_value(&mut mode, option.to_string(), option);
                    }
                });
            app.settings_draft["cookies_mode"] = json!(mode);
            ui.end_row();

            // Cookies file
            ui.label(app.i18n.tr("cookiesFile"));
            let mut cookies_file = config::string(&app.settings_draft, "cookies_file");
            ui.add(
                egui::TextEdit::singleline(&mut cookies_file)
                    .desired_width(field_width)
                    .margin(egui::Margin::symmetric(8, 6)),
            );
            app.settings_draft["cookies_file"] = json!(cookies_file);
            ui.end_row();

            // Cookies browser
            ui.label(app.i18n.tr("cookiesBrowser"));
            let mut browser = config::string(&app.settings_draft, "cookies_browser");
            egui::ComboBox::from_id_salt("set_browser_combo")
                .selected_text(&browser)
                .width(field_width)
                .show_ui(ui, |ui| {
                    for option in [
                        "chrome", "firefox", "brave", "edge", "opera", "vivaldi", "chromium",
                        "safari",
                    ] {
                        ui.selectable_value(&mut browser, option.to_string(), option);
                    }
                });
            app.settings_draft["cookies_browser"] = json!(browser);
            ui.end_row();

            // Proxy mode
            ui.label(app.i18n.tr("proxy"));
            let mut proxy_mode = config::string(&app.settings_draft, "proxy_mode");
            egui::ComboBox::from_id_salt("set_proxy_combo")
                .selected_text(&proxy_mode)
                .width(field_width)
                .show_ui(ui, |ui| {
                    for option in ["system", "none", "custom"] {
                        ui.selectable_value(&mut proxy_mode, option.to_string(), option);
                    }
                });
            app.settings_draft["proxy_mode"] = json!(proxy_mode);
            ui.end_row();

            // Proxy URL
            ui.label(app.i18n.tr("proxyUrl"));
            let mut proxy_url = config::string(&app.settings_draft, "proxy_url");
            ui.add(
                egui::TextEdit::singleline(&mut proxy_url)
                    .desired_width(field_width)
                    .margin(egui::Margin::symmetric(8, 6)),
            );
            app.settings_draft["proxy_url"] = json!(proxy_url);
            ui.end_row();

            // Archive toggle
            ui.label(app.i18n.tr("archive"));
            let mut use_archive = config::boolean(&app.settings_draft, "use_archive");
            ui.checkbox(&mut use_archive, "");
            app.settings_draft["use_archive"] = json!(use_archive);
            ui.end_row();

            // Archive file
            ui.label(app.i18n.tr("archiveFile"));
            let mut archive_file = config::string(&app.settings_draft, "archive_file");
            ui.add(
                egui::TextEdit::singleline(&mut archive_file)
                    .desired_width(field_width)
                    .margin(egui::Margin::symmetric(8, 6)),
            );
            app.settings_draft["archive_file"] = json!(archive_file);
            ui.end_row();
        });
}

fn draw_settings_codecs(app: &mut MediaGuiApp, ui: &mut egui::Ui) {
    let label_width = 210.0;
    let field_width = (ui.available_width() - label_width - 20.0).max(240.0);

    egui::Grid::new("settings_codecs_grid")
        .num_columns(2)
        .spacing(Vec2::new(14.0, 10.0))
        .min_col_width(label_width)
        .show(ui, |ui| {
            ui.label(app.i18n.tr("videoPreset"));
            let mut video_preset = config::string(&app.settings_draft, "video_preset");
            egui::ComboBox::from_id_salt("set_vp_combo")
                .selected_text(&video_preset)
                .width(field_width)
                .show_ui(ui, |ui| {
                    for preset in &app.video_presets {
                        let id = config::string(preset, "id");
                        ui.selectable_value(&mut video_preset, id.clone(), id);
                    }
                });
            app.settings_draft["video_preset"] = json!(video_preset);
            ui.end_row();

            ui.label(app.i18n.tr("transcodeMode"));
            let mut transcode_mode = config::string(&app.settings_draft, "transcode_mode");
            egui::ComboBox::from_id_salt("set_tc_combo")
                .selected_text(&transcode_mode)
                .width(field_width)
                .show_ui(ui, |ui| {
                    for option in ["embedded", "external"] {
                        ui.selectable_value(&mut transcode_mode, option.to_string(), option);
                    }
                });
            app.settings_draft["transcode_mode"] = json!(transcode_mode);
            ui.end_row();

            ui.label(app.i18n.tr("audioFmt"));
            let mut af = config::string(&app.settings_draft, "audio_format");
            egui::ComboBox::from_id_salt("set_af_combo")
                .selected_text(&af)
                .width(field_width)
                .show_ui(ui, |ui| {
                    for option in ["mp3", "flac", "wav", "m4a", "opus", "ogg"] {
                        ui.selectable_value(&mut af, option.to_string(), option);
                    }
                });
            app.settings_draft["audio_format"] = json!(af);
            ui.end_row();

            ui.label(app.i18n.tr("subLangs"));
            let mut sub_langs = config::string(&app.settings_draft, "sub_langs");
            ui.add(
                egui::TextEdit::singleline(&mut sub_langs)
                    .desired_width(field_width)
                    .margin(egui::Margin::symmetric(8, 6)),
            );
            app.settings_draft["sub_langs"] = json!(sub_langs);
            ui.end_row();

            ui.label(app.i18n.tr("thumbFormat"));
            let mut thumb_fmt = config::string(&app.settings_draft, "thumbnail_format");
            egui::ComboBox::from_id_salt("set_thumb_combo")
                .selected_text(&thumb_fmt)
                .width(field_width)
                .show_ui(ui, |ui| {
                    for option in ["png", "jpg", "webp"] {
                        ui.selectable_value(&mut thumb_fmt, option.to_string(), option);
                    }
                });
            app.settings_draft["thumbnail_format"] = json!(thumb_fmt);
            ui.end_row();

            ui.label(app.i18n.tr("ffmpegSuffix"));
            let mut suffix = config::boolean(&app.settings_draft, "use_ffmpeg_suffix");
            ui.checkbox(&mut suffix, "");
            app.settings_draft["use_ffmpeg_suffix"] = json!(suffix);
            ui.end_row();

            ui.label(app.i18n.tr("overwriteOrig"));
            let mut overwrite = config::boolean(&app.settings_draft, "overwrite_original");
            ui.checkbox(&mut overwrite, "");
            app.settings_draft["overwrite_original"] = json!(overwrite);
            ui.end_row();
        });
}

fn draw_settings_network(app: &mut MediaGuiApp, ui: &mut egui::Ui) {
    let label_width = 210.0;

    egui::Grid::new("settings_network_grid")
        .num_columns(2)
        .spacing(Vec2::new(14.0, 10.0))
        .min_col_width(label_width)
        .show(ui, |ui| {
            ui.label(app.i18n.tr("frags"));
            let mut fragments =
                config::number(&app.settings_draft, "concurrent_fragments", 4.0) as i64;
            ui.add(egui::DragValue::new(&mut fragments).range(1..=64));
            app.settings_draft["concurrent_fragments"] = json!(fragments);
            ui.end_row();

            ui.label(app.i18n.tr("queueMax"));
            let mut queue_max = config::number(&app.settings_draft, "bg_queue_max", 3.0) as i64;
            ui.add(egui::DragValue::new(&mut queue_max).range(1..=32));
            app.settings_draft["bg_queue_max"] = json!(queue_max);
            ui.end_row();

            ui.label(app.i18n.tr("noMtime"));
            let mut no_mtime = config::boolean(&app.settings_draft, "no_mtime");
            ui.checkbox(&mut no_mtime, "");
            app.settings_draft["no_mtime"] = json!(no_mtime);
            ui.end_row();

            ui.label(app.i18n.tr("winNames"));
            let mut win_names = config::boolean(&app.settings_draft, "windows_filenames");
            ui.checkbox(&mut win_names, "");
            app.settings_draft["windows_filenames"] = json!(win_names);
            ui.end_row();
        });
}

fn draw_settings_tools(app: &mut MediaGuiApp, ui: &mut egui::Ui) {
    let palette = app.palette;
    let label_width = 210.0;
    let field_width = (ui.available_width() - label_width - 20.0).max(240.0);
    let mut ffmpeg_path = config::string(&app.settings_draft, "ffmpeg_path");
    let mut ffprobe_path = config::string(&app.settings_draft, "ffprobe_path");

    egui::Grid::new("settings_tools_grid")
        .num_columns(2)
        .spacing(Vec2::new(14.0, 10.0))
        .min_col_width(label_width)
        .show(ui, |ui| {
            ui.label(app.i18n.tr("ffmpegPath"));
            ui.add(
                egui::TextEdit::singleline(&mut ffmpeg_path)
                    .desired_width(field_width)
                    .margin(egui::Margin::symmetric(8, 6))
                    .hint_text(app.i18n.tr("ffmpegPathPh")),
            );
            ui.end_row();

            ui.label(app.i18n.tr("ffprobePath"));
            ui.add(
                egui::TextEdit::singleline(&mut ffprobe_path)
                    .desired_width(field_width)
                    .margin(egui::Margin::symmetric(8, 6))
                    .hint_text(app.i18n.tr("ffmpegPathPh")),
            );
            ui.end_row();
        });

    app.settings_draft["ffmpeg_path"] = json!(ffmpeg_path);
    app.settings_draft["ffprobe_path"] = json!(ffprobe_path);

    ui.add_space(8.0);
    ui.label(
        RichText::new(app.i18n.tr("ffmpegHint"))
            .small()
            .color(palette.muted),
    );
    ui.add_space(6.0);
    if icons::action_button(
        ui,
        Icon::RotateCw,
        app.i18n.tr("ffmpegCheck"),
        30.0,
        palette.panel_elevated,
        Color32::from_rgb(0x2b, 0x32, 0x3a),
        Stroke::new(1.0_f32, palette.border),
        palette.foreground,
        palette.foreground,
        palette.control_radius(),
        false,
    )
    .clicked()
    {
        app.check_tool("ffmpeg", ffmpeg_path);
        app.check_tool("ffprobe", ffprobe_path);
    }
    if !app.ffmpeg_status.is_empty() {
        let color = if app.ffmpeg_ok {
            palette.accent
        } else {
            palette.danger
        };
        ui.label(RichText::new(format!("ffmpeg: {}", app.ffmpeg_status)).color(color));
    }
    if !app.ffprobe_status.is_empty() {
        let color = if app.ffprobe_ok {
            palette.accent
        } else {
            palette.danger
        };
        ui.label(RichText::new(format!("ffprobe: {}", app.ffprobe_status)).color(color));
    }
}

fn draw_settings_interface(app: &mut MediaGuiApp, ui: &mut egui::Ui) {
    let palette = app.palette;
    ui.label(RichText::new(app.i18n.tr("appearance")).strong());

    let mut accent = config::string(&app.settings_draft, "accent_color");
    ui.horizontal_wrapped(|ui| {
        for (hex, label) in theme::ACCENT_SWATCHES {
            if let Some(color) = theme::parse_hex_color(hex) {
                let selected = accent.eq_ignore_ascii_case(hex);
                let stroke = if selected {
                    Stroke::new(2.0_f32, palette.foreground)
                } else {
                    Stroke::new(1.0_f32, palette.border)
                };
                let (rect, response) =
                    ui.allocate_exact_size(Vec2::new(26.0, 26.0), egui::Sense::click());
                ui.painter().rect(
                    rect,
                    palette.control_radius(),
                    color,
                    stroke,
                    egui::StrokeKind::Inside,
                );
                if response.on_hover_text(*label).clicked() {
                    accent = (*hex).to_string();
                }
            }
        }
    });

    ui.horizontal(|ui| {
        ui.label(app.i18n.tr("accentCustom"));
        ui.add(
            egui::TextEdit::singleline(&mut accent)
                .desired_width(120.0)
                .hint_text("#bfff00"),
        );
    });
    app.settings_draft["accent_color"] = json!(accent);

    let mut square = config::boolean(&app.settings_draft, "square_corners");
    ui.checkbox(&mut square, app.i18n.tr("squareCorners"));
    app.settings_draft["square_corners"] = json!(square);

    let mut show_logo = config::boolean(&app.settings_draft, "show_home_logo");
    ui.checkbox(&mut show_logo, app.i18n.tr("showLogo"));
    app.settings_draft["show_home_logo"] = json!(show_logo);

    ui.add_space(6.0);
    if theme::danger_button(ui, &palette, app.i18n.tr("resetBtn")).clicked() {
        app.settings_draft = config::defaults();
        app.toast("Defaults loaded (press Save)", false);
    }
}

pub fn draw_doctor(app: &mut MediaGuiApp, ui: &mut egui::Ui) {
    let palette = app.palette;

    ui.horizontal(|ui| {
        if ui.button(app.i18n.tr("recheck")).clicked() {
            app.check_dependencies();
        }
        let button_label = if app.ytdlp_updating {
            "…"
        } else {
            app.i18n.tr("updateDownloader")
        };
        if ui
            .add_enabled(!app.ytdlp_updating, egui::Button::new(button_label))
            .clicked()
        {
            app.ytdlp_updating = true;
            let tx = app.bg_tx.clone();
            app.runtime.spawn(async move {
                let result = crate::tools::ensure_ytdlp(true)
                    .await
                    .map(|p| p.to_string_lossy().into_owned())
                    .map_err(|error| format!("{error:#}"));
                let _ = tx.send(crate::gui::state::BgMessage::YtDlpUpdated(result));
            });
        }
    });

    ui.add_space(8.0);

    let Some(deps) = app.dependencies.clone() else {
        palette.card_frame().show(ui, |ui| {
            ui.label(RichText::new("…").color(palette.muted));
        });
        return;
    };

    if let Some(object) = deps.as_object() {
        for (tool, info) in object {
            palette.card_frame().show(ui, |ui| {
                ui.horizontal(|ui| {
                    let available = info["available"].as_bool().unwrap_or(false)
                        || info["found"].as_bool().unwrap_or(false)
                        || !config::string(info, "path").is_empty();
                    let color = if available {
                        palette.accent
                    } else {
                        palette.danger
                    };
                    ui.label(RichText::new(tool).strong());
                    ui.label(
                        RichText::new(if available { "OK" } else { "MISSING" })
                            .strong()
                            .color(color),
                    );
                    let path_text = config::string(info, "path");
                    if !path_text.is_empty() {
                        ui.label(RichText::new(path_text).small().color(palette.muted));
                    }
                    let version_text = config::string(info, "version");
                    if !version_text.is_empty() {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(RichText::new(version_text).small().color(palette.muted));
                        });
                    }
                });
            });
            ui.add_space(4.0);
        }
    }
}

pub fn draw_presets(app: &mut MediaGuiApp, ui: &mut egui::Ui) {
    let palette = app.palette;

    ui.horizontal(|ui| {
        ui.label(RichText::new(app.i18n.tr("presetsTitle")).strong());
        ui.label(
            RichText::new(app.i18n.tr("presetsHint"))
                .small()
                .color(palette.muted),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if theme::primary_button(ui, &palette, app.i18n.tr("presetCreate")).clicked() {
                app.preset_editor.open = true;
                app.preset_editor.editing_id = None;
                app.preset_editor.name = String::new();
                app.preset_editor.fields = config::download_fields();
            }
        });
    });

    ui.add_space(6.0);
    let presets = app.config["download_presets"]
        .as_array()
        .cloned()
        .unwrap_or_default();

    if presets.is_empty() {
        palette.card_frame().show(ui, |ui| {
            ui.label(RichText::new(app.i18n.tr("presetHint")).color(palette.muted));
        });
    } else {
        let mut delete_id: Option<String> = None;
        for preset in presets {
            let id = config::string(&preset, "id");
            let name = config::string(&preset, "name");
            let fields = preset["fields"].clone();
            palette.card_frame().show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&name).strong());
                    ui.label(
                        RichText::new(format!(
                            "{} · {}",
                            config::string(&fields, "video_preset"),
                            if config::boolean(&fields, "audio_only") {
                                "audio"
                            } else {
                                "video"
                            }
                        ))
                        .small()
                        .color(palette.muted),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if theme::danger_button(ui, &palette, "×").clicked() {
                            delete_id = Some(id.clone());
                        }
                        if ui.button("Edit").clicked() {
                            app.preset_editor.open = true;
                            app.preset_editor.editing_id = Some(id.clone());
                            app.preset_editor.name = name.clone();
                            app.preset_editor.fields = fields.clone();
                        }
                        if ui.button("Use").clicked() {
                            app.download.saved_preset_id = id.clone();
                            app.download.panel_open = true;
                            app.view = View::Home;
                        }
                    });
                });
            });
            ui.add_space(4.0);
        }
        if let Some(target_id) = delete_id {
            if let Some(list) = app.config["download_presets"].as_array_mut() {
                list.retain(|item| config::string(item, "id") != target_id);
            }
            let _ = config::save(&app.config);
            app.settings_draft = app.config.clone();
        }
    }

    draw_preset_editor_modal(app, ui.ctx());
}

fn draw_preset_editor_modal(app: &mut MediaGuiApp, context: &egui::Context) {
    if !app.preset_editor.open {
        return;
    }
    let palette = app.palette;
    let mut open = app.preset_editor.open;

    egui::Window::new(app.i18n.tr("presetEditorTitle"))
        .open(&mut open)
        .collapsible(false)
        .resizable(true)
        .default_width(680.0)
        .show(context, |ui| {
            ui.horizontal(|ui| {
                ui.label(app.i18n.tr("presetName"));
                ui.add(
                    egui::TextEdit::singleline(&mut app.preset_editor.name).desired_width(300.0),
                );
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                for (tab, label) in [
                    (PresetTab::General, app.i18n.tr("presetTabGen")),
                    (PresetTab::Codecs, app.i18n.tr("presetTabCodecs")),
                    (PresetTab::Subtitles, app.i18n.tr("presetTabSubs")),
                    (PresetTab::Network, app.i18n.tr("presetTabNet")),
                    (PresetTab::Auth, app.i18n.tr("presetTabAuth")),
                ] {
                    ui.selectable_value(&mut app.preset_editor.tab, tab, label);
                }
            });
            ui.separator();

            let f = &mut app.preset_editor.fields;
            match app.preset_editor.tab {
                PresetTab::General => {
                    let mut q = config::string(f, "quality");
                    let mut sec = config::string(f, "download_section");
                    let mut tpl = config::string(f, "output_template");
                    ui.horizontal(|ui| {
                        ui.label(app.i18n.tr("presetQuality"));
                        ui.add(egui::TextEdit::singleline(&mut q).desired_width(100.0));
                    });
                    ui.horizontal(|ui| {
                        ui.label(app.i18n.tr("presetSection"));
                        ui.add(egui::TextEdit::singleline(&mut sec).desired_width(220.0));
                    });
                    ui.horizontal(|ui| {
                        ui.label(app.i18n.tr("presetTemplate"));
                        ui.add(egui::TextEdit::singleline(&mut tpl).desired_width(320.0));
                    });
                    f["quality"] = json!(q);
                    f["download_section"] = json!(sec);
                    f["output_template"] = json!(tpl);
                }
                PresetTab::Codecs => {
                    let mut vp = config::string(f, "video_preset");
                    let mut audio_only = config::boolean(f, "audio_only");
                    let mut af = config::string(f, "audio_format");
                    ui.horizontal(|ui| {
                        ui.label(app.i18n.tr("videoPreset"));
                        ui.add(egui::TextEdit::singleline(&mut vp).desired_width(180.0));
                    });
                    ui.checkbox(&mut audio_only, app.i18n.tr("presetAudioOnly"));
                    ui.horizontal(|ui| {
                        ui.label(app.i18n.tr("audioFmt"));
                        ui.add(egui::TextEdit::singleline(&mut af).desired_width(120.0));
                    });
                    f["video_preset"] = json!(vp);
                    f["audio_only"] = json!(audio_only);
                    f["audio_format"] = json!(af);
                }
                PresetTab::Subtitles => {
                    let mut subs = config::boolean(f, "subs_enabled");
                    let mut auto_subs = config::boolean(f, "auto_subs");
                    let mut meta = config::boolean(f, "embed_metadata");
                    let mut thumb = config::boolean(f, "embed_thumbnail");
                    let mut langs = config::string(f, "sub_langs");
                    ui.checkbox(&mut subs, app.i18n.tr("presetSubsEnabled"));
                    ui.checkbox(&mut auto_subs, app.i18n.tr("presetAutoSubs"));
                    ui.checkbox(&mut meta, app.i18n.tr("presetEmbedMeta"));
                    ui.checkbox(&mut thumb, app.i18n.tr("presetEmbedThumb"));
                    ui.horizontal(|ui| {
                        ui.label(app.i18n.tr("subLangs"));
                        ui.add(egui::TextEdit::singleline(&mut langs).desired_width(140.0));
                    });
                    f["subs_enabled"] = json!(subs);
                    f["auto_subs"] = json!(auto_subs);
                    f["embed_metadata"] = json!(meta);
                    f["embed_thumbnail"] = json!(thumb);
                    f["sub_langs"] = json!(langs);
                }
                PresetTab::Network => {
                    let mut frags = config::string(f, "concurrent_fragments");
                    let mut retries = config::string(f, "retries");
                    let mut limit = config::string(f, "ratelimit");
                    ui.horizontal(|ui| {
                        ui.label(app.i18n.tr("frags"));
                        ui.add(egui::TextEdit::singleline(&mut frags).desired_width(80.0));
                        ui.label(app.i18n.tr("presetRetries"));
                        ui.add(egui::TextEdit::singleline(&mut retries).desired_width(80.0));
                    });
                    ui.horizontal(|ui| {
                        ui.label(app.i18n.tr("presetRatelimit"));
                        ui.add(egui::TextEdit::singleline(&mut limit).desired_width(160.0));
                    });
                    f["concurrent_fragments"] = json!(frags);
                    f["retries"] = json!(retries);
                    f["ratelimit"] = json!(limit);
                }
                PresetTab::Auth => {
                    let mut cm = config::string(f, "cookies_mode");
                    let mut pm = config::string(f, "proxy_mode");
                    let mut pu = config::string(f, "proxy_url");
                    ui.horizontal(|ui| {
                        ui.label(app.i18n.tr("presetCookiesMode"));
                        ui.add(egui::TextEdit::singleline(&mut cm).desired_width(140.0));
                    });
                    ui.horizontal(|ui| {
                        ui.label(app.i18n.tr("presetProxyMode"));
                        ui.add(egui::TextEdit::singleline(&mut pm).desired_width(140.0));
                    });
                    ui.horizontal(|ui| {
                        ui.label(app.i18n.tr("proxyUrl"));
                        ui.add(egui::TextEdit::singleline(&mut pu).desired_width(240.0));
                    });
                    f["cookies_mode"] = json!(cm);
                    f["proxy_mode"] = json!(pm);
                    f["proxy_url"] = json!(pu);
                }
            }

            ui.separator();
            ui.horizontal(|ui| {
                if theme::primary_button(ui, &palette, app.i18n.tr("save")).clicked() {
                    let name = app.preset_editor.name.trim().to_string();
                    if name.is_empty() {
                        app.toast("Preset name required", true);
                    } else {
                        let id = app
                            .preset_editor
                            .editing_id
                            .clone()
                            .unwrap_or_else(|| format!("dp_{}", media::timestamp()));
                        let record = json!({
                            "id": id,
                            "name": name,
                            "fields": app.preset_editor.fields,
                        });
                        if let Some(list) = app.config["download_presets"].as_array_mut() {
                            list.retain(|item| config::string(item, "id") != id);
                            list.push(record);
                        } else {
                            app.config["download_presets"] = json!([record]);
                        }
                        match config::save(&app.config) {
                            Ok(()) => {
                                app.settings_draft = app.config.clone();
                                app.preset_editor.open = false;
                                app.toast("Preset saved", false);
                            }
                            Err(error) => app.toast(format!("{error:#}"), true),
                        }
                    }
                }
                if ui.button(app.i18n.tr("cancel")).clicked() {
                    app.preset_editor.open = false;
                }
            });
        });

    if !open {
        app.preset_editor.open = false;
    }
}

pub fn draw_history_window(app: &mut MediaGuiApp, context: &egui::Context) {
    if !app.history_open {
        return;
    }
    let palette = app.palette;
    let mut open = app.history_open;

    egui::Window::new(app.i18n.tr("history"))
        .open(&mut open)
        .collapsible(false)
        .resizable(true)
        .default_width(560.0)
        .default_height(460.0)
        .show(context, |ui| {
            ui.horizontal(|ui| {
                if ui.button(app.i18n.tr("refresh")).clicked() {
                    app.refresh_history();
                }
                if theme::danger_button(ui, &palette, app.i18n.tr("clear")).clicked() {
                    let _ = storage::update_json(
                        &config::directory().join("history.json"),
                        json!([]),
                        |history| {
                            *history = json!([]);
                            Ok(())
                        },
                    );
                    app.refresh_history();
                }
            });
            ui.separator();

            let entries = app.history_entries.clone();
            if entries.is_empty() {
                ui.label(RichText::new("—").color(palette.muted));
                return;
            }
            egui::ScrollArea::vertical().show(ui, |ui| {
                for entry in entries.iter().rev() {
                    palette.card_frame().show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(config::string(entry, "type")).strong());
                            ui.label(
                                RichText::new(config::string(entry, "time"))
                                    .small()
                                    .color(palette.muted),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if theme::danger_button(ui, &palette, "×").clicked() {
                                        let _ = crate::daemon::delete_history(
                                            entry,
                                            false,
                                            &app.config,
                                        );
                                        app.refresh_history();
                                    }
                                },
                            );
                        });
                        let source = config::string(entry, "source");
                        let target = config::string(entry, "target");
                        if !source.is_empty() {
                            ui.label(RichText::new(source).small().color(palette.muted));
                        }
                        if !target.is_empty() {
                            ui.label(RichText::new(target).small());
                        }
                    });
                    ui.add_space(4.0);
                }
            });
        });

    app.history_open = open;
}

pub fn draw_command_palette(app: &mut MediaGuiApp, context: &egui::Context) {
    if !app.palette_open {
        return;
    }
    let palette = app.palette;
    let mut open = app.palette_open;

    let commands: Vec<(String, ViewAction)> = vec![
        (
            app.i18n.tr("slotsTitle").to_string(),
            ViewAction::Switch(View::Home),
        ),
        (
            app.i18n.tr("taskQueue").to_string(),
            ViewAction::Switch(View::Queue),
        ),
        (
            app.i18n.tr("libraryTitle").to_string(),
            ViewAction::Switch(View::Library),
        ),
        (
            app.i18n.tr("editorTitle").to_string(),
            ViewAction::Switch(View::Workspace),
        ),
        (
            app.i18n.tr("convertTitle").to_string(),
            ViewAction::Switch(View::Convert),
        ),
        (
            app.i18n.tr("presetsTitle").to_string(),
            ViewAction::Switch(View::Presets),
        ),
        (
            app.i18n.tr("systemTitle").to_string(),
            ViewAction::Switch(View::Doctor),
        ),
        (
            app.i18n.tr("settingsTitle").to_string(),
            ViewAction::Switch(View::Settings),
        ),
        (
            app.i18n.tr("historyNav").to_string(),
            ViewAction::OpenHistory,
        ),
        (app.i18n.tr("refresh").to_string(), ViewAction::RefreshAll),
    ];

    egui::Window::new(app.i18n.tr("paletteTitle"))
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_TOP, Vec2::new(0.0, 72.0))
        .default_width(420.0)
        .show(context, |ui| {
            let input = ui.add(
                egui::TextEdit::singleline(&mut app.palette_query)
                    .desired_width(ui.available_width())
                    .hint_text(app.i18n.tr("palettePh")),
            );
            input.request_focus();
            ui.add_space(4.0);

            let needle = app.palette_query.trim().to_lowercase();
            let mut action_to_run: Option<ViewAction> = None;

            for (label, action) in commands {
                if !needle.is_empty() && !label.to_lowercase().contains(&needle) {
                    continue;
                }
                if ui.selectable_label(false, label).clicked() {
                    action_to_run = Some(action);
                }
            }

            if let Some(action) = action_to_run {
                match action {
                    ViewAction::Switch(view) => {
                        app.view = view;
                        if view == View::Library {
                            app.refresh_library();
                        } else if view == View::Doctor {
                            app.check_dependencies();
                        }
                    }
                    ViewAction::OpenHistory => {
                        app.refresh_history();
                        app.history_open = true;
                    }
                    ViewAction::RefreshAll => {
                        app.refresh_library();
                        app.refresh_history();
                        app.refresh_convert_browse();
                        app.refresh_editor_browse();
                        app.check_dependencies();
                    }
                }
                app.palette_open = false;
                app.palette_query.clear();
            }

            ui.add_space(4.0);
            ui.label(
                RichText::new(app.i18n.tr("paletteHint"))
                    .small()
                    .color(palette.muted),
            );
        });

    if !open {
        app.palette_open = false;
    }
}

#[derive(Clone, Copy)]
enum ViewAction {
    Switch(View),
    OpenHistory,
    RefreshAll,
}

pub fn draw_log_dialog(app: &mut MediaGuiApp, context: &egui::Context) {
    let Some(task_id) = app.log_dialog_task_id else {
        return;
    };
    let palette = app.palette;
    let mut open = true;

    egui::Window::new(format!("{} #{task_id}", app.i18n.tr("taskLog")))
        .open(&mut open)
        .collapsible(false)
        .resizable(true)
        .default_width(720.0)
        .default_height(420.0)
        .show(context, |ui| {
            let text = app
                .queue
                .get(task_id)
                .map(|task| task.log_tail.join("\n"))
                .unwrap_or_default();
            egui::ScrollArea::vertical()
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    palette.recessed_frame().show(ui, |ui| {
                        ui.add(
                            egui::Label::new(
                                RichText::new(if text.is_empty() { "…" } else { &text })
                                    .monospace()
                                    .size(11.5)
                                    .color(palette.muted),
                            )
                            .wrap(),
                        );
                    });
                });
        });

    if !open {
        app.log_dialog_task_id = None;
    }
}
