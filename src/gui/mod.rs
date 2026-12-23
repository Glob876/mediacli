mod i18n;
mod state;
mod theme;
mod views_editor;
mod views_home;
mod views_settings;

use crate::{
    config,
    gui::state::{MediaGuiApp, View},
    queue::Queue,
};
use anyhow::{Context, Result};
use eframe::egui::{self, RichText, Stroke, Vec2};
use std::time::{Duration, Instant};

pub fn run() -> Result<()> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .context("create async runtime for GUI")?;

    let cfg = config::load()?;
    let max_jobs = config::number(&cfg, "bg_queue_max", 3.0) as usize;
    let queue_path = config::directory().join("gui_queue.json");
    let queue = {
        let _guard = runtime.enter();
        Queue::new(max_jobs, Some(queue_path))?
    };

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("MediaGUI 2.0")
            .with_inner_size([1180.0, 760.0])
            .with_min_inner_size([840.0, 560.0]),
        ..Default::default()
    };

    let shutdown_queue = queue.clone();
    let app_result = eframe::run_native(
        "MediaGUI 2.0",
        options,
        Box::new(move |cc| Ok(Box::new(MediaGuiApp::new(runtime, queue, cfg, cc)))),
    );

    let shutdown_rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build();
    if let Ok(rt) = shutdown_rt {
        rt.block_on(shutdown_queue.shutdown());
    }

    app_result.map_err(|error| anyhow::anyhow!("egui error: {error}"))
}

impl eframe::App for MediaGuiApp {
    fn update(&mut self, context: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_background(context);
        handle_shortcuts(self, context);

        // Keep refreshing while there are active tasks so progress stays live.
        let has_active_tasks = self.queue.list().iter().any(|task| task.active());
        if has_active_tasks || self.ytdlp_updating || self.editor.preview_busy {
            context.request_repaint_after(Duration::from_millis(200));
        }

        let now = Instant::now();
        self.toasts.retain(|toast| toast.expires_at > now);

        let palette = self.palette;

        // Left navigation sidebar
        egui::SidePanel::left("mediagui_sidebar")
            .resizable(false)
            .exact_width(196.0)
            .frame(
                egui::Frame::NONE
                    .fill(palette.panel)
                    .stroke(Stroke::new(1.0_f32, palette.border))
                    .inner_margin(egui::Margin::same(10)),
            )
            .show(context, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("▣")
                            .size(16.0)
                            .color(palette.accent),
                    );
                    ui.label(
                        RichText::new("MediaGUI")
                            .size(15.0)
                            .strong()
                            .color(palette.foreground),
                    );
                    ui.label(
                        RichText::new("2.0")
                            .small()
                            .color(palette.muted),
                    );
                });
                ui.add_space(12.0);

                let nav_items = [
                    (View::Home, self.i18n.tr("slotsTitle").to_string()),
                    (View::Queue, self.i18n.tr("taskQueue").to_string()),
                    (View::Library, self.i18n.tr("libraryTitle").to_string()),
                    (View::Workspace, self.i18n.tr("editorTitle").to_string()),
                    (View::Convert, self.i18n.tr("convertTitle").to_string()),
                    (View::Presets, self.i18n.tr("presetsTitle").to_string()),
                ];
                for (target, label) in nav_items {
                    if nav_button(ui, &palette, &label, self.view == target).clicked() {
                        self.view = target;
                        if target == View::Library {
                            self.refresh_library();
                        } else if target == View::Convert {
                            self.refresh_convert_browse();
                        } else if target == View::Workspace {
                            self.refresh_editor_browse();
                        }
                    }
                }

                if nav_button(ui, &palette, self.i18n.tr("historyNav"), self.history_open).clicked()
                {
                    self.refresh_history();
                    self.history_open = !self.history_open;
                }

                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    if nav_button(
                        ui,
                        &palette,
                        self.i18n.tr("settingsTitle"),
                        self.view == View::Settings,
                    )
                    .clicked()
                    {
                        self.settings_draft = self.config.clone();
                        self.view = View::Settings;
                    }
                    if nav_button(
                        ui,
                        &palette,
                        self.i18n.tr("systemTitle"),
                        self.view == View::Doctor,
                    )
                    .clicked()
                    {
                        self.view = View::Doctor;
                        self.check_dependencies();
                    }
                });
            });

        // Main content area
        egui::CentralPanel::default()
            .frame(
                egui::Frame::NONE
                    .fill(palette.background)
                    .inner_margin(egui::Margin::same(16)),
            )
            .show(context, |ui| {
                // Header
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(self.i18n.tr(self.view.title_key()))
                            .size(21.0)
                            .strong()
                            .color(palette.foreground),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let cmd_text = format!("{}  Shift+P", self.i18n.tr("paletteTitle"));
                        if ui.button(cmd_text).clicked() {
                            self.palette_open = !self.palette_open;
                            self.palette_query.clear();
                        }
                    });
                });
                ui.add_space(10.0);

                egui::ScrollArea::vertical()
                    .id_salt("main_view_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| match self.view {
                        View::Home => views_home::draw_home(self, ui),
                        View::Queue => views_home::draw_queue(self, ui),
                        View::Library => views_home::draw_library(self, ui),
                        View::Workspace => views_editor::draw_workspace(self, ui),
                        View::Convert => views_home::draw_convert(self, ui),
                        View::Presets => views_settings::draw_presets(self, ui),
                        View::Doctor => views_settings::draw_doctor(self, ui),
                        View::Settings => views_settings::draw_settings(self, ui, context),
                    });
            });

        // Modal windows & drawers
        views_settings::draw_history_window(self, context);
        views_settings::draw_command_palette(self, context);
        views_settings::draw_log_dialog(self, context);

        // Toasts (bottom-right)
        if !self.toasts.is_empty() {
            egui::Area::new(egui::Id::new("mediagui_toasts"))
                .anchor(egui::Align2::RIGHT_BOTTOM, Vec2::new(-16.0, -16.0))
                .show(context, |ui| {
                    for toast in &self.toasts {
                        let border_color = if toast.is_error {
                            palette.danger
                        } else {
                            palette.accent
                        };
                        egui::Frame::NONE
                            .fill(palette.panel_elevated)
                            .stroke(Stroke::new(1.0_f32, border_color))
                            .corner_radius(palette.surface_radius())
                            .inner_margin(egui::Margin::symmetric(12, 8))
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new(&toast.message).color(if toast.is_error {
                                        palette.danger
                                    } else {
                                        palette.foreground
                                    }),
                                );
                            });
                        ui.add_space(4.0);
                    }
                });
        }
    }
}

