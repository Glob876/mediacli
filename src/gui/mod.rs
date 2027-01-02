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
        state::{MediaGuiApp, SettingsTab, View},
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
            .with_title("MediaGUI 2.1.1")
            .with_inner_size([1180.0, 760.0])
            .with_min_inner_size([840.0, 560.0]),
        ..Default::default()
    };

    let shutdown_queue = queue.clone();
    let app_result = eframe::run_native(
        "MediaGUI 2.1.1",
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
                        ui.label(RichText::new("2.1.1").small().color(palette.muted));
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

                let in_settings = self.view == View::Settings;
                let raw_menu_t = context.animate_bool_with_time(
                    egui::Id::new("mediagui_settings_menu"),
                    in_settings,
                    0.28,
                );
                let menu_t = ease_in_out_cubic(raw_menu_t);

                let rest_rect = ui.available_rect_before_wrap();
                let row_width = rest_rect.width().max(1.0);
                let footer_height = 34.0;
                let footer_gap = 6.0;
                let footer_top = (rest_rect.bottom() - footer_height).max(rest_rect.top());
                let footer_rect = egui::Rect::from_min_max(
                    egui::Pos2::new(rest_rect.left(), footer_top),
                    rest_rect.max,
                );
                let body_bottom = (footer_top - footer_gap).max(rest_rect.top());
                let body_rect = egui::Rect::from_min_max(
                    rest_rect.min,
                    egui::Pos2::new(rest_rect.right(), body_bottom),
                );
                let panel_clip = ui.clip_rect();
                let body_clip_rect = egui::Rect::from_min_max(
                    egui::Pos2::new(
                        panel_clip.left(),
                        (body_rect.top() - 2.0).max(panel_clip.top()),
                    ),
                    egui::Pos2::new(
                        panel_clip.right(),
                        (body_rect.bottom() + 2.0).min(panel_clip.bottom()),
                    ),
                );
                let slide_dist = sidebar_width + 12.0;

                // Main navigation menu (slides out to the left when entering Settings)
                if menu_t < 0.999 {
                    let main_opacity = (1.0 - menu_t).clamp(0.0, 1.0);
                    let main_rect = body_rect.translate(Vec2::new(-menu_t * slide_dist, 0.0));
                    let main_active_view = if in_settings {
                        self.prev_view
                    } else {
                        self.view
                    };
                    let mut main_ui = ui.new_child(
                        egui::UiBuilder::new()
                            .max_rect(main_rect)
                            .layout(egui::Layout::top_down(egui::Align::LEFT)),
                    );
                    main_ui.set_clip_rect(body_clip_rect);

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
                        (
                            View::History,
                            Icon::Clock,
                            self.i18n.tr("historyNav").to_string(),
                        ),
                    ];

                    let hover_shapes_idx = main_ui.painter().add(egui::Shape::Noop);
                    let indicator_idx = main_ui.painter().add(egui::Shape::Noop);
                    let mut hover_shapes: Vec<egui::Shape> = Vec::new();
                    let mut view_rects: Vec<(View, egui::Rect)> = Vec::with_capacity(8);

                    for (target, icon, label) in nav_items {
                        let (rect, response) = sidebar_nav_button(
                            &mut main_ui,
                            &palette,
                            egui::Id::new(("sidebar_nav", target as u8)),
                            icon,
                            &label,
                            target.shortcut_label(),
                            row_width,
                            main_active_view == target,
                            icon_only,
                            false,
                            !in_settings,
                            main_opacity,
                            &mut hover_shapes,
                        );
                        view_rects.push((target, rect));
                        if response.clicked() {
                            self.switch_view(target);
                            context.request_repaint();
                        }
                        main_ui.add_space(2.0);
                    }

                    main_ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                        let doctor_label = self.i18n.tr("systemTitle").to_string();
                        let (doctor_rect, doctor_response) = sidebar_nav_button(
                            ui,
                            &palette,
                            egui::Id::new(("sidebar_nav", View::Doctor as u8)),
                            Icon::Cpu,
                            &doctor_label,
                            View::Doctor.shortcut_label(),
                            row_width,
                            main_active_view == View::Doctor,
                            icon_only,
                            false,
                            !in_settings,
                            main_opacity,
                            &mut hover_shapes,
                        );
                        view_rects.push((View::Doctor, doctor_rect));
                        if doctor_response.clicked() {
                            self.switch_view(View::Doctor);
                            context.request_repaint();
                        }
                    });

                    if !hover_shapes.is_empty() {
                        main_ui
                            .painter()
                            .set(hover_shapes_idx, egui::Shape::Vec(hover_shapes));
                    }

                    let current_main_view = if self.view == View::Settings {
                        self.prev_view
                    } else {
                        self.view
                    };
                    if let Some(target_rect) = view_rects
                        .iter()
                        .find(|(view, _)| *view == current_main_view)
                        .map(|(_, rect)| *rect)
                    {
                        let current_y = self.main_indicator.current_y(
                            current_main_view,
                            target_rect.top(),
                            context,
                        );
                        let indicator_rect = egui::Rect::from_min_size(
                            egui::Pos2::new(target_rect.left(), current_y),
                            target_rect.size(),
                        );
                        main_ui.painter().set(
                            indicator_idx,
                            egui::Shape::rect_filled(
                                indicator_rect,
                                palette.control_radius(),
                                with_alpha(palette.accent_soft_bg(), main_opacity),
                            ),
                        );
                    }
                }

                // Settings navigation menu (slides in from the right when entering Settings)
                if menu_t > 0.001 {
                    let settings_opacity = menu_t.clamp(0.0, 1.0);
                    let settings_rect =
                        body_rect.translate(Vec2::new((1.0 - menu_t) * slide_dist, 0.0));
                    let mut settings_ui = ui.new_child(
                        egui::UiBuilder::new()
                            .max_rect(settings_rect)
                            .layout(egui::Layout::top_down(egui::Align::LEFT)),
                    );
                    settings_ui.set_clip_rect(body_clip_rect);

                    let settings_items = [
                        (
                            SettingsTab::General,
                            Icon::Settings,
                            self.i18n.tr("setTabGen").to_string(),
                        ),
                        (
                            SettingsTab::Codecs,
                            Icon::Film,
                            self.i18n.tr("setTabCodecs").to_string(),
                        ),
                        (
                            SettingsTab::Network,
                            Icon::Activity,
                            self.i18n.tr("setTabNet").to_string(),
                        ),
                        (
                            SettingsTab::Tools,
                            Icon::Terminal,
                            self.i18n.tr("setTabTools").to_string(),
                        ),
                        (
                            SettingsTab::Interface,
                            Icon::Sparkles,
                            self.i18n.tr("setTabIface").to_string(),
                        ),
                    ];

                    let hover_shapes_idx = settings_ui.painter().add(egui::Shape::Noop);
                    let indicator_idx = settings_ui.painter().add(egui::Shape::Noop);
                    let mut hover_shapes: Vec<egui::Shape> = Vec::new();
                    let mut tab_rects: Vec<(SettingsTab, egui::Rect)> = Vec::with_capacity(5);

                    for (idx, (tab, icon, label)) in settings_items.into_iter().enumerate() {
                        let shortcut = if cfg!(target_os = "macos") {
                            format!("⌘{}", idx + 1)
                        } else {
                            format!("Ctrl+{}", idx + 1)
                        };
                        let (rect, response) = sidebar_nav_button(
                            &mut settings_ui,
                            &palette,
                            egui::Id::new(("sidebar_settings_nav", tab as u8)),
                            icon,
                            &label,
                            &shortcut,
                            row_width,
                            self.settings_tab == tab,
                            icon_only,
                            false,
                            in_settings,
                            settings_opacity,
                            &mut hover_shapes,
                        );
                        tab_rects.push((tab, rect));
                        if response.clicked() {
                            self.switch_settings_tab(tab);
                            context.request_repaint();
                        }
                        settings_ui.add_space(2.0);
                    }

                    if !hover_shapes.is_empty() {
                        settings_ui
                            .painter()
                            .set(hover_shapes_idx, egui::Shape::Vec(hover_shapes));
                    }

                    if let Some(target_rect) = tab_rects
                        .iter()
                        .find(|(tab, _)| *tab == self.settings_tab)
                        .map(|(_, rect)| *rect)
                    {
                        let current_y = self.settings_indicator.current_y(
                            self.settings_tab,
                            target_rect.top(),
                            context,
                        );
                        let indicator_rect = egui::Rect::from_min_size(
                            egui::Pos2::new(target_rect.left(), current_y),
                            target_rect.size(),
                        );
                        settings_ui.painter().set(
                            indicator_idx,
                            egui::Shape::rect_filled(
                                indicator_rect,
                                palette.control_radius(),
                                with_alpha(palette.accent_soft_bg(), settings_opacity),
                            ),
                        );
                    }
                }

                // Bottom footer button: smoothly morphs between Settings and Back (never selected)
                let mut footer_ui = ui.new_child(
                    egui::UiBuilder::new()
                        .max_rect(footer_rect)
                        .layout(egui::Layout::top_down(egui::Align::LEFT)),
                );
                let settings_label = self.i18n.tr("settingsTitle").to_string();
                let back_label = self.i18n.tr("back").to_string();
                if sidebar_settings_back_button(
                    &mut footer_ui,
                    &palette,
                    row_width,
                    &settings_label,
                    &back_label,
                    menu_t,
                    in_settings,
                    icon_only,
                )
                .clicked()
                {
                    if in_settings {
                        self.switch_view(self.prev_view);
                    } else {
                        self.switch_view(View::Settings);
                    }
                    context.request_repaint();
                }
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
                        View::History => views_settings::draw_history(self, ui),
                        View::Doctor => views_settings::draw_doctor(self, ui),
                        View::Settings => views_settings::draw_settings(self, ui, context),
                    });
            });

        // Modal windows & drawers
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
        View::History => Icon::Clock,
        View::Doctor => Icon::Cpu,
        View::Settings => Icon::Settings,
    }
}

