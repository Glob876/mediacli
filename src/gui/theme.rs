use eframe::egui::{self, Color32, CornerRadius, Margin, Stroke, Vec2, Visuals};

#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub background: Color32,
    pub panel: Color32,
    pub panel_elevated: Color32,
    pub input: Color32,
    pub foreground: Color32,
    pub muted: Color32,
    pub accent: Color32,
    pub accent_dim: Color32,
    pub border: Color32,
    pub danger: Color32,
    pub square_corners: bool,
}

impl Palette {
    pub fn from_config(accent_hex: &str, square_corners: bool) -> Self {
        let accent = parse_hex_color(accent_hex).unwrap_or(Color32::from_rgb(0xbf, 0xff, 0x00));
        let accent_dim = Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 88);
        Self {
            background: Color32::from_rgb(0x13, 0x16, 0x19),
            panel: Color32::from_rgb(0x19, 0x1d, 0x21),
            panel_elevated: Color32::from_rgb(0x22, 0x27, 0x2c),
            input: Color32::from_rgb(0x11, 0x14, 0x18),
            foreground: Color32::from_rgb(0xed, 0xf0, 0xf2),
            muted: Color32::from_rgb(0xa0, 0xaa, 0xb3),
            accent,
            accent_dim,
            border: Color32::from_rgb(0x31, 0x38, 0x3f),
            danger: Color32::from_rgb(0xff, 0x82, 0x82),
            square_corners,
        }
    }

    pub fn control_radius(&self) -> CornerRadius {
        let pixels = if self.square_corners { 0 } else { 7 };
        CornerRadius::same(pixels)
    }

    pub fn surface_radius(&self) -> CornerRadius {
        let pixels = if self.square_corners { 0 } else { 9 };
        CornerRadius::same(pixels)
    }

    pub fn card_frame(&self) -> egui::Frame {
        egui::Frame::NONE
            .fill(self.panel)
            .stroke(Stroke::new(1.0_f32, self.border))
            .corner_radius(self.surface_radius())
            .inner_margin(Margin::same(12))
    }

    pub fn recessed_frame(&self) -> egui::Frame {
        egui::Frame::NONE
            .fill(self.input)
            .stroke(Stroke::new(1.0_f32, self.border))
            .corner_radius(self.control_radius())
            .inner_margin(Margin::same(8))
    }

    pub fn accent_contrast_text(&self) -> Color32 {
        let luminance = 0.299 * (self.accent.r() as f32)
            + 0.587 * (self.accent.g() as f32)
            + 0.114 * (self.accent.b() as f32);
        if luminance > 140.0 {
            Color32::from_rgb(0x0b, 0x0d, 0x0e)
        } else {
            Color32::WHITE
        }
    }

    pub fn accent_soft_bg(&self) -> Color32 {
        let mix = |a: u8, b: u8| ((a as f32) * 0.18 + (b as f32) * 0.82).round() as u8;
        Color32::from_rgb(
            mix(self.accent.r(), self.panel.r()),
            mix(self.accent.g(), self.panel.g()),
            mix(self.accent.b(), self.panel.b()),
        )
    }
}

pub const ACCENT_SWATCHES: &[(&str, &str)] = &[
    ("#bfff00", "Lime"),
    ("#38bdf8", "Cyan"),
    ("#4ade80", "Green"),
    ("#f59e0b", "Amber"),
    ("#f97316", "Orange"),
    ("#f43f5e", "Rose"),
    ("#a78bfa", "Violet"),
    ("#e5e7eb", "Silver"),
];

pub fn parse_hex_color(value: &str) -> Option<Color32> {
    let trimmed = value.trim();
    let hex = trimmed.strip_prefix('#')?;
    if hex.len() != 6 || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    let red = u8::from_str_radix(&hex[0..2], 16).ok()?;
    let green = u8::from_str_radix(&hex[2..4], 16).ok()?;
    let blue = u8::from_str_radix(&hex[4..6], 16).ok()?;
    Some(Color32::from_rgb(red, green, blue))
}

