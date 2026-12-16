//! Saving the maze as it appears on screen to a PNG file.

use super::text;
use crate::file::write_bytes;
use eframe::egui::{self, Rect};
use std::path::PathBuf;
use std::sync::mpsc::Sender;

/// Where a snapshot was written, or why it could not be.
pub(super) type Saved = Result<PathBuf, String>;

/// Cuts `area` (in pixels) out of an RGBA image that is `width` pixels wide.
fn crop(rgba: &[u8], width: usize, area: Rect) -> (Vec<u8>, usize, usize) {
    let height = rgba.len() / 4 / width.max(1);
    let clamp = |value: f32, limit: usize| (value.round().max(0.0) as usize).min(limit);
    let (left, right) = (clamp(area.left(), width), clamp(area.right(), width));
    let (top, bottom) = (clamp(area.top(), height), clamp(area.bottom(), height));
    let mut out = Vec::with_capacity((right - left) * (bottom - top) * 4);
    for row in top..bottom {
        out.extend_from_slice(&rgba[(row * width + left) * 4..(row * width + right) * 4]);
    }
    (out, right - left, bottom - top)
}

/// Asks for a screenshot and writes `area` of it to `path`, reporting the outcome on `done`.
pub(super) fn save_png(ctx: &egui::Context, area: Rect, path: PathBuf, done: Sender<Saved>) {
    let scale = ctx.pixels_per_point();
    let area = Rect::from_min_max((area.min.to_vec2() * scale).to_pos2(), (area.max.to_vec2() * scale).to_pos2());
    let context = ctx.clone();
    let save = egui::ScreenshotCallback::new(move |shot| {
        let bytes: Vec<u8> = shot.pixels().iter().flat_map(|p| p.to_array()).collect();
        let [width, _] = shot.resolution();
        let (pixels, width, height) = crop(&bytes, width, area);
        let mut png = std::io::Cursor::new(vec![]);
        let (width, height) = (width as u32, height as u32);
        let color = image::ExtendedColorType::Rgba8;
        let saved = image::write_buffer_with_format(&mut png, &pixels, width, height, color, image::ImageFormat::Png)
            .map_err(|error| error.to_string())
            .and_then(|()| write_bytes(&path, png.get_ref()).map_err(|error| error.to_string()))
            .map(|()| path)
            .map_err(|error| text::could_not_save_image(&error));
        let _ = done.send(saved);
        context.request_repaint();
    });
    ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(save));
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::pos2;

    #[test]
    fn crop_keeps_the_requested_pixels_and_stays_inside() {
        let image: Vec<u8> = (0..3 * 2).flat_map(|i| [i; 4]).collect();
        let (pixels, w, h) = crop(&image, 3, Rect::from_min_max(pos2(1.0, 1.0), pos2(9.0, 9.0)));
        assert_eq!((w, h), (2, 1));
        assert_eq!(pixels, [4, 4, 4, 4, 5, 5, 5, 5]);
    }
}