#[allow(clippy::too_many_arguments)]
fn sidebar_nav_button(
    ui: &mut egui::Ui,
    palette: &theme::Palette,
    id: egui::Id,
    icon: Icon,
    label: &str,
    shortcut: &str,
    width: f32,
    active: bool,
    icon_only: bool,
    paint_active_bg: bool,
    interactive: bool,
    opacity: f32,
    bg_shapes: &mut Vec<egui::Shape>,
) -> (egui::Rect, egui::Response) {
    let sense = if interactive {
        egui::Sense::click()
    } else {
        egui::Sense::empty()
    };
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 34.0), sense);
    let response = if interactive {
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        response
    };

    let active_t = ui
        .ctx()
        .animate_bool_with_time(id.with("active"), active, 0.22);
    let hover_t = ui.ctx().animate_bool_with_time(
        id.with("hover"),
        interactive && response.hovered() && !active,
        0.14,
    );

    if ui.is_rect_visible(rect) && opacity > 0.001 {
        let radius = palette.control_radius();
        if paint_active_bg && active_t > 0.001 {
            bg_shapes.push(egui::Shape::rect_filled(
                rect,
                radius,
                with_alpha(palette.accent_soft_bg(), active_t * opacity),
            ));
        }
        if hover_t > 0.001 {
            bg_shapes.push(egui::Shape::rect_filled(
                rect,
                radius,
                with_alpha(palette.panel_elevated, hover_t * opacity),
            ));
        }

        let icon_idle = lerp_color(palette.muted, palette.foreground, hover_t * 0.45);
        let icon_color = with_alpha(lerp_color(icon_idle, palette.accent, active_t), opacity);
        let text_idle = lerp_color(palette.muted, palette.foreground, hover_t * 0.65);
        let text_color = with_alpha(lerp_color(text_idle, palette.foreground, active_t), opacity);

        if icon_only {
            let icon_rect = egui::Rect::from_center_size(rect.center(), Vec2::splat(17.0));
            icons::paint(ui.painter(), icon_rect, icon, icon_color, 1.65);
        } else {
            let icon_center = egui::Pos2::new(rect.left() + 18.0, rect.center().y);
            let icon_rect = egui::Rect::from_center_size(icon_center, Vec2::splat(16.0));
            icons::paint(ui.painter(), icon_rect, icon, icon_color, 1.65);
            let galley = ui.painter().layout_no_wrap(
                label.to_string(),
                egui::FontId::proportional(13.0),
                text_color,
            );
            let text_pos =
                egui::Pos2::new(rect.left() + 34.0, rect.center().y - galley.size().y * 0.5);
            ui.painter().galley(text_pos, galley, text_color);
        }
    }

    let response = if icon_only && interactive {
        if shortcut.is_empty() {
            response.on_hover_text(label)
        } else {
            response.on_hover_text(format!("{label} ({shortcut})"))
        }
    } else if interactive && !shortcut.is_empty() {
        response.on_hover_text(shortcut)
    } else {
        response
    };
    (rect, response)
}

