use eframe::egui::{self, Color32, Pos2, Rect, Sense, Shape, Stroke, Vec2};

#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Download,
    Activity,
    Film,
    Scissors,
    ArrowLeftRight,
    Layers,
    Clock,
    Cpu,
    Settings,
    PanelLeftClose,
    PanelLeftOpen,
    Search,
    ClipboardPaste,
    Play,
    X,
    Plus,
    Trash2,
    RotateCw,
    Folder,
    FolderOpen,
    ArrowUp,
    ArrowLeft,
    Check,
    Save,
    Package,
    Sliders,
    Music,
    Subtitles,
    Tag,
    Info,
    Terminal,
    Sparkles,
    Image,
    FileText,
    ChevronDown,
    ChevronUp,
    Maximize2,
    Edit,
}

/// Renders a crisp 24x24 Lucide-style vector icon using `egui::Painter`.
pub fn paint(painter: &egui::Painter, rect: Rect, icon: Icon, color: Color32, stroke_width: f32) {
    let scale = rect.width().min(rect.height()) / 24.0;
    let origin = rect.center() - Vec2::splat(12.0 * scale);
    let point = |x: f32, y: f32| Pos2::new(origin.x + x * scale, origin.y + y * scale);
    let stroke = Stroke::new(stroke_width, color);

    let line = |x1: f32, y1: f32, x2: f32, y2: f32| {
        painter.line_segment([point(x1, y1), point(x2, y2)], stroke);
    };
    let polyline = |pts: &[(f32, f32)]| {
        let mapped: Vec<Pos2> = pts.iter().map(|&(x, y)| point(x, y)).collect();
        painter.add(Shape::line(mapped, stroke));
    };
    let closed = |pts: &[(f32, f32)]| {
        let mapped: Vec<Pos2> = pts.iter().map(|&(x, y)| point(x, y)).collect();
        painter.add(Shape::closed_line(mapped, stroke));
    };
    let rect_stroke = |x: f32, y: f32, w: f32, h: f32, r: f32| {
        painter.rect_stroke(
            Rect::from_min_size(point(x, y), Vec2::new(w * scale, h * scale)),
            r * scale,
            stroke,
            egui::StrokeKind::Middle,
        );
    };
    let circle = |cx: f32, cy: f32, r: f32| {
        painter.circle_stroke(point(cx, cy), r * scale, stroke);
    };

    match icon {
        Icon::Download => {
            line(12.0, 3.0, 12.0, 15.0);
            polyline(&[(7.0, 10.0), (12.0, 15.0), (17.0, 10.0)]);
            polyline(&[(4.0, 16.0), (4.0, 20.0), (20.0, 20.0), (20.0, 16.0)]);
        }
        Icon::Activity => {
            polyline(&[
                (2.0, 12.0),
                (6.0, 12.0),
                (9.0, 4.0),
                (14.0, 20.0),
                (17.5, 12.0),
                (22.0, 12.0),
            ]);
        }
        Icon::Film => {
            rect_stroke(3.0, 4.0, 18.0, 16.0, 2.0);
            line(7.5, 4.0, 7.5, 20.0);
            line(16.5, 4.0, 16.5, 20.0);
            line(3.0, 12.0, 21.0, 12.0);
            line(3.0, 8.0, 7.5, 8.0);
            line(3.0, 16.0, 7.5, 16.0);
            line(16.5, 8.0, 21.0, 8.0);
            line(16.5, 16.0, 21.0, 16.0);
        }
        Icon::Scissors => {
            circle(6.0, 6.0, 3.0);
            circle(6.0, 18.0, 3.0);
            line(8.2, 8.2, 20.0, 20.0);
            line(8.2, 15.8, 20.0, 4.0);
        }
        Icon::ArrowLeftRight => {
            polyline(&[(8.0, 3.0), (4.0, 7.0), (8.0, 11.0)]);
            line(4.0, 7.0, 20.0, 7.0);
            polyline(&[(16.0, 21.0), (20.0, 17.0), (16.0, 13.0)]);
            line(20.0, 17.0, 4.0, 17.0);
        }
        Icon::Layers => {
            closed(&[(12.0, 3.0), (22.0, 8.5), (12.0, 14.0), (2.0, 8.5)]);
            polyline(&[(2.0, 13.5), (12.0, 19.0), (22.0, 13.5)]);
            polyline(&[(2.0, 17.5), (12.0, 22.0), (22.0, 17.5)]);
        }
        Icon::Clock => {
            circle(12.0, 12.0, 9.0);
            polyline(&[(12.0, 7.0), (12.0, 12.0), (16.0, 14.0)]);
        }
        Icon::Cpu => {
            rect_stroke(6.0, 6.0, 12.0, 12.0, 2.0);
            rect_stroke(9.5, 9.5, 5.0, 5.0, 1.0);
            for offset in [9.0, 12.0, 15.0] {
                line(offset, 2.5, offset, 6.0);
                line(offset, 18.0, offset, 21.5);
                line(2.5, offset, 6.0, offset);
                line(18.0, offset, 21.5, offset);
            }
        }
        Icon::Settings => {
            circle(12.0, 12.0, 3.2);
            circle(12.0, 12.0, 7.2);
            for step in 0..8 {
                let angle = (step as f32) * std::f32::consts::FRAC_PI_4;
                let cos = angle.cos();
                let sin = angle.sin();
                line(
                    12.0 + cos * 7.2,
                    12.0 + sin * 7.2,
                    12.0 + cos * 10.2,
                    12.0 + sin * 10.2,
                );
            }
        }
        Icon::PanelLeftClose => {
            rect_stroke(3.0, 4.0, 18.0, 16.0, 2.0);
            line(9.0, 4.0, 9.0, 20.0);
            polyline(&[(16.0, 9.0), (13.0, 12.0), (16.0, 15.0)]);
        }
        Icon::PanelLeftOpen => {
            rect_stroke(3.0, 4.0, 18.0, 16.0, 2.0);
            line(9.0, 4.0, 9.0, 20.0);
            polyline(&[(13.0, 9.0), (16.0, 12.0), (13.0, 15.0)]);
        }
        Icon::Search => {
            circle(10.5, 10.5, 6.5);
            line(15.5, 15.5, 21.0, 21.0);
        }
        Icon::ClipboardPaste => {
            rect_stroke(8.0, 2.5, 8.0, 4.0, 1.0);
            polyline(&[
                (16.0, 4.5),
                (19.0, 4.5),
                (19.0, 21.0),
                (5.0, 21.0),
                (5.0, 4.5),
                (8.0, 4.5),
            ]);
            line(9.0, 11.5, 15.0, 11.5);
            line(9.0, 15.5, 13.5, 15.5);
        }
        Icon::Play => {
            closed(&[(7.0, 5.0), (19.0, 12.0), (7.0, 19.0)]);
        }
        Icon::X => {
            line(6.0, 6.0, 18.0, 18.0);
            line(18.0, 6.0, 6.0, 18.0);
        }
        Icon::Plus => {
            line(12.0, 5.0, 12.0, 19.0);
            line(5.0, 12.0, 19.0, 12.0);
        }
        Icon::Trash2 => {
            line(4.0, 6.5, 20.0, 6.5);
            polyline(&[(9.0, 6.5), (9.0, 4.0), (15.0, 4.0), (15.0, 6.5)]);
            polyline(&[(6.0, 6.5), (7.0, 20.5), (17.0, 20.5), (18.0, 6.5)]);
            line(10.0, 10.5, 10.0, 17.0);
            line(14.0, 10.5, 14.0, 17.0);
        }
        Icon::RotateCw => {
            let steps = 16;
            let mut pts = Vec::with_capacity(steps + 1);
            for i in 0..=steps {
                let t = -0.35 * std::f32::consts::PI
                    + (i as f32 / steps as f32) * 1.65 * std::f32::consts::PI;
                pts.push((12.0 + t.cos() * 7.5, 12.0 + t.sin() * 7.5));
            }
            polyline(&pts);
            polyline(&[(15.5, 3.5), (16.5, 7.8), (12.0, 8.2)]);
        }
        Icon::Folder => {
            closed(&[
                (3.0, 6.0),
                (9.5, 6.0),
                (11.5, 8.5),
                (21.0, 8.5),
                (21.0, 19.5),
                (3.0, 19.5),
            ]);
        }
        Icon::FolderOpen => {
            polyline(&[
                (3.0, 18.0),
                (3.0, 6.0),
                (9.5, 6.0),
                (11.5, 8.5),
                (19.5, 8.5),
                (19.5, 11.0),
            ]);
            closed(&[(3.0, 19.0), (6.0, 11.5), (22.0, 11.5), (19.0, 19.0)]);
        }
        Icon::ArrowUp => {
            line(12.0, 19.0, 12.0, 5.0);
            polyline(&[(6.0, 11.0), (12.0, 5.0), (18.0, 11.0)]);
        }
        Icon::ArrowLeft => {
            line(19.0, 12.0, 5.0, 12.0);
            polyline(&[(11.0, 6.0), (5.0, 12.0), (11.0, 18.0)]);
        }
        Icon::Check => {
            polyline(&[(5.0, 12.5), (10.0, 17.5), (19.5, 6.5)]);
        }
        Icon::Save => {
            closed(&[
                (4.0, 4.0),
                (17.0, 4.0),
                (20.0, 7.0),
                (20.0, 20.0),
                (4.0, 20.0),
            ]);
            rect_stroke(8.0, 4.0, 7.0, 5.0, 0.5);
            rect_stroke(7.0, 13.0, 10.0, 7.0, 0.5);
        }
        Icon::Package => {
            closed(&[
                (12.0, 2.5),
                (21.0, 7.2),
                (21.0, 16.8),
                (12.0, 21.5),
                (3.0, 16.8),
                (3.0, 7.2),
            ]);
            polyline(&[(3.0, 7.2), (12.0, 12.0), (21.0, 7.2)]);
            line(12.0, 12.0, 12.0, 21.5);
        }
        Icon::Sliders => {
            line(4.0, 8.0, 12.0, 8.0);
            line(17.0, 8.0, 20.0, 8.0);
            circle(14.5, 8.0, 2.5);
            line(4.0, 16.0, 7.0, 16.0);
            line(12.0, 16.0, 20.0, 16.0);
            circle(9.5, 16.0, 2.5);
        }
        Icon::Music => {
            circle(6.5, 17.5, 2.8);
            circle(17.5, 15.5, 2.8);
            polyline(&[(9.3, 17.5), (9.3, 5.5), (20.3, 3.5), (20.3, 15.5)]);
            line(9.3, 9.5, 20.3, 7.5);
        }
        Icon::Subtitles => {
            rect_stroke(3.0, 5.0, 18.0, 14.0, 2.0);
            line(7.0, 11.5, 10.5, 11.5);
            line(13.0, 11.5, 17.0, 11.5);
            line(7.0, 15.0, 13.0, 15.0);
            line(15.5, 15.0, 17.0, 15.0);
        }
        Icon::Tag => {
            closed(&[
                (3.5, 4.0),
                (11.5, 4.0),
                (20.5, 13.0),
                (13.0, 20.5),
                (3.5, 11.5),
            ]);
            circle(8.2, 8.5, 1.4);
        }
        Icon::Info => {
            circle(12.0, 12.0, 9.0);
            line(12.0, 11.0, 12.0, 16.5);
            painter.circle_filled(point(12.0, 7.6), 1.1 * scale, color);
        }
        Icon::Terminal => {
            polyline(&[(5.0, 7.0), (10.5, 12.0), (5.0, 17.0)]);
            line(12.0, 17.0, 19.0, 17.0);
        }
        Icon::Sparkles => {
            closed(&[
                (12.0, 3.0),
                (14.3, 9.7),
                (21.0, 12.0),
                (14.3, 14.3),
                (12.0, 21.0),
                (9.7, 14.3),
                (3.0, 12.0),
                (9.7, 9.7),
            ]);
        }
        Icon::Image => {
            rect_stroke(3.0, 4.0, 18.0, 16.0, 2.0);
            circle(8.5, 9.5, 1.8);
            polyline(&[
                (4.0, 18.0),
                (10.0, 12.5),
                (14.5, 16.5),
                (17.0, 14.0),
                (20.5, 17.5),
            ]);
        }
        Icon::FileText => {
            closed(&[
                (5.0, 3.0),
                (14.0, 3.0),
                (19.0, 8.0),
                (19.0, 21.0),
                (5.0, 21.0),
            ]);
            polyline(&[(14.0, 3.0), (14.0, 8.0), (19.0, 8.0)]);
            line(8.5, 12.5, 15.5, 12.5);
            line(8.5, 16.0, 14.0, 16.0);
        }
        Icon::ChevronDown => {
            polyline(&[(6.0, 9.5), (12.0, 15.5), (18.0, 9.5)]);
        }
        Icon::ChevronUp => {
            polyline(&[(6.0, 14.5), (12.0, 8.5), (18.0, 14.5)]);
        }
        Icon::Maximize2 => {
            polyline(&[(14.5, 4.5), (19.5, 4.5), (19.5, 9.5)]);
            line(19.5, 4.5, 13.5, 10.5);
            polyline(&[(9.5, 19.5), (4.5, 19.5), (4.5, 14.5)]);
            line(4.5, 19.5, 10.5, 13.5);
        }
        Icon::Edit => {
            closed(&[
                (4.0, 20.0),
                (5.0, 15.0),
                (16.0, 4.0),
                (20.0, 8.0),
                (9.0, 19.0),
            ]);
            line(13.5, 6.5, 17.5, 10.5);
        }
    }
}

