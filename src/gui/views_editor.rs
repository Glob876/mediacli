use crate::{
    config,
    gui::{
        icons::{self, Icon},
        state::{BgMessage, EditorSection, InspectorTab, MediaGuiApp, format_bytes},
        theme,
        views_home::draw_task_card,
    },
    media,
    queue::Task,
    storage,
};
use eframe::egui::{self, Color32, RichText, Stroke, Vec2};
use serde_json::{Value, json};

pub fn draw_workspace(app: &mut MediaGuiApp, ui: &mut egui::Ui) {
    let palette = app.palette;

    // Top toolbar with Lucide icons
    ui.horizontal_wrapped(|ui| {
        let btn_hover = Color32::from_rgb(0x2b, 0x32, 0x3a);
        if icons::action_button(
            ui,
            Icon::FolderOpen,
            app.i18n.tr("openMedia"),
            30.0,
            palette.panel_elevated,
            btn_hover,
            Stroke::new(1.0_f32, palette.border),
            palette.accent,
            palette.foreground,
            palette.control_radius(),
            false,
        )
        .clicked()
            && let Some(file) = rfd::FileDialog::new().pick_file()
        {
            let path = media::text_path(&file);
            app.editor.input_path = path.clone();
            app.editor.open_path_input = path.clone();
            app.trigger_probe(path);
        }
        if icons::action_button(
            ui,
            Icon::FileText,
            app.i18n.tr("importProject"),
            30.0,
            palette.panel_elevated,
            btn_hover,
            Stroke::new(1.0_f32, palette.border),
            palette.muted,
            palette.foreground,
            palette.control_radius(),
            false,
        )
        .clicked()
            && let Some(file) = rfd::FileDialog::new()
                .add_filter("JSON", &["json"])
                .pick_file()
        {
            match std::fs::read_to_string(&file) {
                Ok(raw) => match serde_json::from_str::<media::Pipeline>(&raw) {
                    Ok(pipeline) => {
                        app.editor.operations = pipeline.operations;
                        if let Some(first) = pipeline.inputs.first() {
                            app.editor.input_path = first.clone();
                            app.editor.open_path_input = first.clone();
                            app.trigger_probe(first.clone());
                        }
                        app.editor.output_path = pipeline.output.path;
                        app.editor.overwrite = pipeline.output.overwrite;
                        app.editor.two_pass = pipeline.output.two_pass;
                        if pipeline.output.target_megabytes > 0.0 {
                            app.editor.target_megabytes =
                                pipeline.output.target_megabytes.to_string();
                        }
                        app.toast("Project loaded", false);
                    }
                    Err(error) => app.toast(format!("Invalid project: {error}"), true),
                },
                Err(error) => app.toast(format!("{error}"), true),
            }
        }
        if icons::action_button(
            ui,
            Icon::Save,
            app.i18n.tr("saveProject"),
            30.0,
            palette.panel_elevated,
            btn_hover,
            Stroke::new(1.0_f32, palette.border),
            palette.muted,
            palette.foreground,
            palette.control_radius(),
            false,
        )
        .clicked()
            && let Some(file) = rfd::FileDialog::new()
                .set_file_name("mediacli-project.json")
                .save_file()
        {
            let pipeline = app.editor.build_pipeline();
            match serde_json::to_vec_pretty(&pipeline) {
                Ok(bytes) => {
                    if let Err(error) = std::fs::write(&file, bytes) {
                        app.toast(format!("{error}"), true);
                    } else {
                        app.toast("Project saved", false);
                    }
                }
                Err(error) => app.toast(format!("{error}"), true),
            }
        }
        if icons::action_button(
            ui,
            Icon::Package,
            app.i18n.tr("batchTitle"),
            30.0,
            palette.panel_elevated,
            btn_hover,
            Stroke::new(1.0_f32, palette.border),
            palette.muted,
            palette.foreground,
            palette.control_radius(),
            false,
        )
        .clicked()
        {
            app.editor.batch_open = true;
        }
    });

    ui.add_space(6.0);

    // Quick open input bar when no file selected
    if app.editor.input_path.trim().is_empty() {
        palette.card_frame().show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.label(
                    RichText::new(app.i18n.tr("wsEmptyTitle"))
                        .size(16.0)
                        .strong(),
                );
                ui.label(
                    RichText::new(app.i18n.tr("wsEmptyHint"))
                        .small()
                        .color(palette.muted),
                );
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut app.editor.open_path_input)
                            .desired_width(380.0)
                            .hint_text("/path/to/video.mp4"),
                    );
                    if theme::primary_button(ui, &palette, app.i18n.tr("wsOpen")).clicked() {
                        let path = app.editor.open_path_input.trim().to_string();
                        if !path.is_empty() {
                            app.editor.input_path = path.clone();
                            app.trigger_probe(path);
                        }
                    }
                });
            });
        });
        ui.add_space(8.0);
    }

    // Main 3-column layout: nav | center | right (inspector & quick add)
    ui.horizontal_top(|ui| {
        // Section sidebar with Lucide icons
        ui.vertical(|ui| {
            ui.set_width(164.0);
            let sections = [
                (EditorSection::File, Icon::Folder, app.i18n.tr("wsNavFile")),
                (EditorSection::Video, Icon::Film, app.i18n.tr("wsNavVideo")),
                (EditorSection::Audio, Icon::Music, app.i18n.tr("wsNavAudio")),
                (EditorSection::Cut, Icon::Scissors, app.i18n.tr("wsNavCut")),
                (
                    EditorSection::Filter,
                    Icon::Sliders,
                    app.i18n.tr("wsNavFilter"),
                ),
                (
                    EditorSection::Subtitles,
                    Icon::Subtitles,
                    app.i18n.tr("wsNavSubs"),
                ),
                (EditorSection::Metadata, Icon::Tag, app.i18n.tr("wsNavMeta")),
                (
                    EditorSection::Inspector,
                    Icon::Info,
                    app.i18n.tr("wsNavInspector"),
                ),
            ];
            for (section, icon, label) in sections {
                let active = app.editor.section == section;
                let fill = if active {
                    palette.accent_dim
                } else {
                    palette.panel
                };
                let hover_fill = if active {
                    palette.accent_dim
                } else {
                    palette.panel_elevated
                };
                let stroke = if active {
                    Stroke::new(1.0_f32, palette.accent)
                } else {
                    Stroke::new(1.0_f32, palette.border)
                };
                let icon_color = if active {
                    palette.accent
                } else {
                    palette.muted
                };
                let text_color = if active {
                    palette.foreground
                } else {
                    palette.muted
                };
                if icons::icon_label_button(
                    ui,
                    icon,
                    label,
                    32.0,
                    160.0,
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
                    app.editor.section = section;
                }
                ui.add_space(2.0);
            }
        });

        ui.add_space(8.0);

        let right_width = 270.0;
        let center_width = (ui.available_width() - right_width - 12.0).max(280.0);

        // Center column
        ui.vertical(|ui| {
            ui.set_width(center_width);

            // Selected operations card
            palette.card_frame().show(ui, |ui| {
                ui.label(RichText::new(app.i18n.tr("wsSelectedTitle")).strong());
                if !app.editor.input_path.is_empty() {
                    ui.label(
                        RichText::new(&app.editor.input_path)
                            .small()
                            .color(palette.muted),
                    );
                }

                ui.add_space(4.0);
                if app.editor.operations.is_empty() {
                    ui.label(
                        RichText::new(app.i18n.tr("wsDropHint"))
                            .small()
                            .color(palette.muted),
                    );
                } else {
                    let mut remove_index: Option<usize> = None;
                    let mut move_up: Option<usize> = None;
                    ui.horizontal_wrapped(|ui| {
                        for (index, op) in app.editor.operations.iter().enumerate() {
                            palette.recessed_frame().show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(&op.kind).strong().color(palette.accent),
                                    );
                                    if index > 0 && ui.small_button("↑").clicked() {
                                        move_up = Some(index);
                                    }
                                    if ui.small_button("×").clicked() {
                                        remove_index = Some(index);
                                    }
                                });
                            });
                        }
                    });
                    if let Some(index) = move_up {
                        app.editor.operations.swap(index - 1, index);
                    }
                    if let Some(index) = remove_index {
                        app.editor.operations.remove(index);
                    }
                }

                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    if ui.button(app.i18n.tr("wsShowCommand")).clicked() {
                        let pipeline = app.editor.build_pipeline();
                        match media::build(&pipeline, &app.config) {
                            Ok(plan) => {
                                app.editor.command_preview = plan
                                    .commands
                                    .iter()
                                    .map(|cmd| media::display_command(cmd))
                                    .collect::<Vec<_>>()
                                    .join("\n\n");
                            }
                            Err(error) => {
                                app.editor.command_preview = format!("Error: {error:#}");
                            }
                        }
                    }
                    if ui.button(app.i18n.tr("actionPresets")).clicked() {
                        app.refresh_action_presets();
                        app.editor.action_presets_open = true;
                    }
                    if ui.button(app.i18n.tr("editJson")).clicked() {
                        let json_text = serde_json::to_string_pretty(&app.editor.operations)
                            .unwrap_or_else(|_| "[]".to_string());
                        app.editor.json_dialog_text = json_text;
                        app.editor.json_dialog_error.clear();
                        app.editor.json_dialog_open = true;
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if theme::primary_button(ui, &palette, app.i18n.tr("wsExport")).clicked() {
                            let pipeline = app.editor.build_pipeline();
                            match media::build(&pipeline, &app.config) {
                                Ok(plan) => {
                                    let group = format!("pipeline_{}", media::timestamp());
                                    let source = pipeline.inputs.join(",");
                                    match app.queue.enqueue(
                                        plan,
                                        &format!("Pipeline: {}", pipeline.name),
                                        &source,
                                        &group,
                                    ) {
                                        Ok(id) => app.toast(format!("Export queued #{id}"), false),
                                        Err(error) => app.toast(format!("{error:#}"), true),
                                    }
                                }
                                Err(error) => app.toast(format!("{error:#}"), true),
                            }
                        }
                    });
                });

                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label(app.i18n.tr("convOutput"));
                    ui.add(
                        egui::TextEdit::singleline(&mut app.editor.output_path)
                            .desired_width(ui.available_width())
                            .hint_text("auto"),
                    );
                });

                egui::CollapsingHeader::new(app.i18n.tr("exportOptions")).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(app.i18n.tr("targetSize"));
                        ui.add(
                            egui::TextEdit::singleline(&mut app.editor.target_megabytes)
                                .desired_width(90.0),
                        );
                        ui.checkbox(&mut app.editor.two_pass, app.i18n.tr("twoPass"));
                    });
                    ui.checkbox(&mut app.editor.overwrite, app.i18n.tr("overwriteResult"));
                });

                if !app.editor.command_preview.is_empty() {
                    ui.add_space(4.0);
                    palette.recessed_frame().show(ui, |ui| {
                        ui.add(
                            egui::Label::new(
                                RichText::new(&app.editor.command_preview)
                                    .monospace()
                                    .size(11.0)
                                    .color(palette.muted),
                            )
                            .wrap(),
                        );
                    });
                }
            });

            ui.add_space(8.0);

            // Active editor section
            palette
                .card_frame()
                .show(ui, |ui| match app.editor.section {
                    EditorSection::File => draw_section_file(app, ui),
                    EditorSection::Video => draw_section_video(app, ui),
                    EditorSection::Audio => draw_section_audio(app, ui),
                    EditorSection::Cut => draw_section_cut(app, ui),
                    EditorSection::Filter => draw_section_filter(app, ui),
                    EditorSection::Subtitles => draw_section_subs(app, ui),
                    EditorSection::Metadata => draw_section_meta(app, ui),
                    EditorSection::Inspector => draw_section_inspector(app, ui),
                });

            ui.add_space(8.0);

            // Recent editor tasks
            let editor_tasks: Vec<Task> = app
                .queue
                .list()
                .into_iter()
                .filter(|task| {
                    task.title.starts_with("Pipeline")
                        || task.title == "Ranges"
                        || task.title == "Batch"
                })
                .rev()
                .take(5)
                .collect();
            if !editor_tasks.is_empty() {
                palette.card_frame().show(ui, |ui| {
                    ui.label(RichText::new(app.i18n.tr("wsQueue")).strong());
                    for task in editor_tasks {
                        draw_task_card(app, ui, &task, false);
                        ui.add_space(4.0);
                    }
                });
            }
        });

        ui.add_space(8.0);

        // Right column: Quick actions + compact inspector + 5s preview
        ui.vertical(|ui| {
            ui.set_width(right_width);

            palette.card_frame().show(ui, |ui| {
                ui.label(RichText::new(app.i18n.tr("wsAvailableTitle")).strong());
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    let quick_ops = [
                        ("transcode", EditorSection::Video),
                        ("trim", EditorSection::Cut),
                        ("aspect", EditorSection::Cut),
                        ("audio", EditorSection::Audio),
                        ("filter", EditorSection::Filter),
                        ("subtitle", EditorSection::Subtitles),
                        ("metadata", EditorSection::Metadata),
                    ];
                    for (name, target_section) in quick_ops {
                        if ui.small_button(name).clicked() {
                            app.editor.section = target_section;
                        }
                    }
                });
            });

            ui.add_space(8.0);

            palette.card_frame().show(ui, |ui| {
                ui.label(RichText::new(app.i18n.tr("wsPreviewTitle")).strong());
                let button_label = if app.editor.preview_busy {
                    "…"
                } else {
                    app.i18n.tr("wsPreviewBtn")
                };
                if ui
                    .add_enabled(!app.editor.preview_busy, egui::Button::new(button_label))
                    .clicked()
                {
                    generate_preview(app);
                }
                if !app.editor.preview_path.is_empty() {
                    ui.label(
                        RichText::new(&app.editor.preview_path)
                            .small()
                            .color(palette.muted),
                    );
                }

                ui.separator();
                ui.horizontal(|ui| {
                    ui.selectable_value(
                        &mut app.editor.inspector_tab,
                        InspectorTab::Streams,
                        "Streams",
                    );
                    ui.selectable_value(
                        &mut app.editor.inspector_tab,
                        InspectorTab::Format,
                        "Format",
                    );
                    ui.selectable_value(&mut app.editor.inspector_tab, InspectorTab::Raw, "JSON");
                });
                let text = format_inspector_text(app);
                egui::ScrollArea::vertical()
                    .id_salt("inspector_side_scroll")
                    .max_height(220.0)
                    .show(ui, |ui| {
                        palette.recessed_frame().show(ui, |ui| {
                            ui.add(
                                egui::Label::new(
                                    RichText::new(text)
                                        .monospace()
                                        .size(10.5)
                                        .color(palette.muted),
                                )
                                .wrap(),
                            );
                        });
                    });
            });
        });
    });

    draw_json_dialog(app, ui.ctx());
    draw_action_presets_dialog(app, ui.ctx());
    draw_batch_dialog(app, ui.ctx());
}