#[allow(clippy::too_many_arguments)]
fn sidebar_settings_back_button(
    ui: &mut egui::Ui,
    palette: &theme::Palette,
    width: f32,
    settings_label: &str,
    back_label: &str,
    menu_t: f32,
    in_settings: bool,
    icon_only: bool,
) -> egui::Response {
    let id = egui::Id::new("sidebar_footer_settings_back");
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 34.0), egui::Sense::click());
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    let hover_t = ui
        .ctx()
        .animate_bool_with_time(id.with("hover"), response.hovered(), 0.14);

    if ui.is_rect_visible(rect) {
        if hover_t > 0.001 {
            ui.painter().rect_filled(
                rect,
                palette.control_radius(),
                with_alpha(palette.panel_elevated, hover_t),
            );
        }

        let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
        let settings_alpha = (1.0 - menu_t).clamp(0.0, 1.0);
        let back_alpha = menu_t.clamp(0.0, 1.0);

        let settings_icon_color = lerp_color(palette.muted, palette.foreground, hover_t * 0.5);
        let settings_text_color = lerp_color(palette.muted, palette.foreground, hover_t * 0.7);
        let back_icon_color = lerp_color(palette.muted, palette.foreground, 0.35 + hover_t * 0.65);
        let back_text_color = lerp_color(palette.muted, palette.foreground, 0.45 + hover_t * 0.55);

        if icon_only {
            let icon_shift = 6.0;
            if settings_alpha > 0.001 {
                let center =
                    egui::Pos2::new(rect.center().x - menu_t * icon_shift, rect.center().y);
                let icon_rect = egui::Rect::from_center_size(center, Vec2::splat(17.0));
                icons::paint(
                    &painter,
                    icon_rect,
                    Icon::Settings,
                    with_alpha(settings_icon_color, settings_alpha),
                    1.65,
                );
            }
            if back_alpha > 0.001 {
                let center = egui::Pos2::new(
                    rect.center().x + (1.0 - menu_t) * icon_shift,
                    rect.center().y,
                );
                let icon_rect = egui::Rect::from_center_size(center, Vec2::splat(17.0));
                icons::paint(
                    &painter,
                    icon_rect,
                    Icon::ArrowLeft,
                    with_alpha(back_icon_color, back_alpha),
                    1.65,
                );
            }
        } else {
            let icon_shift = 6.0;
            let text_shift = 10.0;

            if settings_alpha > 0.001 {
                let icon_center =
                    egui::Pos2::new(rect.left() + 18.0 - menu_t * icon_shift, rect.center().y);
                let icon_rect = egui::Rect::from_center_size(icon_center, Vec2::splat(16.0));
                icons::paint(
                    &painter,
                    icon_rect,
                    Icon::Settings,
                    with_alpha(settings_icon_color, settings_alpha),
                    1.65,
                );
                let color = with_alpha(settings_text_color, settings_alpha);
                let galley = painter.layout_no_wrap(
                    settings_label.to_string(),
                    egui::FontId::proportional(13.0),
                    color,
                );
                let text_pos = egui::Pos2::new(
                    rect.left() + 34.0 - menu_t * text_shift,
                    rect.center().y - galley.size().y * 0.5,
                );
                painter.galley(text_pos, galley, color);
            }

            if back_alpha > 0.001 {
                let icon_center = egui::Pos2::new(
                    rect.left() + 18.0 + (1.0 - menu_t) * icon_shift,
                    rect.center().y,
                );
                let icon_rect = egui::Rect::from_center_size(icon_center, Vec2::splat(16.0));
                icons::paint(
                    &painter,
                    icon_rect,
                    Icon::ArrowLeft,
                    with_alpha(back_icon_color, back_alpha),
                    1.65,
                );
                let color = with_alpha(back_text_color, back_alpha);
                let galley = painter.layout_no_wrap(
                    back_label.to_string(),
                    egui::FontId::proportional(13.0),
                    color,
                );
                let text_pos = egui::Pos2::new(
                    rect.left() + 34.0 + (1.0 - menu_t) * text_shift,
                    rect.center().y - galley.size().y * 0.5,
                );
                painter.galley(text_pos, galley, color);
            }
        }
    }

    let tooltip = if in_settings {
        format!("{back_label} (Esc)")
    } else {
        format!("{settings_label} ({})", View::Settings.shortcut_label())
    };
    if icon_only {
        response.on_hover_text(tooltip)
    } else {
        response.on_hover_text(if in_settings {
            "Esc".to_string()
        } else {
            View::Settings.shortcut_label().to_string()
        })
    }
}

