//! Tune: a popup over the map picture to pick road, water, wall and mud colours by clicking
//! points on it, with a live preview of how it reads.

use super::look;
use crate::cli::ColorScheme;
use crate::engine::{GroundMap, MapPoint, MapSettings, PickGround, RoadStyle};
use eframe::egui;
use image::RgbaImage;
use std::hash::{DefaultHasher, Hash, Hasher};

/// The most points kept of each ground; another drops the oldest.
const MOST_POINTS: usize = 32;
/// The longer side of the preview, in cells read at four pixels each.
const PREVIEW_CELLS: usize = 160;
/// How long, in seconds, the draft must stay unchanged before the preview is read again.
const SETTLE: f64 = 0.25;
/// The radius of a point's marker, in points; a click this near a marker removes it.
const MARKER: f32 = 5.0;
/// How far the picture zooms in.
const MOST_ZOOM: f32 = 16.0;

pub(super) struct MapTune {
    /// The settings being tuned, until Apply or Cancel; none while closed.
    draft: Option<MapSettings>,
    /// Which ground a click picks, in [`PickGround::ALL`].
    pub(super) ground: usize,
    /// Whether the preview shows what was read, rather than the picture.
    classified: bool,
    /// How far the picture is zoomed in, 1 showing it whole.
    zoom: f32,
    /// The middle of the view, as fractions of the picture.
    centre: egui::Pos2,
    /// What was read, for the draft it was read from.
    preview: Option<(u64, egui::TextureHandle)>,
    /// The draft last seen, and when it changed, so the preview waits for changes to settle.
    pending: (u64, f64),
    /// Where the picture was last drawn.
    pub(super) picture_rect: Option<egui::Rect>,
}

impl Default for MapTune {
    fn default() -> Self {
        Self {
            draft: None,
            ground: 0,
            classified: false,
            zoom: 1.0,
            centre: egui::pos2(0.5, 0.5),
            preview: None,
            pending: (0, 0.0),
            picture_rect: None,
        }
    }
}

fn key(settings: &MapSettings) -> u64 {
    let mut hasher = DefaultHasher::new();
    settings.hash(&mut hasher);
    hasher.finish()
}

/// The mean colour of the 3 × 3 pixels around `(x, y)`.
fn mean_color(picture: &RgbaImage, x: u32, y: u32) -> [u8; 3] {
    let mut sum = [0u32; 3];
    let mut count = 0;
    for ny in y.saturating_sub(1)..=(y + 1).min(picture.height() - 1) {
        for nx in x.saturating_sub(1)..=(x + 1).min(picture.width() - 1) {
            let [r, g, b, _] = picture.get_pixel(nx, ny).0;
            for (total, value) in sum.iter_mut().zip([r, g, b]) {
                *total += u32::from(value);
            }
            count += 1;
        }
    }
    sum.map(|total| (total / count) as u8)
}

fn color32([r, g, b, _]: [u8; 4]) -> egui::Color32 {
    egui::Color32::from_rgb(r, g, b)
}

impl MapTune {
    pub(super) fn is_open(&self) -> bool {
        self.draft.is_some()
    }

    /// Opens on a copy of `settings`.
    pub(super) fn open(&mut self, settings: &MapSettings) {
        *self = Self {
            draft: Some(settings.clone()),
            ..Self::default()
        };
    }

    /// Adds a point picked at `(x, y)` on `picture` for the chosen ground, or removes the point
    /// there if there is one within `near` pixels.
    pub(super) fn pick(&mut self, picture: &RgbaImage, (x, y): (u32, u32), near: f32) {
        let Some(draft) = &mut self.draft else { return };
        let close = |p: &MapPoint| {
            p.at.is_some_and(|(px, py)| (px as f32 - x as f32).hypot(py as f32 - y as f32) <= near)
        };
        if let Some(index) = draft.points.iter().position(close) {
            draft.points.remove(index);
            return;
        }
        let ground = PickGround::ALL[self.ground];
        if draft.points.iter().filter(|p| p.ground == ground).count() >= MOST_POINTS
            && let Some(oldest) = draft.points.iter().position(|p| p.ground == ground)
        {
            draft.points.remove(oldest);
        }
        draft.points.push(MapPoint {
            ground,
            at: Some((x, y)),
            color: mean_color(picture, x, y),
        });
    }

