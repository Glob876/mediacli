use crate::{
    config,
    download,
    gui::{
        icons::{self, Icon},
        state::{MediaGuiApp, TaskFilter, View, format_bytes, localized_field, open_with_system},
        theme,
    },
    media,
    queue::Task,
};
use eframe::egui::{self, Color32, RichText, Stroke, Vec2};
use serde_json::{Value, json};

pub fn draw_home(app: &mut MediaGuiApp, ui: &mut egui::Ui) {
    let palette = app.palette;

    // Download composer card
    palette.card_frame().show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal(|ui| {
            icons::inline(ui, Icon::Download, 15.0, palette.accent);
            ui.label(
                RichText::new(app.i18n.tr("downloadLinks"))
                    .strong()
                    .color(palette.foreground),
            );
        });
        ui.add_space(6.0);

        // Input row — every control locked to 34px height for crisp vertical alignment
        let row_height = 34.0;
        let btn_paste_w = 40.0;
        let btn_gear_w = 40.0;
        let btn_dl_w = 116.0;
        let gap = 8.0;
        let text_width =
            (ui.available_width() - btn_paste_w - btn_gear_w - btn_dl_w - gap * 3.0).max(160.0);

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            let input = egui::TextEdit::singleline(&mut app.download.urls)
                .desired_width(text_width)
                .min_size(Vec2::new(text_width, row_height))
                .margin(egui::Margin::symmetric(10, 8))
                .hint_text(app.i18n.tr("downloadLinksHint"));
            let input_resp = ui.add(input);
            if input_resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                start_downloads(app);
            }

            if icons::button(
                ui,
                Icon::ClipboardPaste,
                Vec2::new(btn_paste_w, row_height),
                palette.panel_elevated,
                Stroke::new(1.0_f32, palette.border),
                palette.foreground,
                palette.control_radius(),
            )
            .on_hover_text(app.i18n.tr("pasteLinks"))
            .clicked()
                && let Ok(mut clipboard) = arboard::Clipboard::new()
                && let Ok(text) = clipboard.get_text()
            {
                let trimmed = text.trim();
                if !trimmed.is_empty() {
                    if !app.download.urls.trim().is_empty() {
                        app.download.urls.push(' ');
                    }
                    app.download.urls.push_str(trimmed);
                }
            }

            let gear_fill = if app.download.panel_open {
                palette.accent_dim
            } else {
                palette.panel_elevated
            };
            let gear_stroke = if app.download.panel_open {
                Stroke::new(1.0_f32, palette.accent)
            } else {
                Stroke::new(1.0_f32, palette.border)
            };
            let gear_color = if app.download.panel_open {
                palette.accent
            } else {
                palette.foreground
            };
            if icons::button(
                ui,
                Icon::Sliders,
                Vec2::new(btn_gear_w, row_height),
                gear_fill,
                gear_stroke,
                gear_color,
                palette.control_radius(),
            )
            .on_hover_text(app.i18n.tr("dlSettings"))
            .clicked()
            {
                app.download.panel_open = !app.download.panel_open;
            }

            let download_hover = Color32::from_rgb(
                palette.accent.r().saturating_sub(14),
                palette.accent.g().saturating_sub(14),
                palette.accent.b(),
            );
            let dl_resp = icons::action_button(
                ui,
                Icon::Download,
                app.i18n.tr("download"),
                row_height,
                palette.accent,
                download_hover,
                Stroke::new(1.0_f32, palette.accent),
                palette.accent_contrast_text(),
                palette.accent_contrast_text(),
                palette.control_radius(),
                true,
            );
            if dl_resp.clicked() {
                start_downloads(app);
            }
        });

        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.set_min_height(26.0);
            ui.checkbox(
                &mut app.download.whole_playlist,
                app.i18n.tr("wholePlaylist"),
            );
            ui.separator();
            icons::inline(ui, Icon::Layers, 14.0, palette.muted);
            ui.label(RichText::new(app.i18n.tr("downloadMode")).color(palette.muted));
            let modes = [
                ("media", app.i18n.tr("downloadMedia")),
                ("audio", app.i18n.tr("downloadAudio")),
                ("png", app.i18n.tr("downloadCoverPng")),
                ("jpg", app.i18n.tr("downloadCoverJpg")),
                ("webp", app.i18n.tr("downloadCoverWebp")),
            ];
            let current_label = modes
                .iter()
                .find(|(id, _)| *id == app.download.mode)
                .map(|(_, label)| *label)
                .unwrap_or("Media");
            egui::ComboBox::from_id_salt("dl_mode_combo")
                .selected_text(current_label)
                .show_ui(ui, |ui| {
                    for (id, label) in modes {
                        ui.selectable_value(&mut app.download.mode, id.to_string(), label);
                    }
                });
        });
    });

    // Smoothly collapsible download settings panel
    let panel_anim = ui.ctx().animate_bool_with_time(
        egui::Id::new("dl_options_panel_anim"),
        app.download.panel_open,
        0.18,
    );
    if panel_anim > 0.01 {
        ui.add_space(8.0 * panel_anim);
        ui.scope(|ui| {
            ui.multiply_opacity(panel_anim);
            draw_download_options_panel(app, ui);
        });
    }

    ui.add_space(12.0);

    let all_tasks: Vec<Task> = app
        .queue
        .list()
        .into_iter()
        .filter(|task| task.title == "Download" && !app.download.hidden_done_ids.contains(&task.id))
        .collect();

    if all_tasks.is_empty() {
        draw_home_empty(app, ui);
        return;
    }

    ui.horizontal(|ui| {
        icons::inline(ui, Icon::Activity, 14.0, palette.muted);
        ui.label(
            RichText::new(format!("{} ({})", app.i18n.tr("slotsTitle"), all_tasks.len()))
                .color(palette.muted),
        );
        draw_filter_combo(app, ui, "dl_filter_combo", true);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if icons::action_button(
                ui,
                Icon::Trash2,
                app.i18n.tr("clearDone"),
                28.0,
                palette.panel_elevated,
                Color32::from_rgb(0x2b, 0x32, 0x3a),
                Stroke::new(1.0_f32, palette.border),
                palette.muted,
                palette.foreground,
                palette.control_radius(),
                false,
            )
            .clicked()
            {
                for task in &all_tasks {
                    if task.finalized {
                        app.download.hidden_done_ids.insert(task.id);
                    }
                }
            }
        });
    });

    ui.add_space(6.0);

    let filter = app.download.filter;
    let filtered: Vec<Task> = all_tasks
        .into_iter()
        .filter(|task| filter.matches(&task.status))
        .rev()
        .collect();

    if filtered.is_empty() {
        palette.card_frame().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(RichText::new(app.i18n.tr("noMatches")).color(palette.muted));
        });
        return;
    }

    egui::ScrollArea::vertical()
        .id_salt("home_tasks_scroll")
        .show(ui, |ui| {
            for task in filtered {
                draw_task_card(app, ui, &task, true);
                ui.add_space(6.0);
            }
        });
}

