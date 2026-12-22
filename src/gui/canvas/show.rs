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

    /// A faint outline for each uncarved unit of a draft grid.
    pub(super) fn draw_draft_units(&self, painter: &egui::Painter, origin: Pos2) {
        let background = color(self.scheme.color_bg);
        let stroke = Stroke::new(1.0, mix(background, color(self.scheme.color_block), 0.28));
        for (index, polygon) in self.shapes.iter().enumerate() {
            if self.maze.data[index / self.maze.cols()][index % self.maze.cols()] != BLOCK || polygon.len() < 3 {
                continue;
            }
            let corners = polygon.iter().map(|&point| self.to_screen(origin, point)).collect();
            painter.add(Shape::closed_line(corners, stroke));
        }
    }

    /// Covers every floor but the one shown, and lays the open cells of the floor below it in
    /// the stack faintly over it.
    pub(super) fn draw_floor(&self, painter: &egui::Painter, area: Rect, floor: usize, width: f32) {
        let origin = area.min;
        let focus = self.focus();
        let shown = Rect::from_min_max(
            self.to_screen(origin, (focus.min.x, focus.min.y)),
            self.to_screen(origin, (focus.max.x, focus.max.y)),
        );
        let background = color(self.scheme.color_bg);
        painter.rect_filled(Rect::from_min_max(area.min, egui::pos2(area.max.x, shown.min.y)), 0.0, background);
        painter.rect_filled(Rect::from_min_max(egui::pos2(area.min.x, shown.max.y), area.max), 0.0, background);
        painter.rect_filled(
            Rect::from_min_max(egui::pos2(area.min.x, shown.min.y), egui::pos2(shown.min.x, shown.max.y)),
            0.0,
            background,
        );
        painter.rect_filled(
            Rect::from_min_max(egui::pos2(shown.max.x, shown.min.y), egui::pos2(area.max.x, shown.max.y)),
            0.0,
            background,
        );
        let Some(below) = floor.checked_sub(1) else { return };
        let cols = self.maze.cols();
        let rows = self.maze.floor_rows(below);
        if rows.len() * cols > GHOST_CELLS {
            return;
        }
        let step = self.floor_step();
        let ghost = color(self.scheme.color_open).gamma_multiply(GHOST_ALPHA);
        let mut mesh = Mesh::default();
        for row in rows {
            for col in 0..cols {
                if self.maze.data[row][col] != OPEN {
                    continue;
                }
                if self.walls_only {
                    if let Some(thin) = &self.thin {
                        let index = row * cols + col;
                        let stroke = egui::Stroke::new(
                            (width * self.view.scale).max(1.0),
                            self.fill_of(index).gamma_multiply(GHOST_ALPHA),
                        );
                        for &(a, b) in &thin.walls[index] {
                            painter.with_clip_rect(shown.intersect(area)).line_segment(
                                [
                                    self.to_screen(origin, (a.0 + step.x, a.1 + step.y)),
                                    self.to_screen(origin, (b.0 + step.x, b.1 + step.y)),
                                ],
                                stroke,
                            );
                        }
                    }
                    continue;
                }
                let corners = &self.shapes[row * cols + col];
                let first = mesh.vertices.len() as u32;
                for &(x, y) in corners {
                    mesh.colored_vertex(self.to_screen(origin, (x + step.x, y + step.y)), ghost);
                }
                for corner in 1..corners.len().saturating_sub(1) as u32 {
                    mesh.add_triangle(first, first + corner, first + corner + 1);
                }
            }
        }
        painter.with_clip_rect(shown.intersect(area)).add(Shape::mesh(mesh));
    }

    /// Draws the maze into the remaining space, handling pan, zoom and painting.
    pub(in crate::gui) fn show(&mut self, ui: &mut egui::Ui, options: &View) -> Pointed {
        self.set_walls_only(options.walls_only);
        self.set_thin(options.thin_walls || options.walls_only);
        let (area, response) = ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
        let described = self.describe(&options.pins);
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, &described));
        // No room at all unless a video is being framed.
        let focus = self.focus();
        let mut fitted = match options.margin {
            Some(margin) => Viewport::fit_with_margin(focus.size(), area.size(), margin),
            None => Viewport::fit(focus.size(), area.size()),
        };
        fitted.offset -= focus.min.to_vec2() * fitted.scale;
        if self.follow_fit {
            self.view = fitted;
        }

        let (touching, swiped) = self.navigate(ui, &response, area, fitted.scale, options);
        let pointer = response.hover_pos();
        let painter = ui.painter_at(area);
        self.paint_layers(&painter, area, options);
        let time = ui.input(|input| input.time);
        self.note_ends(&options.pins, time);
        if self.draw_pins(&painter, area.min, &options.pins, time) {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(33));
        }

        let hovered = pointer.and_then(|p| self.cell_under(area, p));
        let stroke_cancelled = touching && self.stroke.is_some();
        let (painted, stroke_ended) = self.paint_stroke(ui, &response, area, options.painting && !touching);
        Pointed {
            hovered,
            clicked: hovered.filter(|_| response.clicked() && !touching),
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

    /// The maze and everything over it but the pins, in order.
    fn paint_layers(&mut self, painter: &egui::Painter, area: Rect, options: &View) {
        painter.rect_filled(area, 0.0, color(self.scheme.color_bg));
        let lit = options.light.map(|light| self.lit(&options.effects, light, area.size()));
        let mesh = match &lit {
            Some(lit) => self.lit_mesh(area, lit),
            None => self.mesh(area),
        };
        painter.add(Shape::Mesh(mesh.clone()));
        if options.walls_only && options.draft {
            self.draw_draft_units(painter, area.min);
        }
        self.draw_snake(painter, &mesh, area.min);
        if let Some(walls) = self.walls_shape(area, options.wall_width, lit.as_ref()) {
            painter.add(Shape::Mesh(walls));
        }
        self.draw_bridges(painter, area.min);
        self.draw_stairs(painter, area.min);
        if let Some(floor) = self.floor() {
            self.draw_floor(painter, area, floor, options.wall_width);
        }
        if options.seam_marks {
            self.draw_seam_stubs(painter, area.min);
        }
        if options.perimeter {
            let inset = Vec2::splat(perimeter_inset(1.0));
            let corner = |world: Vec2| area.min + self.view.offset + world * self.view.scale;
            painter.rect_stroke(
                Rect::from_min_max(corner(inset), corner(self.size - inset)),
                0.0,
                Stroke::new(1.0, color(self.scheme.color_perimeter)),
                StrokeKind::Middle,
            );
        }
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
}