    /// Shows the popup while it is open; returns the tuned settings once applied.
    pub(super) fn show(
        &mut self,
        ctx: &egui::Context,
        scheme: &ColorScheme,
        picture: &RgbaImage,
        texture: egui::TextureId,
        rows: usize,
        cols: usize,
    ) -> Option<MapSettings> {
        let draft_key = key(self.draft.as_ref()?);
        let now = ctx.input(|i| i.time);
        if draft_key != self.pending.0 {
            self.pending = (draft_key, now);
        }
        self.read_preview(ctx, picture, rows, cols, now);
        let room = ctx.content_rect().size();
        let mut answer = None;
        egui::Modal::new(egui::Id::unique("map tune")).show(ctx, |ui| {
            let width = (room.x - 64.0).clamp(320.0, 960.0);
            ui.set_width(width);
            ui.strong("Tune the map");
            ui.weak(
                "Click the picture to pick a colour for the chosen ground; each pick matches that colour all over \
                 the picture. Click a marker to remove it. Scroll to zoom, drag to pan.",
            );
            ui.horizontal(|ui| {
                let names = PickGround::ALL.map(PickGround::title);
                if let Some(chosen) = look::segmented(ui, scheme, &names, self.ground) {
                    self.ground = chosen;
                }
                ui.checkbox(&mut self.classified, "Show what was read")
                    .on_hover_text("Roads white, water blue, parks and mud green, walls red");
            });
            let height = (room.y * 0.55).clamp(160.0, 640.0);
            self.picture_ui(ui, picture, texture, egui::vec2(width, height));
            let Some(draft) = &mut self.draft else { return };
            if draft.style == RoadStyle::Picked && draft.picked(PickGround::Road).next().is_none() {
                ui.colored_label(ui.visuals().warn_fg_color, "Roads is Picked: pick at least one road.");
            }
            let mut removed = None;
            for ground in PickGround::ALL {
                ui.horizontal_wrapped(|ui| {
                    ui.label(ground.title());
                    let points: Vec<_> = draft.points.iter().enumerate().filter(|(_, p)| p.ground == ground).collect();
                    for &(index, point) in &points {
                        let [r, g, b] = point.color;
                        let (rect, response) = ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::click());
                        ui.painter().rect_filled(rect, 2.0, egui::Color32::from_rgb(r, g, b));
                        let edge = egui::Stroke::new(1.5, color32(ground.color().0));
                        ui.painter().rect_stroke(rect, 2.0, edge, egui::StrokeKind::Inside);
                        if response
                            .on_hover_text(format!("#{r:02x}{g:02x}{b:02x}; click to remove"))
                            .clicked()
                        {
                            removed = Some(vec![index]);
                        }
                    }
                    if points.is_empty() {
                        ui.weak("none");
                    } else if ui.small_button("Clear").clicked() {
                        removed = Some(points.iter().map(|(index, _)| *index).collect());
                    }
                });
            }
            if let Some(mut indices) = removed {
                indices.sort_unstable();
                for index in indices.into_iter().rev() {
                    draft.points.remove(index);
                }
            }
            ui.add(egui::Slider::new(&mut draft.tolerance, 0..=120).text("Tolerance"))
                .on_hover_text("How far a colour may be from a picked or road colour and still be read as it");
            ui.horizontal(|ui| {
                if ui.button("Apply").clicked() {
                    answer = Some(true);
                }
                if ui.button("Cancel").clicked() || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                    answer = Some(false);
                }
            });
        });
        // Read the preview again once the draft has settled.
        if self.preview.as_ref().is_none_or(|(made, _)| *made != draft_key) {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(SETTLE));
        }
        match answer {
            Some(apply) => {
                let draft = self.draft.take();
                self.preview = None;
                draft.filter(|_| apply)
            }
            None => None,
        }
    }

    /// Reads the preview for the draft once it has not changed for [`SETTLE`] seconds.
    fn read_preview(&mut self, ctx: &egui::Context, picture: &RgbaImage, rows: usize, cols: usize, now: f64) {
        let Some(draft) = &self.draft else { return };
        let (draft_key, since) = self.pending;
        let fresh = self.preview.as_ref().is_some_and(|(made, _)| *made == draft_key);
        if fresh || (self.preview.is_some() && now - since < SETTLE) {
            return;
        }
        // About as fine as the grid, at most PREVIEW_CELLS along the longer side.
        let longer = rows.max(cols).max(1);
        let scale = (PREVIEW_CELLS as f32 / longer as f32).min(1.0);
        let (rows, cols) = (((rows as f32 * scale) as usize).max(1), ((cols as f32 * scale) as usize).max(1));
        let read = GroundMap::read(picture, rows, cols, draft).map(|map| map.picture());
        // An unreadable draft (no road colour) shows the picture dark.
        let shown = read.unwrap_or_else(|_| RgbaImage::from_pixel(1, 1, image::Rgba([40, 40, 40, 255])));
        let size = [shown.width() as usize, shown.height() as usize];
        let color = egui::ColorImage::from_rgba_unmultiplied(size, shown.as_raw());
        self.preview = Some((draft_key, ctx.load_texture("map tune preview", color, egui::TextureOptions::NEAREST)));
    }

    /// The picture, zoomed and panned, with the points as markers; a click picks.
    fn picture_ui(&mut self, ui: &mut egui::Ui, picture: &RgbaImage, texture: egui::TextureId, room: egui::Vec2) {
        let (area, response) = ui.allocate_exact_size(room, egui::Sense::click_and_drag());
        let aspect = picture.width() as f32 / picture.height() as f32;
        let fitted = if room.x / room.y > aspect {
            egui::vec2(room.y * aspect, room.y)
        } else {
            egui::vec2(room.x, room.x / aspect)
        };
        let rect = egui::Rect::from_center_size(area.center(), fitted);
        self.picture_rect = Some(rect);
        // Scroll zooms about the pointer; dragging pans.
        if let Some(pointer) = response.hover_pos() {
            let scroll = ui.input(|i| i.smooth_scroll_delta.y + i.zoom_delta().ln() * 200.0);
            if scroll != 0.0 {
                let before = self.to_picture(rect, pointer);
                self.zoom = (self.zoom * (scroll / 200.0).exp()).clamp(1.0, MOST_ZOOM);
                let after = self.to_picture(rect, pointer);
                self.centre += before - after;
            }
        }
        if response.dragged() {
            self.centre -= response.drag_delta() / rect.size() / self.zoom;
        }
        let half = 0.5 / self.zoom;
        self.centre = egui::pos2(self.centre.x.clamp(half, 1.0 - half), self.centre.y.clamp(half, 1.0 - half));
        let uv = egui::Rect::from_center_size(self.centre, egui::vec2(2.0 * half, 2.0 * half));
        let painter = ui.painter_at(area);
        let shown = match &self.preview {
            Some((_, preview)) if self.classified => preview.id(),
            _ => texture,
        };
        painter.image(shown, rect, uv, egui::Color32::WHITE);
        let Some(draft) = &self.draft else { return };
        let (w, h) = (picture.width() as f32, picture.height() as f32);
        let on_screen = |(x, y): (u32, u32)| {
            let fraction = egui::pos2((x as f32 + 0.5) / w, (y as f32 + 0.5) / h);
            rect.min + ((fraction - uv.min) / uv.size()) * rect.size()
        };
        for point in &draft.points {
            if let Some(at) = point.at.map(on_screen).filter(|at| rect.contains(*at)) {
                let [r, g, b] = point.color;
                let ring = egui::Stroke::new(2.0, color32(point.ground.color().0));
                painter.circle(at, MARKER, egui::Color32::from_rgb(r, g, b), ring);
                painter.circle_stroke(at, MARKER + 1.5, egui::Stroke::new(1.0, egui::Color32::BLACK));
            }
        }
        let response = response.on_hover_cursor(egui::CursorIcon::Crosshair);
        if response.clicked()
            && let Some(pointer) = response.interact_pointer_pos()
            && rect.contains(pointer)
        {
            let at = self.to_picture(rect, pointer);
            let x = ((at.x * w) as u32).min(picture.width() - 1);
            let y = ((at.y * h) as u32).min(picture.height() - 1);
            // A marker's radius on screen, in picture pixels.
            let near = MARKER * w / (rect.width() * self.zoom);
            self.pick(picture, (x, y), near);
        }
    }

    /// Where a point on screen falls on the picture, as fractions of it.
    fn to_picture(&self, rect: egui::Rect, at: egui::Pos2) -> egui::Pos2 {
        let half = 0.5 / self.zoom;
        let min = self.centre - egui::vec2(half, half);
        min + ((at - rect.min) / rect.size()) * (2.0 * half)
    }
}