fn draw_home_empty(app: &MediaGuiApp, ui: &mut egui::Ui) {
    let palette = app.palette;
    palette.card_frame().show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.vertical_centered(|ui| {
            ui.add_space(34.0);
            if config::boolean(&app.config, "show_home_logo")
                && let Some(texture) = &app.logo_texture
            {
                ui.add(egui::Image::new(texture).fit_to_exact_size(Vec2::new(96.0, 54.0)));
                ui.add_space(12.0);
            } else {
                icons::inline(ui, Icon::Download, 34.0, palette.muted);
                ui.add_space(10.0);
            }
            ui.label(
                RichText::new(app.i18n.tr("noDownloads"))
                    .size(17.0)
                    .strong()
                    .color(palette.foreground),
            );
            ui.add_space(6.0);
            ui.label(RichText::new(app.i18n.tr("downloadEmptyHint")).color(palette.muted));
            ui.add_space(34.0);
        });
    });
}

fn draw_download_options_panel(app: &mut MediaGuiApp, ui: &mut egui::Ui) {
    let palette = app.palette;
    let is_russian = app.i18n.is_russian();

    palette.card_frame().show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal(|ui| {
            icons::inline(ui, Icon::Folder, 14.0, palette.muted);
            ui.label(app.i18n.tr("destinationOverride"));
            let field_width = (ui.available_width() - 200.0).max(160.0);
            ui.add(
                egui::TextEdit::singleline(&mut app.download.output_dir)
                    .desired_width(field_width)
                    .hint_text(app.i18n.tr("defaultDestination")),
            );
            if icons::button(
                ui,
                Icon::FolderOpen,
                Vec2::splat(28.0),
                palette.panel_elevated,
                Stroke::new(1.0_f32, palette.border),
                palette.foreground,
                palette.control_radius(),
            )
            .on_hover_text(app.i18n.tr("chooseFolder"))
            .clicked()
                && let Some(folder) = rfd::FileDialog::new().pick_folder()
            {
                app.download.output_dir = media::text_path(&folder);
            }
        });

        ui.horizontal(|ui| {
            icons::inline(ui, Icon::Layers, 14.0, palette.muted);
            ui.label(app.i18n.tr("dlSavedPreset"));
            let saved_presets = app.config["download_presets"]
                .as_array()
                .cloned()
                .unwrap_or_default();
            let current_name = saved_presets
                .iter()
                .find(|p| config::string(p, "id") == app.download.saved_preset_id)
                .map(|p| config::string(p, "name"))
                .unwrap_or_else(|| "—".to_string());
            let mut chosen_preset: Option<Value> = None;
            egui::ComboBox::from_id_salt("dl_saved_preset_combo")
                .selected_text(current_name)
                .show_ui(ui, |ui| {
                    let _ = ui.selectable_value(
                        &mut app.download.saved_preset_id,
                        String::new(),
                        "—",
                    );
                    for preset in &saved_presets {
                        let id = config::string(preset, "id");
                        let name = config::string(preset, "name");
                        if ui
                            .selectable_value(&mut app.download.saved_preset_id, id, name)
                            .clicked()
                        {
                            chosen_preset = Some(preset.clone());
                        }
                    }
                });
            if let Some(preset) = chosen_preset {
                apply_saved_preset_to_form(&mut app.download, &preset["fields"]);
            }

            ui.separator();
            icons::inline(ui, Icon::Music, 14.0, palette.muted);
            ui.checkbox(&mut app.download.audio_only, app.i18n.tr("dlAudioOnly"));
        });

        if !app.download.audio_only {
            ui.horizontal(|ui| {
                icons::inline(ui, Icon::Film, 14.0, palette.muted);
                ui.label(app.i18n.tr("dlVideoPreset"));
                let selected_vp_name = app
                    .video_presets
                    .iter()
                    .find(|p| config::string(p, "id") == app.download.video_preset)
                    .map(|p| localized_field(p, "name", is_russian))
                    .unwrap_or_else(|| app.download.video_preset.clone());
                egui::ComboBox::from_id_salt("dl_video_preset_combo")
                    .selected_text(selected_vp_name)
                    .width(260.0)
                    .show_ui(ui, |ui| {
                        for preset in &app.video_presets {
                            let id = config::string(preset, "id");
                            let name = localized_field(preset, "name", is_russian);
                            ui.selectable_value(&mut app.download.video_preset, id, name);
                        }
                    });

                ui.label(app.i18n.tr("dlQuality"));
                let heights = app.metadata["video_heights"]
                    .as_array()
                    .cloned()
                    .unwrap_or_default();
                let current_q = if app.download.quality.is_empty() {
                    "Max".to_string()
                } else {
                    format!("{}p", app.download.quality)
                };
                egui::ComboBox::from_id_salt("dl_quality_combo")
                    .selected_text(current_q)
                    .width(90.0)
                    .show_ui(ui, |ui| {
                        for h in heights {
                            let value = h.as_str().unwrap_or("").to_string();
                            let label = if value.is_empty() {
                                "Max".to_string()
                            } else {
                                format!("{value}p")
                            };
                            ui.selectable_value(&mut app.download.quality, value, label);
                        }
                    });
            });

            ui.horizontal(|ui| {
                ui.label(app.i18n.tr("presetVcodec"));
                egui::ComboBox::from_id_salt("dl_vcodec_combo")
                    .selected_text(&app.download.vcodec)
                    .width(110.0)
                    .show_ui(ui, |ui| {
                        for codec in ["auto", "av1", "vp9", "hevc", "h264"] {
                            ui.selectable_value(
                                &mut app.download.vcodec,
                                codec.to_string(),
                                codec,
                            );
                        }
                    });
                ui.label(app.i18n.tr("presetFps"));
                let fps_label = if app.download.fps_limit.is_empty() {
                    "Any".to_string()
                } else {
                    app.download.fps_limit.clone()
                };
                egui::ComboBox::from_id_salt("dl_fps_combo")
                    .selected_text(fps_label)
                    .width(86.0)
                    .show_ui(ui, |ui| {
                        for fps in ["", "24", "30", "50", "60"] {
                            let label = if fps.is_empty() { "Any" } else { fps };
                            ui.selectable_value(
                                &mut app.download.fps_limit,
                                fps.to_string(),
                                label,
                            );
                        }
                    });
            });
        } else {
            ui.horizontal(|ui| {
                icons::inline(ui, Icon::Music, 14.0, palette.muted);
                ui.label(app.i18n.tr("audioFmt"));
                let formats = app.metadata["audio_formats"]
                    .as_array()
                    .cloned()
                    .unwrap_or_default();
                egui::ComboBox::from_id_salt("dl_audio_fmt_combo")
                    .selected_text(&app.download.audio_format)
                    .width(100.0)
                    .show_ui(ui, |ui| {
                        for fmt in formats {
                            if let Some(s) = fmt.as_str() {
                                ui.selectable_value(
                                    &mut app.download.audio_format,
                                    s.to_string(),
                                    s,
                                );
                            }
                        }
                    });
                ui.label(app.i18n.tr("presetAudioQuality"));
                egui::ComboBox::from_id_salt("dl_audio_q_combo")
                    .selected_text(&app.download.audio_quality)
                    .width(90.0)
                    .show_ui(ui, |ui| {
                        for q in ["0", "2", "5", "9"] {
                            ui.selectable_value(
                                &mut app.download.audio_quality,
                                q.to_string(),
                                q,
                            );
                        }
                    });
            });
        }

        ui.horizontal(|ui| {
            icons::inline(ui, Icon::Scissors, 14.0, palette.muted);
            ui.label(app.i18n.tr("dlCut"));
            ui.add(
                egui::TextEdit::singleline(&mut app.download.time_range)
                    .desired_width(180.0)
                    .hint_text("00:01:00-00:03:30"),
            );
        });

        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut app.download.subs_enabled, app.i18n.tr("dlSubs"));
            ui.checkbox(&mut app.download.sponsorblock, app.i18n.tr("dlSponsor"));
            ui.checkbox(&mut app.download.embed_metadata, app.i18n.tr("dlMeta"));
            ui.checkbox(&mut app.download.embed_thumbnail, app.i18n.tr("dlThumb"));
        });

        egui::CollapsingHeader::new(app.i18n.tr("downloadOverrides")).show(ui, |ui| {
            ui.label(RichText::new(app.i18n.tr("downloadOverridesHint")).color(palette.muted));
            ui.add(
                egui::TextEdit::multiline(&mut app.download.json_overrides)
                    .desired_rows(2)
                    .desired_width(ui.available_width())
                    .code_editor()
                    .hint_text("{\"auto_subs\":true,\"sub_langs\":\"ru,en\"}"),
            );
        });

        ui.horizontal(|ui| {
            if icons::action_button(
                ui,
                Icon::Save,
                app.i18n.tr("dlSavePreset"),
                28.0,
                palette.panel_elevated,
                Color32::from_rgb(0x2b, 0x32, 0x3a),
                Stroke::new(1.0_f32, palette.border),
                palette.accent,
                palette.foreground,
                palette.control_radius(),
                false,
            )
            .clicked()
            {
                app.preset_editor.open = true;
                app.preset_editor.editing_id = None;
                app.preset_editor.name = String::new();
                app.preset_editor.fields = build_download_fields(app);
                app.switch_view(View::Presets);
            }
        });
    });
}

