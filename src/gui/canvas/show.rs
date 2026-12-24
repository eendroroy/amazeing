//! One frame of the canvas: input, pan and zoom, swipes, and painting everything in order.

use super::*;

impl Canvas {
    /// What a screen reader says of the canvas: the maze's shape and size, and where its ends are.
    pub(in crate::gui) fn describe(&self, pins: &[(Node, Pin)]) -> String {
        let (rows, cols) = (self.maze.rows(), self.maze.cols());
        let floors = self.maze.floors();
        let mut said = match floors {
            1 => text::canvas_one_floor(&self.maze.unit_shape, rows, cols),
            _ => text::canvas_floors(&self.maze.unit_shape, floors, self.maze.floor_height(), cols),
        };
        if let Some(floor) = self.floor() {
            said.push_str(&text::canvas_floor_shown(floor + 1));
        }
        for &(node, pin) in pins {
            let name = match pin {
                Pin::Start => text::canvas_start(),
                Pin::Goal => text::canvas_goal(),
            };
            match floors {
                1 => said.push_str(&text::canvas_end(name, node.row, node.col)),
                _ => said.push_str(&text::canvas_end_on_floor(
                    name,
                    self.maze.floor_of(node) + 1,
                    node.row % self.maze.floor_band(),
                    node.col,
                )),
            }
        }
        said
    }

    /// Draws the maze into the remaining space, handling pan, zoom and painting.
    pub(in crate::gui) fn show(&mut self, ui: &mut egui::Ui, options: &View) -> Pointed {
        // Text stands in for walls, however they are drawn.
        let walls = options.text.is_none();
        self.set_text(options.text.as_ref());
        self.set_walls_only(walls && options.walls_only);
        self.set_thin(walls && (options.thin_walls || options.walls_only));
        let (area, response) = ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
        let described = self.describe(&options.pins);
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, &described));
        // No room at all unless a video is being framed.
        let focus = self.scene(area).focus();
        let mut fitted = match options.margin {
            Some(margin) => Viewport::fit_with_margin(focus.size(), area.size(), margin),
            None => Viewport::fit(focus.size(), area.size()),
        };
        fitted.offset -= focus.min.to_vec2() * fitted.scale;
        if self.follow_fit {
            self.view = fitted;
        }

        let (touching, swiped) = self.navigate(ui, &response, area, fitted.scale, options);
        self.density = ui.ctx().pixels_per_point();
        self.detail = Some(Detail::of(self.cell_size * self.view.scale * self.density, self.detail));
        let pointer = response.hover_pos();
        let painter = ui.painter_at(area);
        if options.light.is_some() {
            self.refresh_effects(&options.effects);
        }
        self.with_cache(area, |scene, cache| draw::paint(scene, cache, &painter, options));
        let time = ui.input(|input| input.time);
        self.note_ends(&options.pins, time);
        if self.draw_pins(&painter, area.min, &options.pins, time) {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(33));
        }

        let hovered = pointer.and_then(|p| self.cell_under(area, p));
        // A finger that lifts is no longer over anything, so a tap is where it was, not where the pointer is.
        let clicked = response.interact_pointer_pos().filter(|_| response.clicked() && !touching);
        let clicked = clicked.and_then(|p| self.cell_under(area, p));
        let stroke_cancelled = touching && self.stroke.is_some();
        let (painted, stroke_ended) = self.paint_stroke(ui, &response, area, options.painting && !touching);
        Pointed {
            hovered,
            clicked,
            painted,
            stroke_ended,
            stroke_cancelled,
            swiped,
        }
    }

    /// Pans and zooms as the pointer or fingers ask, no further out than `least`. Whether two fingers are down, and
    /// the swipes made.
    fn navigate(
        &mut self,
        ui: &egui::Ui,
        response: &egui::Response,
        area: Rect,
        least: f32,
        options: &View,
    ) -> (bool, Vec<f32>) {
        // Two fingers pan and pinch the view, and never paint or pick a cell.
        let touch = ui
            .input(|i| i.multi_touch())
            .filter(|touch| area.contains(touch.center_pos) || response.dragged());
        if let Some(touch) = touch
            && !options.locked
        {
            self.view.offset += touch.translation_delta;
            if touch.zoom_delta != 1.0 {
                self.view.zoom_at(touch.zoom_delta, touch.center_pos - area.min, least);
            }
            self.follow_fit = false;
        }
        let touching = touch.is_some();
        let swiped = if options.swipes && !touching { self.swiped(response) } else { vec![] };
        let pans = if touching || options.swipes {
            false
        } else if options.painting {
            response.dragged_by(PointerButton::Secondary) || response.dragged_by(PointerButton::Middle)
        } else {
            response.dragged()
        };
        if pans && !options.locked {
            self.view.offset += response.drag_delta();
            self.follow_fit = false;
        }
        let pointer = response.hover_pos();
        if let Some(pointer) = pointer.filter(|_| !options.locked && !touching) {
            let factor = ui.input(|i| i.zoom_delta() * (i.smooth_scroll_delta().y * SCROLL_ZOOM).exp());
            if factor != 1.0 {
                self.view.zoom_at(factor, pointer - area.min, least);
                self.follow_fit = false;
            }
        }
        (touching, swiped)
    }

    /// A step each time a one-finger drag has crossed a cell, at least [`SWIPE_LEAST`] points, the way it went.
    pub(super) fn swiped(&mut self, response: &egui::Response) -> Vec<f32> {
        if response.drag_started() || !response.dragged() {
            self.swipe = Vec2::ZERO;
        }
        if !response.dragged() {
            return vec![];
        }
        self.swipe += response.drag_delta();
        let step = (self.cell_size * self.view.scale).max(SWIPE_LEAST);
        let mut steps = vec![];
        while self.swipe.length() >= step {
            let way = self.swipe.normalized();
            steps.push(way.y.atan2(way.x));
            self.swipe -= way * step;
        }
        steps
    }

    pub(super) fn cell_under(&self, area: Rect, pointer: Pos2) -> Option<(usize, usize)> {
        self.cell_at(self.view.to_world(pointer - area.min))
    }

    /// Cells crossed since the last frame while the primary button is held.
    pub(super) fn paint_stroke(
        &mut self,
        ui: &egui::Ui,
        response: &egui::Response,
        area: Rect,
        painting: bool,
    ) -> (Vec<(usize, usize)>, bool) {
        let down = painting && response.is_pointer_button_down_on() && ui.input(|i| i.pointer.primary_down());
        let Some(now) = response.interact_pointer_pos().filter(|_| down) else {
            // A press and release within one frame arrives only as a click.
            if painting && response.clicked() && self.stroke.is_none() {
                let cell = response.interact_pointer_pos().and_then(|p| self.cell_under(area, p));
                return (cell.into_iter().collect(), true);
            }
            return (vec![], self.stroke.take().is_some());
        };
        let from = self.stroke.replace(now).unwrap_or(now);
        let samples = (from.distance(now) / STROKE_SPACING).ceil().max(1.0) as usize;
        let mut cells: Vec<_> = (1..=samples)
            .filter_map(|i| self.cell_under(area, from.lerp(now, i as f32 / samples as f32)))
            .collect();
        cells.dedup();
        (cells, false)
    }
}