pub fn apply_visuals(context: &egui::Context, palette: &Palette) {
    let mut visuals = Visuals::dark();
    visuals.window_fill = palette.panel;
    visuals.panel_fill = palette.background;
    visuals.faint_bg_color = palette.panel_elevated;
    visuals.extreme_bg_color = palette.input;
    visuals.code_bg_color = palette.input;
    visuals.override_text_color = Some(palette.foreground);
    visuals.hyperlink_color = palette.accent;
    visuals.warn_fg_color = Color32::from_rgb(0xf5, 0xbf, 0x4f);
    visuals.error_fg_color = palette.danger;

    let control_radius = palette.control_radius();
    visuals.window_corner_radius = palette.surface_radius();
    visuals.menu_corner_radius = control_radius;
    visuals.window_stroke = Stroke::new(1.0_f32, palette.border);

    visuals.selection.bg_fill = palette.accent_dim;
    visuals.selection.stroke = Stroke::new(1.0_f32, palette.accent);

    visuals.widgets.noninteractive.bg_fill = palette.panel;
    visuals.widgets.noninteractive.weak_bg_fill = palette.panel;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, palette.border);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, palette.foreground);
    visuals.widgets.noninteractive.corner_radius = control_radius;

    visuals.widgets.inactive.bg_fill = palette.panel_elevated;
    visuals.widgets.inactive.weak_bg_fill = palette.panel_elevated;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, palette.border);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, palette.foreground);
    visuals.widgets.inactive.corner_radius = control_radius;

    visuals.widgets.hovered.bg_fill = Color32::from_rgb(0x2a, 0x31, 0x38);
    visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(0x2a, 0x31, 0x38);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, palette.accent);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, palette.foreground);
    visuals.widgets.hovered.corner_radius = control_radius;

    visuals.widgets.active.bg_fill = palette.accent_dim;
    visuals.widgets.active.weak_bg_fill = palette.accent_dim;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, palette.accent);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, palette.foreground);
    visuals.widgets.active.corner_radius = control_radius;

    visuals.widgets.open.bg_fill = palette.panel_elevated;
    visuals.widgets.open.weak_bg_fill = palette.panel_elevated;
    visuals.widgets.open.bg_stroke = Stroke::new(1.0_f32, palette.accent);
    visuals.widgets.open.fg_stroke = Stroke::new(1.0_f32, palette.foreground);
    visuals.widgets.open.corner_radius = control_radius;

    // The UI is dark-only: force the dark theme and apply visuals to both theme
    // slots so a system theme switch can't fall back to egui's default (gray) text.
    context.set_theme(egui::ThemePreference::Dark);
    context.set_visuals_of(egui::Theme::Dark, visuals.clone());
    context.set_visuals_of(egui::Theme::Light, visuals);

    context.all_styles_mut(|style| {
        style.spacing.item_spacing = Vec2::new(8.0, 6.0);
        style.spacing.button_padding = Vec2::new(10.0, 5.0);
        style.spacing.window_margin = Margin::same(12);
    });
}

pub fn primary_button(ui: &mut egui::Ui, palette: &Palette, text: &str) -> egui::Response {
    let text_color = palette.accent_contrast_text();
    let button = egui::Button::new(egui::RichText::new(text).strong().color(text_color))
        .fill(palette.accent)
        .stroke(Stroke::new(1.0_f32, palette.accent))
        .corner_radius(palette.control_radius());
    ui.add(button)
}

pub fn danger_button(ui: &mut egui::Ui, palette: &Palette, text: &str) -> egui::Response {
    let button = egui::Button::new(egui::RichText::new(text).color(palette.danger))
        .fill(palette.panel_elevated)
        .stroke(Stroke::new(1.0_f32, palette.danger))
        .corner_radius(palette.control_radius());
    ui.add(button)
}

pub fn status_color(palette: &Palette, status: &str) -> Color32 {
    match status {
        "done" | "completed" | "ok" => palette.accent,
        "running" | "queued" => Color32::from_rgb(0x38, 0xbd, 0xf8),
        "error" | "failed" | "interrupted" => palette.danger,
        "cancelled" => palette.muted,
        _ => palette.muted,
    }
}

pub fn draw_progress_bar(ui: &mut egui::Ui, palette: &Palette, progress: f64, status: &str) {
    let clamped = (progress / 100.0).clamp(0.0, 1.0) as f32;
    let color = status_color(palette, status);
    let desired_size = Vec2::new(ui.available_width(), 6.0);
    let (rect, _response) = ui.allocate_exact_size(desired_size, egui::Sense::hover());
    let radius = if palette.square_corners { 0.0 } else { 3.0 };
    let painter = ui.painter();
    painter.rect_filled(rect, radius, palette.input);
    if clamped > 0.0 {
        let mut fill_rect = rect;
        fill_rect.set_width((rect.width() * clamped).max(3.0));
        painter.rect_filled(fill_rect, radius, color);
    }
}