fn apply_saved_preset_to_form(form: &mut crate::gui::state::DownloadForm, fields: &Value) {
    if !fields.is_object() {
        return;
    }
    form.audio_only = config::boolean(fields, "audio_only");
    let vp = config::string(fields, "video_preset");
    if !vp.is_empty() {
        form.video_preset = vp;
    }
    form.quality = config::string(fields, "quality");
    let vc = config::string(fields, "vcodec");
    if !vc.is_empty() {
        form.vcodec = vc;
    }
    form.fps_limit = config::string(fields, "fps_limit");
    let af = config::string(fields, "audio_format");
    if !af.is_empty() {
        form.audio_format = af;
    }
    let aq = config::string(fields, "audio_quality");
    if !aq.is_empty() {
        form.audio_quality = aq;
    }
    form.time_range = config::string(fields, "download_section");
    form.subs_enabled = config::boolean(fields, "subs_enabled");
    form.sponsorblock = config::string(fields, "sponsorblock") != "off"
        && !config::string(fields, "sponsorblock").is_empty();
    form.embed_metadata = config::boolean(fields, "embed_metadata");
    form.embed_thumbnail = config::boolean(fields, "embed_thumbnail");
}

fn build_download_fields(app: &MediaGuiApp) -> Value {
    let mut fields = config::download_fields();
    fields["audio_only"] = json!(app.download.audio_only || app.download.mode == "audio");
    fields["video_preset"] = json!(app.download.video_preset);
    fields["quality"] = json!(app.download.quality);
    fields["vcodec"] = json!(app.download.vcodec);
    fields["fps_limit"] = json!(app.download.fps_limit);
    fields["audio_format"] = json!(app.download.audio_format);
    fields["audio_quality"] = json!(app.download.audio_quality);
    fields["download_section"] = json!(app.download.time_range.trim());
    fields["subs_enabled"] = json!(app.download.subs_enabled);
    fields["sponsorblock"] = json!(if app.download.sponsorblock {
        "remove"
    } else {
        "off"
    });
    fields["embed_metadata"] = json!(app.download.embed_metadata);
    fields["embed_thumbnail"] = json!(app.download.embed_thumbnail);

    if !app.download.saved_preset_id.is_empty()
        && let Some(presets) = app.config["download_presets"].as_array()
        && let Some(preset) = presets
            .iter()
            .find(|p| config::string(p, "id") == app.download.saved_preset_id)
    {
        let _ = config::merge(&mut fields, &preset["fields"]);
        fields["audio_only"] = json!(app.download.audio_only || app.download.mode == "audio");
        if !app.download.time_range.trim().is_empty() {
            fields["download_section"] = json!(app.download.time_range.trim());
        }
    }

    if !app.download.json_overrides.trim().is_empty()
        && let Ok(parsed) = serde_json::from_str::<Value>(&app.download.json_overrides)
    {
        let _ = config::merge(&mut fields, &parsed);
    }
    fields
}

