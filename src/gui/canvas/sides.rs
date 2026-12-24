//! The sides of rooms the mouse has just come to know, lit for a moment where they are.

use super::*;

/// Narrower on screen than this, in points, a cell has room for one stroke of a side alone.
const ROOM_FOR_ALL: f32 = 9.0;

/// A side of a room the mouse has just seen for the first time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::gui) struct SeenSide {
    /// The cell the side takes up, between two rooms.
    pub(in crate::gui) cell: Node,
    /// The cell of the room it was seen from.
    pub(in crate::gui) from: Node,
    pub(in crate::gui) wall: bool,
}

/// How the sides just seen show.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::gui) struct SideLook {
    /// How long each shows.
    pub(in crate::gui) seconds: f32,
    pub(in crate::gui) strength: f32,
    /// Whether they only fade, and never swell.
    pub(in crate::gui) still: bool,
}

/// The sides seen of late, each with when on the motion clock, and how they show if they do.
#[derive(Default)]
pub(super) struct Sides {
    pub(super) seen: Vec<(SeenSide, f32)>,
    look: Option<SideLook>,
}

impl Canvas {
    /// Lights `sides` from now on.
    pub(in crate::gui) fn see(&mut self, sides: impl IntoIterator<Item = SeenSide>) {
        let now = self.motion();
        self.sides.seen.extend(sides.into_iter().map(|side| (side, now)));
    }

    /// Takes back those of the sides at `cells`, or all of them.
    pub(in crate::gui) fn unsee(&mut self, cells: Option<&[Node]>) {
        self.sides
            .seen
            .retain(|(side, _)| cells.is_some_and(|cells| !cells.contains(&side.cell)));
    }

    /// How the sides just seen show from now on; not at all without a look. Forgets those that are over.
    pub(in crate::gui) fn show_sides(&mut self, look: Option<SideLook>) {
        let now = self.motion();
        let seconds = look.map_or(0.0, |look| look.seconds);
        self.sides.look = look;
        self.sides.seen.retain(|&(_, born)| now - born < seconds);
    }

    /// Whether a side just seen still shows.
    pub(in crate::gui) fn lights_sides(&self) -> bool {
        self.sides.look.is_some() && !self.sides.seen.is_empty()
    }

    #[cfg(test)]
    pub(in crate::gui) fn sides_seen(&self) -> Vec<SeenSide> {
        self.sides.seen.iter().map(|&(side, _)| side).collect()
    }
}