fn draw_section_file(app: &mut MediaGuiApp, ui: &mut egui::Ui) {
    let palette = app.palette;
    ui.horizontal(|ui| {
        ui.label(RichText::new(app.i18n.tr("wsNavFile")).strong());
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button(app.i18n.tr("refresh")).clicked() {
                app.refresh_editor_browse();
            }
            if !app.editor.browse.parent_dir.is_empty()
                && ui.button(format!("↑ {}", app.i18n.tr("up"))).clicked()
            {
                app.editor.browse.current_dir =
                    std::path::PathBuf::from(&app.editor.browse.parent_dir);
                app.refresh_editor_browse();
            }
        });
    });
    ui.label(
        RichText::new(media::text_path(&app.editor.browse.current_dir))
            .small()
            .color(palette.muted),
    );
    ui.separator();

    egui::ScrollArea::vertical()
        .id_salt("editor_browse_scroll")
        .max_height(240.0)
        .show(ui, |ui| {
            let dirs = app.editor.browse.dirs.clone();
            for dir in dirs {
                if ui.selectable_label(false, format!("📁 {dir}")).clicked() {
                    app.editor.browse.current_dir = app.editor.browse.current_dir.join(dir);
                    app.refresh_editor_browse();
                }
            }
            let files = app.editor.browse.files.clone();
            for file in files {
                let name = config::string(&file, "name");
                let size = file["size"].as_u64().unwrap_or(0);
                let full = media::text_path(&app.editor.browse.current_dir.join(&name));
                let selected = app.editor.input_path == full;
                if ui
                    .selectable_label(selected, format!("{name} ({})", format_bytes(size)))
                    .clicked()
                {
                    app.editor.input_path = full.clone();
                    app.editor.open_path_input = full.clone();
                    app.trigger_probe(full);
                }
            }
        });
}