fn nav_button(
    ui: &mut egui::Ui,
    palette: &theme::Palette,
    label: &str,
    active: bool,
) -> egui::Response {
    let fill = if active {
        palette.accent_dim
    } else {
        egui::Color32::TRANSPARENT
    };
    let stroke = if active {
        Stroke::new(1.0_f32, palette.accent)
    } else {
        Stroke::NONE
    };
    let text_color = if active {
        palette.foreground
    } else {
        palette.muted
    };
    let button = egui::Button::new(RichText::new(label).color(text_color))
        .fill(fill)
        .stroke(stroke)
        .corner_radius(palette.control_radius())
        .min_size(Vec2::new(ui.available_width(), 30.0));
    ui.add(button)
}

fn handle_shortcuts(app: &mut MediaGuiApp, context: &egui::Context) {
    let mut open_palette = false;
    let mut open_history = false;
    let mut close_modals = false;

    context.input(|input| {
        if input.modifiers.shift && input.key_pressed(egui::Key::P) {
            open_palette = true;
        }
        if (input.modifiers.ctrl || input.modifiers.command) && input.key_pressed(egui::Key::P) {
            open_palette = true;
        }
        if input.modifiers.shift && input.key_pressed(egui::Key::H) {
            open_history = true;
        }
        if input.key_pressed(egui::Key::Escape) {
            close_modals = true;
        }
    });

    if open_palette && !context.wants_keyboard_input() {
        app.palette_open = !app.palette_open;
        app.palette_query.clear();
    }
    if open_history && !context.wants_keyboard_input() {
        app.refresh_history();
        app.history_open = !app.history_open;
    }
    if close_modals {
        app.palette_open = false;
        app.history_open = false;
        app.log_dialog_task_id = None;
        app.preset_editor.open = false;
        app.editor.json_dialog_open = false;
        app.editor.action_presets_open = false;
        app.editor.batch_open = false;
    }
}