fn start_downloads(app: &mut MediaGuiApp) {
    let urls: Vec<String> = app
        .download
        .urls
        .lines()
        .flat_map(|line| line.split_whitespace())
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .map(str::to_string)
        .collect();

    if urls.is_empty() {
        let message = app.i18n.tr("downloadLinksHint").to_string();
        app.toast(message, true);
        return;
    }

    let fields = build_download_fields(app);
    let thumbnail = match app.download.mode.as_str() {
        "png" | "jpg" | "webp" => Some(app.download.mode.as_str()),
        _ => None,
    };
    let out_dir = app.download.output_dir.trim().to_string();
    let mut started = 0usize;
    let mut first_error: Option<String> = None;

    for url in &urls {
        match download::build(
            url,
            &fields,
            &app.config,
            &out_dir,
            app.download.whole_playlist,
            thumbnail,
        ) {
            Ok(plan) => match app.queue.enqueue(plan, "Download", url, "") {
                Ok(_id) => started += 1,
                Err(error) => {
                    if first_error.is_none() {
                        first_error = Some(format!("{error:#}"));
                    }
                }
            },
            Err(error) => {
                if first_error.is_none() {
                    first_error = Some(format!("{error:#}"));
                }
            }
        }
    }

    if started > 0 {
        app.download.urls.clear();
        app.toast(format!("Queued: {started}"), false);
    }
    if let Some(error) = first_error {
        app.toast(error, true);
    }
}