fn draw_section_video(app: &mut MediaGuiApp, ui: &mut egui::Ui) {
    ui.label(RichText::new(app.i18n.tr("wsNavVideo")).strong());
    ui.horizontal(|ui| {
        ui.label(app.i18n.tr("wsFileFormat"));
        egui::ComboBox::from_id_salt("ws_v_container")
            .selected_text(&app.editor.video_container)
            .show_ui(ui, |ui| {
                for c in ["mp4", "mkv", "mov", "webm"] {
                    ui.selectable_value(&mut app.editor.video_container, c.to_string(), c);
                }
            });
        ui.label(app.i18n.tr("wsCodec"));
        egui::ComboBox::from_id_salt("ws_v_codec")
            .selected_text(&app.editor.video_codec)
            .show_ui(ui, |ui| {
                for c in ["libx264", "libx265", "libsvtav1", "libvpx-vp9", "copy"] {
                    ui.selectable_value(&mut app.editor.video_codec, c.to_string(), c);
                }
            });
    });
    ui.horizontal(|ui| {
        ui.label(app.i18n.tr("wsQuality"));
        ui.add(egui::TextEdit::singleline(&mut app.editor.video_crf).desired_width(70.0));
        ui.label(app.i18n.tr("wsEncodeSpeed"));
        ui.add(egui::TextEdit::singleline(&mut app.editor.video_preset).desired_width(110.0));
    });
    if ui.button("+ Pipeline (transcode)").clicked() {
        let operation = media::operation(
            "transcode",
            json!({
                "container": app.editor.video_container,
                "vcodec": app.editor.video_codec,
                "crf": app.editor.video_crf,
                "preset": app.editor.video_preset,
            }),
        );
        app.editor.operations.push(operation);
    }
}