/// Allocates a crisp inline icon inside a UI layout.
pub fn inline(ui: &mut egui::Ui, icon: Icon, size: f32, color: Color32) {
    let (rect, _response) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    paint(ui.painter(), rect, icon, color, 1.65);
}

/// Clickable button with a Lucide icon only.
pub fn button(
    ui: &mut egui::Ui,
    icon: Icon,
    size: Vec2,
    fill: Color32,
    stroke: Stroke,
    icon_color: Color32,
    radius: egui::CornerRadius,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    if ui.is_rect_visible(rect) {
        let actual_fill = if response.is_pointer_button_down_on() {
            Color32::from_rgba_unmultiplied(icon_color.r(), icon_color.g(), icon_color.b(), 36)
        } else if response.hovered() && fill.a() < 255 {
            // Transparent buttons: lighten with a translucent white overlay
            // (adding to a transparent rgb(0,0,0) produced a near-black box).
            Color32::from_rgba_unmultiplied(255, 255, 255, 22)
        } else if response.hovered() {
            Color32::from_rgb(
                fill.r().saturating_add(14),
                fill.g().saturating_add(14),
                fill.b().saturating_add(16),
            )
        } else {
            fill
        };
        ui.painter()
            .rect(rect, radius, actual_fill, stroke, egui::StrokeKind::Inside);
        let icon_rect = Rect::from_center_size(rect.center(), Vec2::splat(16.0));
        paint(ui.painter(), icon_rect, icon, icon_color, 1.65);
    }
    response
}