pub fn draw_queue(app: &mut MediaGuiApp, ui: &mut egui::Ui) {
    let palette = app.palette;

    ui.horizontal(|ui| {
        draw_filter_combo(app, ui, "queue_filter_combo", false);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if icons::button(
                ui,
                Icon::RotateCw,
                Vec2::splat(28.0),
                palette.panel_elevated,
                Stroke::new(1.0_f32, palette.border),
                palette.foreground,
                palette.control_radius(),
            )
            .on_hover_text(app.i18n.tr("refresh"))
            .clicked()
            {
                app.refresh_history();
            }
        });
    });

    ui.add_space(6.0);

    let tasks: Vec<Task> = app
        .queue
        .list()
        .into_iter()
        .filter(|task| app.queue_filter.matches(&task.status))
        .rev()
        .collect();

    if tasks.is_empty() {
        palette.card_frame().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.vertical_centered(|ui| {
                ui.add_space(24.0);
                icons::inline(ui, Icon::Activity, 28.0, palette.muted);
                ui.add_space(8.0);
                ui.label(RichText::new(app.i18n.tr("noMatches")).color(palette.muted));
                ui.add_space(24.0);
            });
        });
        return;
    }

    egui::ScrollArea::vertical()
        .id_salt("queue_tasks_scroll")
        .show(ui, |ui| {
            for task in tasks {
                draw_task_card(app, ui, &task, true);
                ui.add_space(6.0);
            }
        });
}

fn draw_filter_combo(app: &mut MediaGuiApp, ui: &mut egui::Ui, id: &str, is_download: bool) {
    let filter_ref = if is_download {
        &mut app.download.filter
    } else {
        &mut app.queue_filter
    };
    let options = [
        (TaskFilter::All, app.i18n.tr("allTasks")),
        (TaskFilter::Active, app.i18n.tr("activeTasks")),
        (TaskFilter::Done, app.i18n.tr("finishedTasks")),
        (TaskFilter::Issues, app.i18n.tr("problemTasks")),
    ];
    let current_text = options
        .iter()
        .find(|(f, _)| *f == *filter_ref)
        .map(|(_, label)| *label)
        .unwrap_or("All");
    egui::ComboBox::from_id_salt(id)
        .selected_text(current_text)
        .show_ui(ui, |ui| {
            for (value, label) in options {
                ui.selectable_value(filter_ref, value, label);
            }
        });
}

pub fn draw_task_card(app: &mut MediaGuiApp, ui: &mut egui::Ui, task: &Task, inline_log: bool) {
    let palette = app.palette;
    let status_color = theme::status_color(&palette, &task.status);

    palette.card_frame().show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!("#{}", task.id))
                    .monospace()
                    .color(palette.muted),
            );
            ui.label(RichText::new(&task.title).strong());
            ui.label(RichText::new(&task.status).strong().color(status_color));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if task.active() {
                    if icons::button(
                        ui,
                        Icon::X,
                        Vec2::splat(26.0),
                        palette.panel_elevated,
                        Stroke::new(1.0_f32, palette.danger),
                        palette.danger,
                        palette.control_radius(),
                    )
                    .on_hover_text(app.i18n.tr("cancel"))
                    .clicked()
                    {
                        app.queue.cancel(task.id);
                    }
                } else if task.status != "done"
                    && task.status != "completed"
                    && icons::button(
                        ui,
                        Icon::RotateCw,
                        Vec2::splat(26.0),
                        palette.panel_elevated,
                        Stroke::new(1.0_f32, palette.border),
                        palette.foreground,
                        palette.control_radius(),
                    )
                    .on_hover_text("Retry")
                    .clicked()
                {
                    match app.queue.retry(task.id) {
                        Ok(new_id) => app.toast(format!("Retried as #{new_id}"), false),
                        Err(error) => app.toast(format!("{error:#}"), true),
                    }
                }

                if icons::button(
                    ui,
                    Icon::Maximize2,
                    Vec2::splat(26.0),
                    palette.panel_elevated,
                    Stroke::new(1.0_f32, palette.border),
                    palette.muted,
                    palette.control_radius(),
                )
                .on_hover_text(app.i18n.tr("taskLog"))
                .clicked()
                {
                    app.log_dialog_task_id = Some(task.id);
                }

                if inline_log
                    && icons::button(
                        ui,
                        Icon::Terminal,
                        Vec2::splat(26.0),
                        palette.panel_elevated,
                        Stroke::new(1.0_f32, palette.border),
                        palette.muted,
                        palette.control_radius(),
                    )
                    .on_hover_text(app.i18n.tr("taskLog"))
                    .clicked()
                    && !app.download.expanded_logs.remove(&task.id)
                {
                    app.download.expanded_logs.insert(task.id);
                }

                if !task.target.is_empty()
                    && std::path::Path::new(&task.target).exists()
                    && icons::button(
                        ui,
                        Icon::Play,
                        Vec2::splat(26.0),
                        palette.panel_elevated,
                        Stroke::new(1.0_f32, palette.border),
                        palette.accent,
                        palette.control_radius(),
                    )
                    .on_hover_text("Open")
                    .clicked()
                {
                    open_with_system(&task.target);
                }
            });
        });

        let subtitle = if !task.source.is_empty() {
            task.source.as_str()
        } else {
            task.target.as_str()
        };
        if !subtitle.is_empty() {
            ui.label(RichText::new(subtitle).small().color(palette.muted));
        }

        ui.add_space(4.0);
        theme::draw_progress_bar(ui, &palette, task.progress, &task.status);
        ui.horizontal(|ui| {
            ui.label(RichText::new(&task.stage).small().color(palette.muted));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    RichText::new(format!("{:.0}%", task.progress.clamp(0.0, 100.0)))
                        .small()
                        .monospace()
                        .color(status_color),
                );
            });
        });

        if inline_log && app.download.expanded_logs.contains(&task.id) {
            ui.add_space(4.0);
            palette.recessed_frame().show(ui, |ui| {
                let tail: String = task
                    .log_tail
                    .iter()
                    .rev()
                    .take(16)
                    .rev()
                    .cloned()
                    .collect::<Vec<_>>()
                    .join("\n");
                ui.add(
                    egui::Label::new(
                        RichText::new(if tail.is_empty() { "…" } else { &tail })
                            .monospace()
                            .size(11.0)
                            .color(palette.muted),
                    )
                    .wrap(),
                );
            });
        }
    });
}