fn draw_section_audio(app: &mut MediaGuiApp, ui: &mut egui::Ui) {
    ui.label(RichText::new(app.i18n.tr("wsNavAudio")).strong());
    ui.horizontal(|ui| {
        ui.label("Volume:");
        ui.add(egui::TextEdit::singleline(&mut app.editor.audio_volume).desired_width(80.0));
        ui.checkbox(&mut app.editor.audio_normalize, "Loudnorm");
    });
    ui.horizontal(|ui| {
        ui.label("Extra audio:");
        ui.add(egui::TextEdit::singleline(&mut app.editor.audio_extra).desired_width(240.0));
        if ui.button("…").clicked()
            && let Some(file) = rfd::FileDialog::new().pick_file()
        {
            app.editor.audio_extra = media::text_path(&file);
        }
        ui.checkbox(&mut app.editor.audio_shortest, "Shortest");
    });
    ui.horizontal(|ui| {
        if ui.button("+ Audio").clicked() {
            let mut config_obj = json!({
                "normalize": app.editor.audio_normalize,
            });
            if let Ok(volume) = app.editor.audio_volume.trim().parse::<f64>() {
                config_obj["volume"] = json!(volume);
            }
            app.editor
                .operations
                .push(media::operation("audio", config_obj));
        }
        if ui.button("+ Mux").clicked() && !app.editor.audio_extra.trim().is_empty() {
            let operation = media::operation(
                "mux",
                json!({
                    "extra_inputs": [app.editor.audio_extra.trim()],
                    "shortest": app.editor.audio_shortest,
                    "mix_audio": true,
                }),
            );
            app.editor.operations.push(operation);
        }
    });
}

