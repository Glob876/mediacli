mod i18n;
mod icons;
mod state;
mod theme;
mod views_editor;
mod views_home;
mod views_settings;

use crate::{
    config,
    gui::{
        icons::Icon,
        state::{MediaGuiApp, View},
    },
    queue::Queue,
};
use anyhow::{Context, Result};
use eframe::egui::{self, Color32, RichText, Stroke, Vec2};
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
            .with_title("MediaGUI 2.1")
            .with_inner_size([1180.0, 760.0])
            .with_min_inner_size([840.0, 560.0]),
        ..Default::default()
    };

    let shutdown_queue = queue.clone();
    let app_result = eframe::run_native(
        "MediaGUI 2.1",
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

        // Smooth sidebar collapse animation.
        let target_sidebar_width = if self.sidebar_collapsed { 60.0 } else { 208.0 };
        let sidebar_width = context.animate_value_with_time(
            egui::Id::new("mediagui_sidebar_width"),
            target_sidebar_width,
            0.22,
        );
        let icon_only = sidebar_width < 118.0;

        // Smooth view transition animation (fade + slight vertical slide).
        let transition_duration = 0.22_f32;
        let elapsed = self.view_anim_start.elapsed().as_secs_f32();
        let raw_t = (elapsed / transition_duration).clamp(0.0, 1.0);
        let eased_t = 1.0 - (1.0 - raw_t).powi(3);
        if raw_t < 1.0 {
            context.request_repaint();
        }

        // Left navigation sidebar
        egui::SidePanel::left("mediagui_sidebar")
            .resizable(false)
            .exact_width(sidebar_width)
            .frame(
                egui::Frame::NONE
                    .fill(palette.panel)
                    .stroke(Stroke::new(1.0_f32, palette.border))
                    .inner_margin(egui::Margin::symmetric(10, 12)),
            )
            .show(context, |ui| {
                // Brand header (no square badge) + collapse button
                ui.horizontal(|ui| {
                    if !icon_only {
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new("MediaGUI")
                                .size(15.5)
                                .strong()
                                .color(palette.foreground),
                        );
                        ui.label(RichText::new("2.1").small().color(palette.muted));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if icons::button(
                                ui,
                                Icon::PanelLeftClose,
                                Vec2::splat(28.0),
                                Color32::TRANSPARENT,
                                Stroke::NONE,
                                palette.muted,
                                palette.control_radius(),
                            )
                            .on_hover_text("Collapse menu")
                            .clicked()
                            {
                                self.sidebar_collapsed = true;
                            }
                        });
                    } else {
                        ui.vertical_centered(|ui| {
                            if icons::button(
                                ui,
                                Icon::PanelLeftOpen,
                                Vec2::splat(34.0),
                                Color32::TRANSPARENT,
                                Stroke::NONE,
                                palette.muted,
                                palette.control_radius(),
                            )
                            .on_hover_text("Expand menu")
                            .clicked()
                            {
                                self.sidebar_collapsed = false;
                            }
                        });
                    }
                });

                ui.add_space(14.0);

                let nav_items = [
                    (
                        View::Home,
                        Icon::Download,
                        self.i18n.tr("slotsTitle").to_string(),
                    ),
                    (
                        View::Queue,
                        Icon::Activity,
                        self.i18n.tr("taskQueue").to_string(),
                    ),
                    (
                        View::Library,
                        Icon::Film,
                        self.i18n.tr("libraryTitle").to_string(),
                    ),
                    (
                        View::Workspace,
                        Icon::Scissors,
                        self.i18n.tr("editorTitle").to_string(),
                    ),
                    (
                        View::Convert,
                        Icon::ArrowLeftRight,
                        self.i18n.tr("convertTitle").to_string(),
                    ),
                    (
                        View::Presets,
                        Icon::Layers,
                        self.i18n.tr("presetsTitle").to_string(),
                    ),
                ];

                let row_width = ui.available_width();
                for (target, icon, label) in nav_items {
                    if sidebar_nav_button(
                        ui,
                        &palette,
                        icon,
                        &label,
                        row_width,
                        self.view == target,
                        icon_only,
                    )
                    .clicked()
                    {
                        self.switch_view(target);
                    }
                    ui.add_space(2.0);
                }

                ui.add_space(2.0);
                let history_label = self.i18n.tr("historyNav").to_string();
                if sidebar_nav_button(
                    ui,
                    &palette,
                    Icon::Clock,
                    &history_label,
                    row_width,
                    self.history_open,
                    icon_only,
                )
                .clicked()
                {
                    self.refresh_history();
                    self.history_open = !self.history_open;
                }

                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    let settings_label = self.i18n.tr("settingsTitle").to_string();
                    if sidebar_nav_button(
                        ui,
                        &palette,
                        Icon::Settings,
                        &settings_label,
                        row_width,
                        self.view == View::Settings,
                        icon_only,
                    )
                    .clicked()
                    {
                        self.switch_view(View::Settings);
                    }
                    ui.add_space(2.0);
                    let doctor_label = self.i18n.tr("systemTitle").to_string();
                    if sidebar_nav_button(
                        ui,
                        &palette,
                        Icon::Cpu,
                        &doctor_label,
                        row_width,
                        self.view == View::Doctor,
                        icon_only,
                    )
                    .clicked()
                    {
                        self.switch_view(View::Doctor);
                    }
                });
            });

        // Main content area
        egui::CentralPanel::default()
            .frame(
                egui::Frame::NONE
                    .fill(palette.background)
                    .inner_margin(egui::Margin::symmetric(22, 16)),
            )
            .show(context, |ui| {
                // Header aligned to exact full width
                ui.horizontal(|ui| {
                    ui.set_min_height(32.0);
                    let title_icon = view_icon(self.view);
                    icons::inline(ui, title_icon, 19.0, palette.accent);
                    ui.add_space(2.0);
                    ui.label(
                        RichText::new(self.i18n.tr(self.view.title_key()))
                            .size(21.0)
                            .strong()
                            .color(palette.foreground),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let cmd_label = format!("{}  Shift+P", self.i18n.tr("paletteTitle"));
                        if icons::action_button(
                            ui,
                            Icon::Search,
                            &cmd_label,
                            30.0,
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
                            self.palette_open = !self.palette_open;
                            self.palette_query.clear();
                        }
                    });
                });

                ui.add_space(12.0);

                // Animated transition container (slight vertical slide + opacity fade)
                let slide_offset = (1.0 - eased_t) * 10.0;
                ui.add_space(slide_offset);
                ui.multiply_opacity(eased_t);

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
                                ui.label(RichText::new(&toast.message).color(if toast.is_error {
                                    palette.danger
                                } else {
                                    palette.foreground
                                }));
                            });
                        ui.add_space(4.0);
                    }
                });
        }
    }
}

