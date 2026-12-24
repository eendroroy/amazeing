//! The start and goal pins, and the highlight that points out a newly placed one.

use super::*;

impl Canvas {
    /// Notes when the start or goal came to its cell, so that a new one can be pointed out.
    pub(super) fn note_ends(&mut self, pins: &[(Node, Pin)], time: f64) {
        let ends = pins.iter().filter(|(_, pin)| matches!(pin, Pin::Start | Pin::Goal));
        self.ends = ends
            .map(|&(node, pin)| {
                let seen = self.ends.iter().find(|&&(n, p, _)| (n, p) == (node, pin));
                (node, pin, seen.map_or(time, |&(_, _, since)| since))
            })
            .collect();
        let cols = self.maze.cols();
        let ends = [Pin::Start, Pin::Goal].map(|wanted| {
            let own = self.ends.iter().filter(|&&(_, pin, _)| pin == wanted);
            own.map(|(node, _, _)| node.row * cols + node.col).collect::<Vec<usize>>()
        });
        if self.halo.shown.len() != self.marks.len() || self.halo.ends != ends {
            self.refresh_halo(ends);
        }
    }

    /// Works out the cells around the start and the goal that Beacon's halo covers.
    pub(super) fn refresh_halo(&mut self, ends: [Vec<usize>; 2]) {
        let cols = self.maze.cols();
        let open = |cell: usize| {
            self.links(cell)
                .into_iter()
                .filter(|&next| self.maze.data[next / cols][next % cols] != BLOCK)
                .collect()
        };
        let shown = effects::halo(self.marks.len(), &ends[0], &ends[1], open);
        let cells = (0..shown.len()).filter(|&cell| shown[cell] > 0.0).collect();
        self.halo = Halo { shown, cells, ends };
    }

    /// Draws the pins at their cells' centres, outlined in black or white, whichever stands out
    /// from the theme's background, so that they read on any cell.
    ///
    /// A cell with room for a whole pin, outline and all, holds it. A smaller cell is filled in a
    /// lighter shade of the pin's colour instead, inside a border that shifts between that colour
    /// and black or white, so that it catches the eye without covering any other cell. For a moment
    /// after a start or goal comes to such a cell, a ring closes in on it and fades. Returns whether
    /// such a border is shifting and the canvas needs drawing again.
    pub(super) fn draw_pins(&self, painter: &egui::Painter, origin: Pos2, pins: &[(Node, Pin)], time: f64) -> bool {
        let edge = contrast(color(self.scheme.color_bg));
        let mut shifting = false;
        for &(node, pin) in pins {
            let index = node.row * self.maze.cols() + node.col;
            if self.room(node) * PIN_SHARE >= PIN_RADIUS + PIN_OUTLINE {
                let at = on_screen(self.view, origin, self.centre_of(node));
                self.draw_pin(painter, at, pin, PIN_RADIUS, edge);
            } else {
                self.draw_highlight(painter, origin, index, pin, edge, time);
                shifting = true;
                let since = self
                    .ends
                    .iter()
                    .find(|&&(n, p, _)| (n, p) == (node, pin))
                    .map(|&(_, _, since)| since);
                if let Some(age) = since.map(|since| time - since).filter(|&age| age < FLASH_TIME) {
                    let at = on_screen(self.view, origin, self.centre_of(node));
                    let settle = self.neighbours_reach(node) + RING_GAP;
                    draw_flash(painter, at, self.pin_color(pin), edge, settle, (age / FLASH_TIME) as f32);
                }
            }
        }
        shifting
    }

    /// The colour a pin is drawn in.
    pub(super) fn pin_color(&self, pin: Pin) -> Color32 {
        match pin {
            Pin::Start => color(self.scheme.color_source),
            Pin::Goal => color(self.scheme.color_destination),
        }
    }

    /// Draws a whole pin within `radius` of `at`, its outline reaching [`PIN_OUTLINE`] past it.
    pub(super) fn draw_pin(&self, painter: &egui::Painter, at: Pos2, pin: Pin, radius: f32, edge: Color32) {
        let paint = self.pin_color(pin);
        let outline = Stroke::new(1.5, edge);
        // A band whose outer side lies on `radius`, set on a wider band of the edge colour.
        let band = |width: f32| {
            let middle = radius - width / 2.0;
            painter.circle_stroke(at, middle, Stroke::new(width + 1.5, edge));
            painter.circle_stroke(at, middle, Stroke::new(width, paint));
        };
        match pin {
            Pin::Start => {
                painter.circle(at, radius, paint, outline);
            }
            Pin::Goal => {
                // A target: a ring and a dot, unlike the start's solid disc.
                band((radius * 0.4).max(2.0));
                painter.circle(at, radius * 0.35, paint, outline);
            }
        }
    }

    /// Fills a cell too small for its pin in a lighter shade of the pin's colour, inside a border
    /// that shifts between that colour and `edge` every [`SHIFT_PERIOD`] seconds. The border lies
    /// on the cell's sides and reaches no further than the gap around the cell.
    pub(super) fn draw_highlight(
        &self,
        painter: &egui::Painter,
        origin: Pos2,
        index: usize,
        pin: Pin,
        edge: Color32,
        time: f64,
    ) {
        let paint = self.pin_color(pin);
        let corners = self.thin.as_ref().map_or(&self.shapes[index], |thin| &thin.outlines[index]);
        let points: Vec<Pos2> = corners.iter().map(|&corner| on_screen(self.view, origin, corner)).collect();
        let mut mesh = Mesh::default();
        let light = shade(paint, &self.scheme);
        mesh.vertices.extend(points.iter().map(|&pos| epaint::Vertex {
            pos,
            uv: epaint::WHITE_UV,
            color: light,
        }));
        triangulate(self.scene(Rect::ZERO).is_ring_cell(index), 0, corners, &mut mesh.indices);
        painter.add(Shape::mesh(mesh));
        let phase = (time / SHIFT_PERIOD * std::f64::consts::TAU).sin() * 0.5 + 0.5;
        let border = mix(paint, edge, phase as f32);
        painter.add(Shape::closed_line(points, Stroke::new(1.5, border)));
    }
}