fn draw_section_cut(app: &mut MediaGuiApp, ui: &mut egui::Ui) {
    let palette = app.palette;
    ui.label(RichText::new(app.i18n.tr("wsTrimTitle")).strong());
    ui.horizontal(|ui| {
        ui.label(app.i18n.tr("wsStart"));
        ui.add(egui::TextEdit::singleline(&mut app.editor.cut_start).desired_width(110.0));
        ui.label(app.i18n.tr("wsEnd"));
        ui.add(egui::TextEdit::singleline(&mut app.editor.cut_end).desired_width(110.0));
        ui.checkbox(&mut app.editor.cut_copy, app.i18n.tr("wsFastCut"));
    });
    if ui.button(app.i18n.tr("wsAddTrim")).clicked() {
        let mode = if app.editor.cut_copy {
            "copy"
        } else {
            "accurate"
        };
        app.editor.operations.push(media::operation(
            "trim",
            json!({
                "start": app.editor.cut_start.trim(),
                "end": app.editor.cut_end.trim(),
                "mode": mode,
            }),
        ));
    }

    ui.separator();
    ui.label(RichText::new(app.i18n.tr("wsAspectTitle")).strong());
    ui.horizontal(|ui| {
        ui.label(app.i18n.tr("wsRatio"));
        egui::ComboBox::from_id_salt("ws_ratio_combo")
            .selected_text(&app.editor.aspect_ratio)
            .show_ui(ui, |ui| {
                for r in ["16:9", "9:16", "1:1", "4:5", "4:3", "21:9"] {
                    ui.selectable_value(&mut app.editor.aspect_ratio, r.to_string(), r);
                }
            });
        ui.label(app.i18n.tr("wsFitMode"));
        egui::ComboBox::from_id_salt("ws_fit_combo")
            .selected_text(&app.editor.aspect_mode)
            .show_ui(ui, |ui| {
                for m in ["pad", "crop", "stretch"] {
                    ui.selectable_value(&mut app.editor.aspect_mode, m.to_string(), m);
                }
            });
        ui.label(app.i18n.tr("wsResolution"));
        egui::ComboBox::from_id_salt("ws_res_combo")
            .selected_text(&app.editor.aspect_resolution)
            .show_ui(ui, |ui| {
                for r in ["720p", "1080p", "4k"] {
                    ui.selectable_value(&mut app.editor.aspect_resolution, r.to_string(), r);
                }
            });
    });
    if ui.button(app.i18n.tr("wsApplyAspect")).clicked() {
        let mut parts = app.editor.aspect_ratio.split(':');
        let ratio_w = parts
            .next()
            .and_then(|v| v.parse::<i64>().ok())
            .unwrap_or(16);
        let ratio_h = parts
            .next()
            .and_then(|v| v.parse::<i64>().ok())
            .unwrap_or(9);
        app.editor.operations.push(media::operation(
            "aspect",
            json!({
                "ratio_w": ratio_w,
                "ratio_h": ratio_h,
                "mode": app.editor.aspect_mode,
                "size_preset": app.editor.aspect_resolution,
            }),
        ));
    }

    ui.separator();
    egui::CollapsingHeader::new(app.i18n.tr("waveformTitle")).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(app.i18n.tr("waveformStart"));
            ui.add(egui::TextEdit::singleline(&mut app.editor.waveform_start).desired_width(80.0));
            if ui.button(app.i18n.tr("showWaveform")).clicked()
                && !app.editor.input_path.trim().is_empty()
            {
                let start = app
                    .editor
                    .waveform_start
                    .trim()
                    .parse::<f64>()
                    .unwrap_or(0.0)
                    .max(0.0);
                let input = app.editor.input_path.trim().to_string();
                let cfg = app.config.clone();
                let tx = app.bg_tx.clone();
                app.runtime.spawn_blocking(move || {
                    let result = media::waveform(&input, start, 80, &cfg)
                        .map(|v| serde_json::to_value(v).unwrap_or(Value::Null))
                        .map_err(|error| format!("{error:#}"));
                    let _ = tx.send(BgMessage::WaveformResult(result));
                });
            }
        });
        if !app.editor.waveform_peaks.is_empty() {
            let (rect, _resp) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 54.0), egui::Sense::hover());
            let painter = ui.painter();
            painter.rect_filled(rect, 4.0, palette.input);
            let count = app.editor.waveform_peaks.len();
            let bar_width = (rect.width() / count as f32).max(1.0);
            for (index, peak) in app.editor.waveform_peaks.iter().enumerate() {
                let normalized = peak.clamp(0.0, 1.0);
                let bar_height = (rect.height() - 6.0) * normalized.max(0.04);
                let x = rect.left() + index as f32 * bar_width;
                let bar = egui::Rect::from_center_size(
                    egui::pos2(x + bar_width * 0.5, rect.center().y),
                    Vec2::new((bar_width - 1.0).max(1.0), bar_height),
                );
                painter.rect_filled(bar, 1.0, palette.accent);
            }
        }
    });
}