fn view_icon(view: View) -> Icon {
    match view {
        View::Home => Icon::Download,
        View::Queue => Icon::Activity,
        View::Library => Icon::Film,
        View::Workspace => Icon::Scissors,
        View::Convert => Icon::ArrowLeftRight,
        View::Presets => Icon::Layers,
        View::Doctor => Icon::Cpu,
        View::Settings => Icon::Settings,
    }
}

fn sidebar_nav_button(
    ui: &mut egui::Ui,
    palette: &theme::Palette,
    icon: Icon,
    label: &str,
    width: f32,
    active: bool,
    icon_only: bool,
) -> egui::Response {
    let fill = if active {
        palette.accent_soft_bg()
    } else {
        Color32::TRANSPARENT
    };
    let hover_fill = if active {
        palette.accent_soft_bg()
    } else {
        palette.panel_elevated
    };
    let stroke = if active {
        Stroke::new(1.0_f32, palette.accent)
    } else {
        Stroke::NONE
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
    icons::icon_label_button(
        ui,
        icon,
        label,
        34.0,
        width,
        fill,
        hover_fill,
        stroke,
        icon_color,
        text_color,
        palette.control_radius(),
        icon_only,
    )
}

fn handle_shortcuts(app: &mut MediaGuiApp, context: &egui::Context) {
    let mut open_palette = false;
    let mut open_history = false;
    let mut toggle_sidebar = false;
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
        if (input.modifiers.ctrl || input.modifiers.command) && input.key_pressed(egui::Key::B) {
            toggle_sidebar = true;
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
    if toggle_sidebar && !context.wants_keyboard_input() {
        app.sidebar_collapsed = !app.sidebar_collapsed;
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
