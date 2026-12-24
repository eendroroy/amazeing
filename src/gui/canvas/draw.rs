//! Painting a [`Scene`]: the maze and everything over it but the pins.

use super::*;

/// Paints the maze and everything over it but the pins, in order.
pub(super) fn paint(scene: &Scene, cache: &mut MeshCache, painter: &egui::Painter, options: &View) {
    painter.rect_filled(scene.area, 0.0, color(scene.scheme.color_bg));
    let lit = options.light.map(|light| scene.lit(&options.effects, light, cache.world()));
    let mesh = match &lit {
        Some(lit) => scene.lit_mesh(cache, lit),
        None => scene.mesh(cache),
    };
    painter.add(Shape::Mesh(mesh.clone()));
    if options.walls_only && options.draft {
        scene.draw_draft_units(painter);
    }
    scene.draw_text(painter, lit.as_ref());
    // Under the snake, which crosses them.
    if options.seam_marks {
        scene.draw_seam_stubs(cache, painter);
    }
    scene.draw_sides(painter, options.wall_width);
    scene.draw_snake(cache, painter, &mesh);
    if let Some(walls) = scene.walls(cache, options.wall_width, lit.as_ref()) {
        painter.add(Shape::Mesh(walls));
    }
    scene.draw_bridges(cache, painter);
    scene.draw_stairs(cache, painter);
    if let Some(floor) = scene.floor {
        scene.draw_floor(painter, floor, options.wall_width);
    }
    if options.perimeter && scene.text.is_none() {
        scene.draw_perimeter(painter);
    }
}

impl Scene<'_> {
    /// A faint outline for each uncarved unit of a draft grid.
    fn draw_draft_units(&self, painter: &egui::Painter) {
        let background = color(self.scheme.color_bg);
        let stroke = Stroke::new(1.0, mix(background, color(self.scheme.color_block), 0.28));
        for (index, polygon) in self.shapes.iter().enumerate() {
            if self.maze.data[index / self.maze.cols()][index % self.maze.cols()] != BLOCK || polygon.len() < 3 {
                continue;
            }
            let corners = polygon.iter().map(|&point| self.to_screen(point)).collect();
            painter.add(Shape::closed_line(corners, stroke));
        }
    }

    /// Lines across the sides of each bridge that face the tunnel under it, when walls are blocks.
    pub(super) fn draw_bridges(&self, cache: &mut MeshCache, painter: &egui::Painter) {
        if self.thin.is_some() {
            return;
        }
        let sides = cache.bridges(self.maze, self.polygons);
        let Some(&(a, b)) = sides.first() else { return };
        let cell = (b.0 - a.0).hypot(b.1 - a.1) * self.view.scale;
        let stroke =
            egui::Stroke::new((cell * crate::geometry::centres::BRIDGE_WIDTH).max(1.0), color(self.scheme.color_block));
        for &(from, to) in sides {
            painter.line_segment([self.to_screen(from), self.to_screen(to)], stroke);
        }
    }

    /// A triangle at both ends of each stair, a colour per stair, pointing toward the floor it
    /// leads to, so the two ends can be matched.
    pub(super) fn draw_stairs(&self, cache: &mut MeshCache, painter: &egui::Painter) {
        for mark in cache.stairs(self.maze, self.polygons) {
            let paint = super::color(crate::geometry::centres::pair_color(mark.pair));
            let points = mark.points.iter().map(|&point| self.to_screen(point)).collect();
            painter.add(egui::Shape::convex_polygon(points, paint, egui::Stroke::NONE));
        }
    }

    /// Covers every floor but the one shown, and lays the open cells of the floor below it in
    /// the stack faintly over it.
    fn draw_floor(&self, painter: &egui::Painter, floor: usize, width: f32) {
        let area = self.area;
        let focus = self.focus();
        let shown =
            Rect::from_min_max(self.to_screen((focus.min.x, focus.min.y)), self.to_screen((focus.max.x, focus.max.y)));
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
                    if let Some(thin) = self.thin {
                        let index = row * cols + col;
                        let stroke = egui::Stroke::new(
                            (width * self.view.scale).max(1.0),
                            self.fill_of(index).gamma_multiply(GHOST_ALPHA),
                        );
                        for &(a, b) in &thin.walls[index] {
                            painter.with_clip_rect(shown.intersect(area)).line_segment(
                                [
                                    self.to_screen((a.0 + step.x, a.1 + step.y)),
                                    self.to_screen((b.0 + step.x, b.1 + step.y)),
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
                    mesh.colored_vertex(self.to_screen((x + step.x, y + step.y)), ghost);
                }
                for corner in 1..corners.len().saturating_sub(1) as u32 {
                    mesh.add_triangle(first, first + corner, first + corner + 1);
                }
            }
        }
        painter.with_clip_rect(shown.intersect(area)).add(Shape::mesh(mesh));
    }

    /// Marks each passage across a joined edge with a bar on both sides, a colour per passage,
    /// so the two openings that lead into each other can be matched.
    pub(super) fn draw_seam_stubs(&self, cache: &mut MeshCache, painter: &egui::Painter) {
        for stub in cache.stubs(self.maze, self.polygons) {
            let paint = super::color(crate::geometry::centres::pair_color(stub.pair));
            let (from, to) = (self.to_screen(stub.from), self.to_screen(stub.to));
            let width = ((to - from).length() * 0.45).clamp(1.5, 8.0);
            painter.line_segment([from, to], egui::Stroke::new(width, paint));
            painter.circle_filled(to, width * 0.8, paint);
        }
    }

    /// A line around the whole grid.
    fn draw_perimeter(&self, painter: &egui::Painter) {
        let inset = perimeter_inset(1.0);
        painter.rect_stroke(
            Rect::from_min_max(
                self.to_screen((inset, inset)),
                self.to_screen((self.size.x - inset, self.size.y - inset)),
            ),
            0.0,
            Stroke::new(1.0, color(self.scheme.color_perimeter)),
            StrokeKind::Middle,
        );
    }
}