fn draw_section_filter(app: &mut MediaGuiApp, ui: &mut egui::Ui) {
    ui.label(RichText::new(app.i18n.tr("wsNavFilter")).strong());
    ui.horizontal(|ui| {
        ui.label("vf:");
        ui.add(
            egui::TextEdit::singleline(&mut app.editor.filter_vf)
                .desired_width(260.0)
                .hint_text("hflip"),
        );
    });
    ui.horizontal(|ui| {
        ui.label("af:");
        ui.add(
            egui::TextEdit::singleline(&mut app.editor.filter_af)
                .desired_width(260.0)
                .hint_text("volume=0.8"),
        );
    });
    if ui.button("+ Filter").clicked() {
        app.editor.operations.push(media::operation(
            "filter",
            json!({
                "vf": app.editor.filter_vf.trim(),
                "af": app.editor.filter_af.trim(),
            }),
        ));
    }
}

fn draw_section_subs(app: &mut MediaGuiApp, ui: &mut egui::Ui) {
    ui.label(RichText::new(app.i18n.tr("wsNavSubs")).strong());
    ui.horizontal(|ui| {
        ui.label("Mode:");
        egui::ComboBox::from_id_salt("ws_subs_mode")
            .selected_text(&app.editor.subs_mode)
            .show_ui(ui, |ui| {
                for m in ["burn", "embed", "extract"] {
                    ui.selectable_value(&mut app.editor.subs_mode, m.to_string(), m);
                }
            });
    });
    ui.horizontal(|ui| {
        ui.label("File:");
        ui.add(
            egui::TextEdit::singleline(&mut app.editor.subs_file)
                .desired_width(260.0)
                .hint_text("/path/to/subs.srt"),
        );
        if ui.button("…").clicked()
            && let Some(file) = rfd::FileDialog::new().pick_file()
        {
            app.editor.subs_file = media::text_path(&file);
        }
    });
    if ui.button("+ Subtitle").clicked() {
        app.editor.operations.push(media::operation(
            "subtitle",
            json!({
                "mode": app.editor.subs_mode,
                "input": app.editor.subs_file.trim(),
            }),
        ));
    }
}

fn draw_section_meta(app: &mut MediaGuiApp, ui: &mut egui::Ui) {
    ui.label(RichText::new(app.i18n.tr("wsNavMeta")).strong());
    ui.horizontal(|ui| {
        ui.label("Title:");
        ui.add(egui::TextEdit::singleline(&mut app.editor.meta_title).desired_width(260.0));
    });
    ui.horizontal(|ui| {
        ui.label("Artist:");
        ui.add(egui::TextEdit::singleline(&mut app.editor.meta_artist).desired_width(260.0));
    });
    if ui.button("+ Metadata").clicked() {
        app.editor.operations.push(media::operation(
            "metadata",
            json!({
                "title": app.editor.meta_title.trim(),
                "artist": app.editor.meta_artist.trim(),
            }),
        ));
    }
}

fn draw_section_inspector(app: &mut MediaGuiApp, ui: &mut egui::Ui) {
    let palette = app.palette;
    ui.label(RichText::new(app.i18n.tr("wsNavInspector")).strong());
    let text = format_inspector_text(app);
    egui::ScrollArea::vertical()
        .id_salt("inspector_full_scroll")
        .max_height(320.0)
        .show(ui, |ui| {
            palette.recessed_frame().show(ui, |ui| {
                ui.add(
                    egui::Label::new(
                        RichText::new(text)
                            .monospace()
                            .size(11.0)
                            .color(palette.muted),
                    )
                    .wrap(),
                );
            });
        });
}