/// Left-aligned button with a Lucide icon and label (or centered icon-only when collapsed).
#[allow(clippy::too_many_arguments)]
pub fn icon_label_button(
    ui: &mut egui::Ui,
    icon: Icon,
    label: &str,
    height: f32,
    width: f32,
    fill: Color32,
    hover_fill: Color32,
    stroke: Stroke,
    icon_color: Color32,
    text_color: Color32,
    radius: egui::CornerRadius,
    icon_only: bool,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    if ui.is_rect_visible(rect) {
        let actual_fill = if response.hovered() { hover_fill } else { fill };
        ui.painter()
            .rect(rect, radius, actual_fill, stroke, egui::StrokeKind::Inside);
        if icon_only {
            let icon_rect = Rect::from_center_size(rect.center(), Vec2::splat(17.0));
            paint(ui.painter(), icon_rect, icon, icon_color, 1.65);
        } else {
            let icon_center = Pos2::new(rect.left() + 18.0, rect.center().y);
            let icon_rect = Rect::from_center_size(icon_center, Vec2::splat(16.0));
            paint(ui.painter(), icon_rect, icon, icon_color, 1.65);
            let galley = ui.painter().layout_no_wrap(
                label.to_string(),
                egui::FontId::proportional(13.0),
                text_color,
            );
            let text_pos = Pos2::new(rect.left() + 34.0, rect.center().y - galley.size().y * 0.5);
            ui.painter().galley(text_pos, galley, text_color);
        }
    }
    if icon_only {
        response.on_hover_text(label)
    } else {
        response
    }
}