pub fn draw_library(app: &mut MediaGuiApp, ui: &mut egui::Ui) {
    let palette = app.palette;

    ui.horizontal(|ui| {
        if !app.library_folder.is_empty()
            && icons::button(
                ui,
                Icon::ArrowUp,
                Vec2::splat(28.0),
                palette.panel_elevated,
                Stroke::new(1.0_f32, palette.border),
                palette.foreground,
                palette.control_radius(),
            )
            .on_hover_text(app.i18n.tr("parentFolder"))
            .clicked()
        {
            let parent = std::path::Path::new(&app.library_folder)
                .parent()
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_default();
            app.library_folder = parent;
            app.refresh_library();
        }
        icons::inline(ui, Icon::Search, 15.0, palette.muted);
        ui.add(
            egui::TextEdit::singleline(&mut app.library_search)
                .desired_width(240.0)
                .hint_text(app.i18n.tr("searchLibrary")),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if icons::button(
                ui,
                Icon::RotateCw,
                Vec2::splat(28.0),
                palette.panel_elevated,
                Stroke::new(1.0_f32, palette.border),
                palette.foreground,
                palette.control_radius(),
            )
            .on_hover_text(app.i18n.tr("refresh"))
            .clicked()
            {
                app.refresh_library();
            }
            ui.label(
                RichText::new(media::text_path(&app.library_browse.current_dir))
                    .small()
                    .color(palette.muted),
            );
        });
    });

    ui.add_space(8.0);

    // Folders row
    let dirs = app.library_browse.dirs.clone();
    if !dirs.is_empty() {
        ui.horizontal_wrapped(|ui| {
            for dir in dirs {
                if icons::action_button(
                    ui,
                    Icon::Folder,
                    &dir,
                    28.0,
                    palette.panel,
                    palette.panel_elevated,
                    Stroke::new(1.0_f32, palette.border),
                    palette.accent,
                    palette.foreground,
                    palette.control_radius(),
                    false,
                )
                .clicked()
                {
                    app.library_folder = if app.library_folder.is_empty() {
                        dir
                    } else {
                        format!("{}/{dir}", app.library_folder)
                    };
                    app.refresh_library();
                }
            }
        });
        ui.add_space(8.0);
    }

    let needle = app.library_search.trim().to_lowercase();
    let files: Vec<Value> = app
        .library_browse
        .files
        .iter()
        .filter(|file| {
            needle.is_empty()
                || config::string(file, "name")
                    .to_lowercase()
                    .contains(&needle)
        })
        .cloned()
        .collect();

    if files.is_empty() {
        palette.card_frame().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.vertical_centered(|ui| {
                ui.add_space(24.0);
                icons::inline(ui, Icon::Film, 28.0, palette.muted);
                ui.add_space(8.0);
                ui.label(RichText::new(app.i18n.tr("noMatches")).color(palette.muted));
                ui.add_space(24.0);
            });
        });
        return;
    }

    let base_dir = app.library_browse.current_dir.clone();
    let columns = ((ui.available_width() / 245.0).floor() as usize).max(1);

    egui::ScrollArea::vertical()
        .id_salt("library_scroll")
        .show(ui, |ui| {
            egui::Grid::new("library_grid")
                .spacing(Vec2::new(10.0, 10.0))
                .show(ui, |ui| {
                    for (index, file) in files.iter().enumerate() {
                        let name = config::string(file, "name");
                        let size = file["size"].as_u64().unwrap_or(0);
                        let mtime = config::string(file, "mtime");
                        let is_media = config::boolean(file, "is_media");
                        let full_path = media::text_path(&base_dir.join(&name));

                        if is_media {
                            app.request_thumbnail(full_path.clone());
                        }

                        let card_width = ((ui.available_width() - ((columns - 1) as f32) * 10.0)
                            / (columns as f32))
                            .max(200.0);

                        ui.allocate_ui(Vec2::new(card_width, 194.0), |ui| {
                            palette
                                .card_frame()
                                .stroke(Stroke::new(1.0_f32, palette.border))
                                .show(ui, |ui| {
                                    ui.set_width(card_width - 24.0);
                                    let thumb_size = Vec2::new(card_width - 24.0, 108.0);
                                    if let Some(handle) = app.thumbs.get(&full_path) {
                                        ui.add(
                                            egui::Image::new(handle).fit_to_exact_size(thumb_size),
                                        );
                                    } else {
                                        let (rect, _resp) = ui
                                            .allocate_exact_size(thumb_size, egui::Sense::hover());
                                        ui.painter().rect_filled(
                                            rect,
                                            palette.control_radius(),
                                            palette.input,
                                        );
                                        let icon_rect = egui::Rect::from_center_size(
                                            rect.center(),
                                            Vec2::splat(26.0),
                                        );
                                        icons::paint(
                                            ui.painter(),
                                            icon_rect,
                                            if is_media {
                                                Icon::Play
                                            } else {
                                                Icon::FileText
                                            },
                                            palette.muted,
                                            1.6,
                                        );
                                    }

                                    ui.add_space(4.0);
                                    ui.add(
                                        egui::Label::new(RichText::new(&name).strong()).truncate(),
                                    );
                                    ui.label(
                                        RichText::new(format!(
                                            "{} · {}",
                                            format_bytes(size),
                                            mtime
                                        ))
                                        .small()
                                        .color(palette.muted),
                                    );
                                    ui.horizontal(|ui| {
                                        if icons::button(
                                            ui,
                                            Icon::Play,
                                            Vec2::splat(26.0),
                                            palette.panel_elevated,
                                            Stroke::new(1.0_f32, palette.border),
                                            palette.accent,
                                            palette.control_radius(),
                                        )
                                        .on_hover_text("Open")
                                        .clicked()
                                        {
                                            open_with_system(&full_path);
                                        }
                                        if icons::button(
                                            ui,
                                            Icon::Scissors,
                                            Vec2::splat(26.0),
                                            palette.panel_elevated,
                                            Stroke::new(1.0_f32, palette.border),
                                            palette.foreground,
                                            palette.control_radius(),
                                        )
                                        .on_hover_text(app.i18n.tr("editorTitle"))
                                        .clicked()
                                        {
                                            app.editor.input_path = full_path.clone();
                                            app.editor.open_path_input = full_path.clone();
                                            app.trigger_probe(full_path.clone());
                                            app.switch_view(View::Workspace);
                                        }
                                        if icons::button(
                                            ui,
                                            Icon::ArrowLeftRight,
                                            Vec2::splat(26.0),
                                            palette.panel_elevated,
                                            Stroke::new(1.0_f32, palette.border),
                                            palette.foreground,
                                            palette.control_radius(),
                                        )
                                        .on_hover_text(app.i18n.tr("convertTitle"))
                                        .clicked()
                                        {
                                            app.convert.input_path = full_path;
                                            app.switch_view(View::Convert);
                                        }
                                    });
                                });
                        });

                        if (index + 1) % columns == 0 {
                            ui.end_row();
                        }
                    }
                });
        });
}