fn format_inspector_text(app: &MediaGuiApp) -> String {
    if !app.editor.probe_error.is_empty() {
        return app.editor.probe_error.clone();
    }
    let Some(data) = &app.editor.probe_data else {
        return "No file selected".to_string();
    };
    match app.editor.inspector_tab {
        InspectorTab::Raw => {
            serde_json::to_string_pretty(data).unwrap_or_else(|_| data.to_string())
        }
        InspectorTab::Format => {
            let format = &data["format"];
            serde_json::to_string_pretty(format).unwrap_or_else(|_| format.to_string())
        }
        InspectorTab::Streams => {
            let mut lines = Vec::new();
            if let Some(streams) = data["streams"].as_array() {
                for stream in streams {
                    let index = stream["index"].as_i64().unwrap_or(0);
                    let codec_type = config::string(stream, "codec_type");
                    let codec_name = config::string(stream, "codec_name");
                    let extra = if codec_type == "video" {
                        format!(
                            "{}x{}",
                            stream["width"].as_i64().unwrap_or(0),
                            stream["height"].as_i64().unwrap_or(0)
                        )
                    } else if codec_type == "audio" {
                        format!("{} Hz", config::string(stream, "sample_rate"))
                    } else {
                        String::new()
                    };
                    lines.push(format!("#{index} {codec_type}: {codec_name} {extra}"));
                }
            }
            if lines.is_empty() {
                "No streams".to_string()
            } else {
                lines.join("\n")
            }
        }
    }
}

fn generate_preview(app: &mut MediaGuiApp) {
    let mut pipeline = app.editor.build_pipeline();
    if pipeline.inputs.is_empty() {
        app.toast("Select an input file first", true);
        return;
    }
    pipeline.output.path = media::text_path(
        &std::env::temp_dir().join(format!("mediacli_preview_{}.mp4", media::timestamp())),
    );
    pipeline.output.target_megabytes = 0.0;
    pipeline.output.two_pass = false;

    let cfg = app.config.clone();
    let tx = app.bg_tx.clone();
    app.editor.preview_busy = true;
    app.runtime.spawn_blocking(move || {
        let result = (|| -> anyhow::Result<String> {
            let mut plan = media::build(&pipeline, &cfg)?;
            let Some(command) = plan.commands.last_mut() else {
                anyhow::bail!("no preview command");
            };
            let output = command.pop().unwrap_or_default();
            command.extend([
                "-t".into(),
                "5".into(),
                "-c:v".into(),
                "libx264".into(),
                "-c:a".into(),
                "aac".into(),
                "-pix_fmt".into(),
                "yuv420p".into(),
                "-movflags".into(),
                "+faststart".into(),
                output,
            ]);
            for cmd in &plan.commands {
                media::capture(cmd, std::time::Duration::from_secs(30))?;
            }
            Ok(plan.target)
        })()
        .map_err(|error| format!("{error:#}"));
        let _ = tx.send(BgMessage::PreviewReady(result));
    });
}

fn draw_json_dialog(app: &mut MediaGuiApp, context: &egui::Context) {
    if !app.editor.json_dialog_open {
        return;
    }
    let palette = app.palette;
    let mut open = true;
    egui::Window::new(app.i18n.tr("projectActions"))
        .open(&mut open)
        .collapsible(false)
        .resizable(true)
        .default_width(560.0)
        .show(context, |ui| {
            ui.add(
                egui::TextEdit::multiline(&mut app.editor.json_dialog_text)
                    .desired_rows(12)
                    .desired_width(ui.available_width())
                    .code_editor(),
            );
            if !app.editor.json_dialog_error.is_empty() {
                ui.label(RichText::new(&app.editor.json_dialog_error).color(palette.danger));
            }
            if theme::primary_button(ui, &palette, app.i18n.tr("save")).clicked() {
                match serde_json::from_str::<Vec<media::Operation>>(&app.editor.json_dialog_text) {
                    Ok(ops) => {
                        app.editor.operations = ops;
                        app.editor.json_dialog_open = false;
                        app.editor.json_dialog_error.clear();
                    }
                    Err(error) => {
                        app.editor.json_dialog_error = error.to_string();
                    }
                }
            }
        });
    if !open {
        app.editor.json_dialog_open = false;
    }
}