/// Compact action button with icon and text on the same baseline.
#[allow(clippy::too_many_arguments)]
pub fn action_button(
    ui: &mut egui::Ui,
    icon: Icon,
    label: &str,
    height: f32,
    fill: Color32,
    hover_fill: Color32,
    stroke: Stroke,
    icon_color: Color32,
    text_color: Color32,
    radius: egui::CornerRadius,
    strong: bool,
) -> egui::Response {
    let font = if strong {
        egui::FontId::proportional(13.0)
    } else {
        egui::FontId::proportional(12.5)
    };
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), font, text_color);
    let padding_x = 11.0;
    let icon_size = 14.5;
    let gap = if label.is_empty() { 0.0 } else { 6.0 };
    let width = padding_x * 2.0 + icon_size + gap + galley.size().x;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    if ui.is_rect_visible(rect) {
        let actual_fill = if response.hovered() { hover_fill } else { fill };
        ui.painter()
            .rect(rect, radius, actual_fill, stroke, egui::StrokeKind::Inside);
        let icon_center = Pos2::new(rect.left() + padding_x + icon_size * 0.5, rect.center().y);
        let icon_rect = Rect::from_center_size(icon_center, Vec2::splat(icon_size));
        paint(ui.painter(), icon_rect, icon, icon_color, 1.7);
        if !label.is_empty() {
            let text_pos = Pos2::new(
                icon_rect.right() + gap,
                rect.center().y - galley.size().y * 0.5,
            );
            ui.painter().galley(text_pos, galley, text_color);
        }
    }
    response
}