fn ease_in_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(3) * 0.5
    }
}

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let mix = |u: u8, v: u8| ((u as f32) + ((v as f32) - (u as f32)) * t).round() as u8;
    Color32::from_rgb(mix(a.r(), b.r()), mix(a.g(), b.g()), mix(a.b(), b.b()))
}

fn with_alpha(color: Color32, factor: f32) -> Color32 {
    let alpha = ((color.a() as f32) * factor.clamp(0.0, 1.0)).round() as u8;
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha)
}

fn handle_shortcuts(app: &mut MediaGuiApp, context: &egui::Context) {
    let wants_input = context.wants_keyboard_input();
    let has_modal = app.has_open_modal();

    let mut open_palette = false;
    let mut open_history = false;
    let mut open_presets = false;
    let mut toggle_settings = false;
    let mut toggle_sidebar = false;
    let mut refresh = false;
    let mut tab_step: Option<bool> = None;
    let mut nav_index: Option<usize> = None;
    let mut escape = false;

    context.input_mut(|input| {
        let cmd_or_ctrl = input.modifiers.command || input.modifiers.ctrl;

        // Tab switching (always works with Ctrl+Tab / Ctrl+Shift+Tab when no modal is open;
        // plain Tab / Shift+Tab works whenever no text input has focus).
        if !has_modal {
            if input.consume_key(
                egui::Modifiers::CTRL | egui::Modifiers::SHIFT,
                egui::Key::Tab,
            ) {
                tab_step = Some(false);
            } else if input.consume_key(egui::Modifiers::CTRL, egui::Key::Tab) {
                tab_step = Some(true);
            } else if !wants_input {
                if input.consume_key(egui::Modifiers::SHIFT, egui::Key::Tab) {
                    tab_step = Some(false);
                } else if input.consume_key(egui::Modifiers::NONE, egui::Key::Tab) {
                    tab_step = Some(true);
                }
            }
        }

        // Global shortcuts
        if (input.modifiers.shift && input.key_pressed(egui::Key::P))
            || (cmd_or_ctrl && input.key_pressed(egui::Key::P))
        {
            open_palette = true;
        }
        if input.modifiers.shift && !cmd_or_ctrl && input.key_pressed(egui::Key::H) {
            open_history = true;
        }
        if cmd_or_ctrl && input.modifiers.shift && input.key_pressed(egui::Key::I) {
            open_presets = true;
        }
        if cmd_or_ctrl && input.key_pressed(egui::Key::Comma) {
            toggle_settings = true;
        }
        if cmd_or_ctrl && input.key_pressed(egui::Key::B) {
            toggle_sidebar = true;
        }
        if (cmd_or_ctrl && input.key_pressed(egui::Key::R)) || input.key_pressed(egui::Key::F5) {
            refresh = true;
        }
        if input.key_pressed(egui::Key::Escape) {
            escape = true;
        }

        // Number shortcuts: Ctrl/Cmd + 1..8 (and 1..5 in Settings)
        if cmd_or_ctrl && !input.modifiers.shift {
            const NUM_KEYS: [egui::Key; 8] = [
                egui::Key::Num1,
                egui::Key::Num2,
                egui::Key::Num3,
                egui::Key::Num4,
                egui::Key::Num5,
                egui::Key::Num6,
                egui::Key::Num7,
                egui::Key::Num8,
            ];
            for (idx, key) in NUM_KEYS.iter().enumerate() {
                if input.key_pressed(*key) {
                    nav_index = Some(idx);
                    break;
                }
            }
        }
    });

    if let Some(forward) = tab_step {
        app.step_tab(forward);
        context.request_repaint();
    }
    if let Some(idx) = nav_index
        && !has_modal
    {
        if app.view == View::Settings {
            if let Some(&tab) = SettingsTab::ALL.get(idx) {
                app.switch_settings_tab(tab);
                context.request_repaint();
            }
        } else if let Some(&view) = View::MAIN_NAV.get(idx) {
            app.switch_view(view);
            context.request_repaint();
        }
    }
    if open_palette && (!wants_input || app.palette_open) {
        app.palette_open = !app.palette_open;
        app.palette_query.clear();
    }
    if open_history && !wants_input && !has_modal {
        app.switch_view(View::History);
        context.request_repaint();
    }
    if open_presets && !has_modal {
        app.switch_view(View::Presets);
        context.request_repaint();
    }
    if toggle_settings && !has_modal {
        app.toggle_settings();
        context.request_repaint();
    }
    if toggle_sidebar && !wants_input && !has_modal {
        app.sidebar_collapsed = !app.sidebar_collapsed;
    }
    if refresh && !has_modal {
        app.refresh_current_view();
        context.request_repaint();
    }
    if escape {
        if has_modal {
            app.palette_open = false;
            app.log_dialog_task_id = None;
            app.preset_editor.open = false;
            app.editor.json_dialog_open = false;
            app.editor.action_presets_open = false;
            app.editor.batch_open = false;
        } else if app.view == View::Settings {
            app.switch_view(app.prev_view);
            context.request_repaint();
        }
    }
}