fn draw_action_presets_dialog(app: &mut MediaGuiApp, context: &egui::Context) {
    if !app.editor.action_presets_open {
        return;
    }
    let palette = app.palette;
    let mut open = true;
    egui::Window::new(app.i18n.tr("actionPresets"))
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .default_width(420.0)
        .show(context, |ui| {
            let count = app.editor.action_presets.len();
            if count > 0 {
                if app.editor.action_preset_selected >= count {
                    app.editor.action_preset_selected = 0;
                }
                let selected_name = config::string(
                    &app.editor.action_presets[app.editor.action_preset_selected],
                    "name",
                );
                ui.horizontal(|ui| {
                    egui::ComboBox::from_id_salt("action_preset_combo")
                        .selected_text(selected_name)
                        .show_ui(ui, |ui| {
                            for (index, item) in app.editor.action_presets.iter().enumerate() {
                                ui.selectable_value(
                                    &mut app.editor.action_preset_selected,
                                    index,
                                    config::string(item, "name"),
                                );
                            }
                        });
                    if ui.button(app.i18n.tr("applyPreset")).clicked() {
                        let ops_val = app.editor.action_presets[app.editor.action_preset_selected]
                            ["operations"]
                            .clone();
                        if let Ok(ops) = serde_json::from_value::<Vec<media::Operation>>(ops_val) {
                            app.editor.operations = ops;
                            app.editor.action_presets_open = false;
                        }
                    }
                });
            }
            ui.separator();
            ui.horizontal(|ui| {
                ui.label(app.i18n.tr("actionPresetName"));
                ui.add(
                    egui::TextEdit::singleline(&mut app.editor.action_preset_name)
                        .desired_width(200.0),
                );
            });
            if theme::primary_button(ui, &palette, app.i18n.tr("saveNewPreset")).clicked() {
                let name = app.editor.action_preset_name.trim().to_string();
                if !name.is_empty() {
                    let record = json!({
                        "id": format!("mp_{}", media::timestamp()),
                        "name": name,
                        "operations": app.editor.operations,
                        "created_at": crate::queue::now(),
                    });
                    let _ = storage::update_json(
                        &config::directory().join("media_presets.json"),
                        json!([]),
                        |presets| {
                            if let Some(arr) = presets.as_array_mut() {
                                arr.push(record);
                            }
                            Ok(())
                        },
                    );
                    app.editor.action_preset_name.clear();
                    app.refresh_action_presets();
                }
            }
        });
    if !open {
        app.editor.action_presets_open = false;
    }
}

fn draw_batch_dialog(app: &mut MediaGuiApp, context: &egui::Context) {
    if !app.editor.batch_open {
        return;
    }
    let palette = app.palette;
    let mut open = true;
    egui::Window::new(app.i18n.tr("batchTitle"))
        .open(&mut open)
        .collapsible(false)
        .resizable(true)
        .default_width(560.0)
        .show(context, |ui| {
            ui.label(
                RichText::new(app.i18n.tr("batchHint"))
                    .small()
                    .color(palette.muted),
            );
            if ui.button(app.i18n.tr("openMedia")).clicked()
                && let Some(files) = rfd::FileDialog::new().pick_files()
            {
                for file in files {
                    if !app.editor.batch_files.is_empty() {
                        app.editor.batch_files.push('\n');
                    }
                    app.editor.batch_files.push_str(&media::text_path(&file));
                }
            }
            ui.add(
                egui::TextEdit::multiline(&mut app.editor.batch_files)
                    .desired_rows(4)
                    .desired_width(ui.available_width()),
            );
            ui.horizontal(|ui| {
                ui.label(app.i18n.tr("batchDestination"));
                ui.add(egui::TextEdit::singleline(&mut app.editor.batch_dir).desired_width(260.0));
                if ui.button(app.i18n.tr("chooseFolder")).clicked()
                    && let Some(folder) = rfd::FileDialog::new().pick_folder()
                {
                    app.editor.batch_dir = media::text_path(&folder);
                }
            });
            ui.horizontal(|ui| {
                ui.label(app.i18n.tr("batchTemplate"));
                ui.add(
                    egui::TextEdit::singleline(&mut app.editor.batch_template).desired_width(260.0),
                );
            });
            ui.checkbox(
                &mut app.editor.batch_skip_invalid,
                app.i18n.tr("skipInvalid"),
            );

            if !app.editor.batch_report.is_empty() {
                palette.recessed_frame().show(ui, |ui| {
                    ui.label(
                        RichText::new(&app.editor.batch_report)
                            .monospace()
                            .size(11.0),
                    );
                });
            }

            ui.horizontal(|ui| {
                let run_check = ui.button(app.i18n.tr("checkBatch")).clicked();
                let run_export =
                    theme::primary_button(ui, &palette, app.i18n.tr("wsExport")).clicked();
                if run_check || run_export {
                    let inputs: Vec<String> = app
                        .editor
                        .batch_files
                        .lines()
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(str::to_string)
                        .collect();
                    let pipeline = app.editor.build_pipeline();
                    match crate::cli::batch_report(
                        &inputs,
                        &pipeline,
                        &app.editor.batch_dir,
                        &app.editor.batch_template,
                        &app.config,
                    ) {
                        Ok((report, plans)) => {
                            let valid = report["valid_count"].as_u64().unwrap_or(0);
                            let invalid = report["invalid_count"].as_u64().unwrap_or(0);
                            app.editor.batch_report = format!("Valid: {valid}, Invalid: {invalid}");
                            if run_export && (invalid == 0 || app.editor.batch_skip_invalid) {
                                let group = format!("batch_{}", media::timestamp());
                                let mut queued = 0usize;
                                for (src, plan) in inputs.iter().zip(plans) {
                                    if app.queue.enqueue(plan, "Batch", src, &group).is_ok() {
                                        queued += 1;
                                    }
                                }
                                app.toast(format!("Batch queued: {queued}"), false);
                                app.editor.batch_open = false;
                            }
                        }
                        Err(error) => {
                            app.editor.batch_report = format!("Error: {error:#}");
                        }
                    }
                }
            });
        });
    if !open {
        app.editor.batch_open = false;
    }
}
