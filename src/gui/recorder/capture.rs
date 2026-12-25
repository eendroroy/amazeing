//! What a recording captures and how it looks: the area, the picture of it, the file name, the border and the
//! record buttons.

use super::*;

/// The area recorded: the canvas, or the maze grown by the margin, in points.
pub(in crate::gui) fn area(settings: &VideoSettings, canvas: Rect, maze: Option<Rect>) -> Rect {
    match (settings.area, maze) {
        (Area::Maze, Some(maze)) => maze.expand(maze.width().min(maze.height()) * settings.margin),
        _ => canvas,
    }
}

/// The picture of `area` in a screenshot of `size` pixels, cut to what lies on `canvas`; the rest
/// is left to the background. Rectangles are in points.
pub(in crate::gui) fn picture(
    shot: &[Color32],
    size: [usize; 2],
    area: Rect,
    canvas: Rect,
    pixels_per_point: f32,
) -> Option<Picture> {
    let seen = area.intersect(canvas);
    if seen.width() <= 0.0 || seen.height() <= 0.0 {
        return None;
    }
    let [shot_width, shot_height] = size;
    let pixel = |value: f32, limit: usize| ((value * pixels_per_point).round().max(0.0) as usize).min(limit);
    let (left, right) = (pixel(seen.left(), shot_width), pixel(seen.right(), shot_width));
    let (top, bottom) = (pixel(seen.top(), shot_height), pixel(seen.bottom(), shot_height));
    let (width, height) = (right.checked_sub(left)?, bottom.checked_sub(top)?);
    if width == 0 || height == 0 {
        return None;
    }
    let mut pixels = Vec::with_capacity(width * height * 4);
    for row in top..bottom {
        let start = row * shot_width;
        pixels.extend(shot[start + left..start + right].iter().flat_map(|p| p.to_array()));
    }
    Some(Picture {
        pixels,
        width,
        height,
        offset: (
            (left as f32 / pixels_per_point - area.left()) * pixels_per_point,
            (top as f32 / pixels_per_point - area.top()) * pixels_per_point,
        ),
        area: (area.width() * pixels_per_point, area.height() * pixels_per_point),
    })
}

/// A name for a video file: lower case words joined by hyphens.
pub(in crate::gui) fn file_name(words: &str) -> String {
    let mut name = String::new();
    for c in words.chars() {
        if c.is_ascii_alphanumeric() {
            name.push(c.to_ascii_lowercase());
        } else if c == '*' {
            name.push_str("star");
        } else if !name.ends_with('-') && !name.is_empty() {
            name.push('-');
        }
    }
    let name = name.trim_end_matches('-');
    if name.is_empty() { "amazeing".to_owned() } else { name.to_owned() }
}

/// The colour of the border around the recorded area: the theme's accent, or the route or goal
/// colour when the accent is too close to the panels behind it.
pub(in crate::gui) fn border_colour(scheme: &ColorScheme, panel: Color32) -> Color32 {
    let candidates = [
        crate::gui::look::accent(scheme),
        crate::gui::canvas::color(scheme.color_path),
        crate::gui::canvas::color(scheme.color_destination),
    ];
    candidates
        .into_iter()
        .find(|&colour| contrast(colour, panel) >= 3.0)
        .unwrap_or_else(|| {
            let light = contrast(Color32::WHITE, panel) > contrast(Color32::BLACK, panel);
            if light { Color32::WHITE } else { Color32::BLACK }
        })
}

/// The WCAG contrast ratio of two colours, 1 to 21.
pub(in crate::gui) fn contrast(a: Color32, b: Color32) -> f32 {
    use crate::gui::look::packed;
    crate::cli::contrast(packed(a), packed(b)) as f32
}

/// Draws the border just outside `area`, full while recording and thin and dim while waiting. It
/// stays within 2 points of the area, the room Fit leaves at no margin.
pub(in crate::gui) fn draw_border(ctx: &egui::Context, area: Rect, colour: Color32, recording: bool) {
    // Under the settings and windows that lie over the maze.
    let layer = egui::LayerId::background();
    let (width, colour) = if recording { (1.5, colour) } else { (1.0, colour.gamma_multiply(0.5)) };
    ctx.layer_painter(layer)
        .rect_stroke(area, 0.0, Stroke::new(width, colour), StrokeKind::Outside);
}

/// The record button: a red dot, pulsing while recording, in a toggle.
pub(in crate::gui) fn record_button(ui: &mut egui::Ui, on: bool, recording: bool, enabled: bool) -> egui::Response {
    let button = egui::Button::new("").min_size(crate::gui::look::icon_button_size(ui));
    let button = if on { crate::gui::look::chosen(ui, button) } else { button };
    let response = ui.add_enabled(enabled, button);
    let name = text::record();
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, enabled, on, name));
    let red = Color32::from_rgb(0xe0, 0x30, 0x30);
    let (radius, colour) = if recording {
        let time = ui.input(|i| i.time);
        let beat = ((time % PULSE_SECONDS) / PULSE_SECONDS) as f32;
        let swell = (beat * std::f32::consts::TAU).sin() * 0.5 + 0.5;
        ui.ctx().request_repaint();
        (3.5 + 1.5 * swell, red.gamma_multiply(0.55 + 0.45 * swell))
    } else if on {
        (4.0, red)
    } else {
        (4.0, ui.visuals().weak_text_color())
    };
    ui.painter().circle_filled(response.rect.center(), radius, colour);
    response
}

/// The room before a button's label for the symbol drawn there.
fn after_symbol(label: &str) -> String {
    format!("    {label}")
}

/// How wide [`icon_button`] is with its label.
pub(in crate::gui) fn icon_button_width(ui: &egui::Ui, label: &str) -> f32 {
    crate::gui::look::text_width(ui, &after_symbol(label)) + 2.0 * ui.spacing().button_padding.x
}

/// A small square or cross drawn before a button's label, since the desktop font has neither, or without `named` on
/// its own.
pub(in crate::gui) fn icon_button(ui: &mut egui::Ui, label: &str, cross: bool, named: bool) -> egui::Response {
    let response = if named {
        ui.button(after_symbol(label))
    } else {
        ui.add(egui::Button::new("").min_size(crate::gui::look::icon_button_size(ui)))
    };
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), label));
    let colour = ui.visuals().text_color();
    let centre = if named {
        response.rect.left_center() + egui::vec2(12.0, 0.0)
    } else {
        response.rect.center()
    };
    let half = 4.0;
    if cross {
        let stroke = Stroke::new(1.6, colour);
        let painter = ui.painter();
        painter.line_segment([centre + egui::vec2(-half, -half), centre + egui::vec2(half, half)], stroke);
        painter.line_segment([centre + egui::vec2(-half, half), centre + egui::vec2(half, -half)], stroke);
    } else {
        ui.painter()
            .rect_filled(Rect::from_center_size(centre, egui::Vec2::splat(2.0 * half)), 1.0, colour);
    }
    response
}