pub fn draw_convert(app: &mut MediaGuiApp, ui: &mut egui::Ui) {
    let palette = app.palette;
    let is_russian = app.i18n.is_russian();

    ui.columns(2, |columns| {
        // Left: file browser
        palette.card_frame().show(&mut columns[0], |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                icons::inline(ui, Icon::FolderOpen, 15.0, palette.accent);
                ui.label(RichText::new(app.i18n.tr("browse")).strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if icons::button(
                        ui,
                        Icon::RotateCw,
                        Vec2::splat(26.0),
                        palette.panel_elevated,
                        Stroke::new(1.0_f32, palette.border),
                        palette.foreground,
                        palette.control_radius(),
                    )
                    .on_hover_text(app.i18n.tr("refresh"))
                    .clicked()
                    {
                        app.refresh_convert_browse();
                    }
                    if !app.convert.browse.parent_dir.is_empty()
                        && icons::button(
                            ui,
                            Icon::ArrowUp,
                            Vec2::splat(26.0),
                            palette.panel_elevated,
                            Stroke::new(1.0_f32, palette.border),
                            palette.foreground,
                            palette.control_radius(),
                        )
                        .on_hover_text(app.i18n.tr("up"))
                        .clicked()
                    {
                        app.convert.browse.current_dir =
                            std::path::PathBuf::from(&app.convert.browse.parent_dir);
                        app.refresh_convert_browse();
                    }
                });
            });
            ui.label(
                RichText::new(media::text_path(&app.convert.browse.current_dir))
                    .small()
                    .color(palette.muted),
            );
            ui.separator();

            egui::ScrollArea::vertical()
                .id_salt("convert_browse_scroll")
                .max_height(460.0)
                .show(ui, |ui| {
                    let dirs = app.convert.browse.dirs.clone();
                    for dir in dirs {
                        if icons::icon_label_button(
                            ui,
                            Icon::Folder,
                            &dir,
                            28.0,
                            ui.available_width(),
                            Color32::TRANSPARENT,
                            Color32::from_rgba_unmultiplied(255, 255, 255, 12),
                            Stroke::NONE,
                            palette.accent,
                            palette.foreground,
                            palette.control_radius(),
                            false,
                        )
                        .clicked()
                        {
                            app.convert.browse.current_dir =
                                app.convert.browse.current_dir.join(dir);
                            app.refresh_convert_browse();
                        }
                    }
                    let files = app.convert.browse.files.clone();
                    for file in files {
                        let name = config::string(&file, "name");
                        let size = file["size"].as_u64().unwrap_or(0);
                        let full = media::text_path(&app.convert.browse.current_dir.join(&name));
                        let selected = app.convert.input_path == full;
                        let label = format!("{name} ({})", format_bytes(size));
                        if icons::icon_label_button(
                            ui,
                            Icon::Film,
                            &label,
                            28.0,
                            ui.available_width(),
                            if selected {
                                palette.accent_dim
                            } else {
                                Color32::TRANSPARENT
                            },
                            Color32::from_rgba_unmultiplied(255, 255, 255, 12),
                            if selected {
                                Stroke::new(1.0_f32, palette.accent)
                            } else {
                                Stroke::NONE
                            },
                            if selected {
                                palette.accent
                            } else {
                                palette.muted
                            },
                            palette.foreground,
                            palette.control_radius(),
                            false,
                        )
                        .clicked()
                        {
                            app.convert.input_path = full;
                        }
                    }
                });
        });

        // Right: conversion form
        palette.card_frame().show(&mut columns[1], |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(app.i18n.tr("convInput"));
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut app.convert.input_path)
                        .desired_width((ui.available_width() - 40.0).max(120.0))
                        .hint_text(app.i18n.tr("convInputPh")),
                );
                if icons::button(
                    ui,
                    Icon::FolderOpen,
                    Vec2::splat(28.0),
                    palette.panel_elevated,
                    Stroke::new(1.0_f32, palette.border),
                    palette.foreground,
                    palette.control_radius(),
                )
                .clicked()
                    && let Some(file) = rfd::FileDialog::new().pick_file()
                {
                    app.convert.input_path = media::text_path(&file);
                }
            });

            ui.add_space(6.0);
            ui.label(app.i18n.tr("convPreset"));
            let preset_count = app.convert_presets.len();
            if preset_count > 0 {
                if app.convert.preset_index >= preset_count {
                    app.convert.preset_index = 0;
                }
                let current_label = localized_field(
                    &app.convert_presets[app.convert.preset_index],
                    "name",
                    is_russian,
                );
                egui::ComboBox::from_id_salt("convert_preset_combo")
                    .selected_text(current_label)
                    .width(ui.available_width().min(420.0))
                    .show_ui(ui, |ui| {
                        for (index, preset) in app.convert_presets.iter().enumerate() {
                            let label = localized_field(preset, "name", is_russian);
                            ui.selectable_value(&mut app.convert.preset_index, index, label);
                        }
                    });
                let desc = localized_field(
                    &app.convert_presets[app.convert.preset_index],
                    "desc",
                    is_russian,
                );
                if !desc.is_empty() {
                    ui.label(RichText::new(desc).small().color(palette.muted));
                }
            }

            ui.add_space(6.0);
            ui.label(app.i18n.tr("convOutput"));
            ui.add(
                egui::TextEdit::singleline(&mut app.convert.output_path)
                    .desired_width(ui.available_width())
                    .hint_text(app.i18n.tr("convOutputPh")),
            );

            ui.add_space(10.0);
            let hover_fill = Color32::from_rgb(
                palette.accent.r().saturating_sub(14),
                palette.accent.g().saturating_sub(14),
                palette.accent.b(),
            );
            if icons::action_button(
                ui,
                Icon::ArrowLeftRight,
                app.i18n.tr("convertBtn"),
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
                && preset_count > 0
            {
                let preset_id =
                    config::string(&app.convert_presets[app.convert.preset_index], "id");
                let input = app.convert.input_path.trim().to_string();
                let output = app.convert.output_path.trim().to_string();
                match media::conversion_plan(&preset_id, &input, &output, &app.config) {
                    Ok(plan) => match app.queue.enqueue(plan, "Convert", &input, "") {
                        Ok(id) => app.toast(format!("Convert queued #{id}"), false),
                        Err(error) => app.toast(format!("{error:#}"), true),
                    },
                    Err(error) => app.toast(format!("{error:#}"), true),
                }
            }

            ui.add_space(10.0);
            ui.separator();
            let convert_tasks: Vec<Task> = app
                .queue
                .list()
                .into_iter()
                .filter(|task| task.title == "Convert")
                .rev()
                .take(8)
                .collect();
            for task in convert_tasks {
                draw_task_card(app, ui, &task, false);
                ui.add_space(4.0);
            }
        });
    });
}