impl Scene<'_> {
    /// Lights the sides just seen: a wall is outlined, an opening has its two jambs lit and its middle left clear. Under
    /// the mouse, over its rooms.
    pub(super) fn draw_sides(&self, painter: &egui::Painter, wall_width: f32) {
        let Some(look) = self.sides.look.filter(|_| self.text.is_none()) else {
            return;
        };
        let mut mesh = Mesh::default();
        for &(side, born) in &self.sides.seen {
            let Some((shown, swell)) = effects::side(self.run.motion() - born, look.seconds, look.still) else {
                continue;
            };
            let paint = self
                .side_paint()
                .gamma_multiply((effects::SIDE_PEAK * look.strength).min(1.0) * shown);
            for (a, b, width) in self.strokes(side, wall_width) {
                bar(&mut mesh, a, b, width * swell, paint);
            }
        }
        if !mesh.is_empty() {
            painter.add(Shape::mesh(mesh));
        }
    }

    /// The accent, or the lighter one, whichever stands out more from what it is drawn over.
    pub(super) fn side_paint(&self) -> Color32 {
        let under = if self.thin.is_some() || self.walls_only {
            self.scheme.color_bg
        } else {
            self.scheme.color_block
        };
        let accent = crate::gui::look::accent(self.scheme);
        let [r, g, b] = effects::lighter([accent.r(), accent.g(), accent.b()]);
        let told = |paint: &Color32| cli::contrast(crate::gui::look::packed(*paint), under);
        [accent, Color32::from_rgb(r, g, b)]
            .into_iter()
            .max_by(|a, b| told(a).total_cmp(&told(b)))
            .unwrap_or(accent)
    }

    /// The strokes of a side on screen, each from one end to the other and how wide.
    fn strokes(&self, side: SeenSide, wall_width: f32) -> Vec<(Pos2, Pos2, f32)> {
        let cols = self.maze.cols();
        let at = |node: Node| self.centres[node.row * cols + node.col];
        let (middle, room) = (self.to_screen(at(side.cell)), self.to_screen(at(side.from)));
        let (step, pitch) = (middle - room, (middle - room).length());
        if pitch <= 0.0 {
            return vec![];
        }
        let away = step / pitch;
        let across = away.rot90();
        let cell = self.cell_size * self.view.scale;
        let roomy = cell >= ROOM_FOR_ALL;
        let width = (cell * effects::SIDE_WIDTH).clamp(1.0, 4.0);
        // Inside the walls' cells, whose edges are half a cell from their middles; thin walls run along those edges.
        let thin = self.thin.is_some().then(|| (wall_width * self.view.scale).max(1.0));
        let half = thin.map_or(cell / 2.0, |line| (pitch - line) / 2.0);
        let edge = half - width / 2.0;
        let line = |a: Vec2, b: Vec2| (middle + a, middle + b, width);
        let end = edge - width / 2.0;
        match (side.wall, roomy) {
            (true, true) => {
                let corner = |x: f32, y: f32| away * (edge * x) + across * (edge * y);
                let corners = [corner(-1.0, -1.0), corner(-1.0, 1.0), corner(1.0, 1.0), corner(1.0, -1.0)];
                (0..4).map(|i| line(corners[i], corners[(i + 1) % 4])).collect()
            }
            // Its face to the room.
            (true, false) => vec![line(away * -edge - across * end, away * -edge + across * end)],
            (false, _) => {
                // On the pillars beside the opening, where it ends.
                let jamb = |to: f32| {
                    let off = across * ((pitch - edge) * to);
                    line(off - away * end, off + away * end)
                };
                if roomy { vec![jamb(-1.0), jamb(1.0)] } else { vec![jamb(1.0)] }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two rooms with `between` them, `cell` points a cell.
    fn rooms(between: i8, cell: f32) -> (Canvas, SeenSide) {
        let mut maze = Maze::new(UnitShape::Square, 3, 5, BLOCK);
        (maze.data[1][1], maze.data[1][2], maze.data[1][3]) = (OPEN, between, OPEN);
        let mut canvas = Canvas::new(maze, &ColorScheme::default());
        canvas.view = Viewport {
            scale: cell / canvas.cell_size,
            offset: Vec2::ZERO,
        };
        let side = SeenSide {
            cell: canvas.node(1, 2).unwrap(),
            from: canvas.node(1, 1).unwrap(),
            wall: between == BLOCK,
        };
        (canvas, side)
    }

    /// The boxes the strokes of the side cover, and its own cell's, in points.
    fn covered(canvas: &Canvas, side: SeenSide) -> (Vec<Rect>, Rect) {
        let scene = canvas.scene(Rect::from_min_size(Pos2::ZERO, Vec2::splat(600.0)));
        let strokes = scene.strokes(side, 0.1);
        let boxes = strokes
            .iter()
            .map(|&(a, b, width)| Rect::from_two_pos(a, b).expand(width / 2.0))
            .collect();
        let middle = scene.to_screen(canvas.centre_of(side.cell));
        (boxes, Rect::from_center_size(middle, Vec2::splat(canvas.cell_size * canvas.view.scale)))
    }

    #[test]
    fn a_wall_is_outlined_and_an_opening_lit_beside_its_clear_middle() {
        let (canvas, side) = rooms(BLOCK, 20.0);
        let (boxes, cell) = covered(&canvas, side);
        assert_eq!(boxes.len(), 4);
        assert!(boxes.iter().all(|edge| cell.expand(0.1).contains_rect(*edge)), "inside the wall: {boxes:?}");
        assert!(!boxes.iter().any(|edge| edge.contains(cell.center())));

        let (canvas, side) = rooms(OPEN, 20.0);
        let (boxes, cell) = covered(&canvas, side);
        assert_eq!(boxes.len(), 2);
        for jamb in &boxes {
            assert!(!jamb.intersects(cell.shrink(0.5)), "the opening stays clear: {jamb:?} in {cell:?}");
            assert!(jamb.height() < jamb.width(), "along the way through");
        }
    }

    #[test]
    fn a_small_cell_has_one_stroke_across_the_way_for_a_wall_and_along_it_for_an_opening() {
        for thin in [false, true] {
            let size = |between| {
                let (mut canvas, side) = rooms(between, 5.0);
                canvas.set_thin(thin);
                let (boxes, _) = covered(&canvas, side);
                assert_eq!(boxes.len(), 1, "thin {thin}");
                boxes[0].size()
            };
            let (wall, opening) = (size(BLOCK), size(OPEN));
            assert!(wall.y > wall.x && opening.x > opening.y, "thin {thin}: {wall:?} {opening:?}");
        }
    }

    #[test]
    fn a_side_stands_out_in_every_theme() {
        for (name, scheme) in crate::gui::themes::all() {
            for (thin, under) in [(false, scheme.color_block), (true, scheme.color_bg)] {
                let mut canvas = Canvas::new(Maze::new(UnitShape::Square, 3, 3, OPEN), scheme);
                canvas.set_thin(thin);
                let paint = canvas.scene(Rect::EVERYTHING).side_paint();
                let told = cli::contrast(crate::gui::look::packed(paint), under);
                assert!(told >= 2.0, "{name}, thin {thin}: {told:.2}");
            }
        }
    }

    #[test]
    fn a_side_shows_for_its_time_and_only_with_a_look() {
        let (mut canvas, side) = rooms(BLOCK, 20.0);
        let look = |still| SideLook {
            seconds: 0.5,
            strength: 1.0,
            still,
        };
        canvas.set_clock(1.0);
        canvas.see([side]);
        assert!(!canvas.lights_sides(), "nothing shows without a look");
        canvas.show_sides(Some(look(false)));
        assert!(canvas.lights_sides());
        canvas.set_clock(1.6);
        canvas.show_sides(Some(look(false)));
        assert!(!canvas.lights_sides() && canvas.sides_seen().is_empty(), "it is over");
        for age in [0.0, 0.1, 0.4] {
            let (shown, swell) = effects::side(age, 0.5, false).unwrap();
            assert_eq!(effects::side(age, 0.5, true), Some((shown, 1.0)), "Calm fades alike, and holds its width");
            assert!(swell >= 1.0);
        }
    }
}
