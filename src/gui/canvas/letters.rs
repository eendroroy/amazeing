//! The text of a micromouse map, drawn over the cells in place of walls and passages.

use super::*;
use crate::micromouse::Pieces;

/// How wide a character is, in cells: a room is four characters and two cells wide.
const PITCH: f32 = 0.5;
/// The font sizes laid out, in points; smaller and larger text is one of them scaled, so zooming in does not fill the
/// font's picture.
const SIZES: (f32, f32) = (6.0, 64.0);
/// The narrowest a character may be, in points: walls of smaller text are drawn as lines, or parts of it would vanish.
const LEAST: f32 = 4.0;
/// How thick those lines are, in points.
const LINE: f32 = 1.0;
/// How far a room the mouse was in or has yet to see is coloured, from the background to its mark's colour.
pub(super) const TINT: f32 = 0.45;

impl Canvas {
    /// Shows a map's text instead of walls and passages, or those again.
    pub(super) fn set_text(&mut self, text: Option<&Arc<Pieces>>) {
        let same = match (&self.text, text) {
            (Some(shown), Some(text)) => Arc::ptr_eq(shown, text),
            (None, None) => true,
            _ => false,
        };
        if !same {
            self.text = text.cloned();
            self.cache.cells_changed();
        }
    }
}

impl Scene<'_> {
    /// A cell under the text: the background, or a tint of what the mouse marked there.
    pub(super) fn paper(&self, index: usize) -> Color32 {
        let background = color(self.scheme.color_bg);
        match self.marks[index] {
            None | Some(Mark::Open | Mark::Block | Mark::SnakeHead) => background,
            Some(mark @ (Mark::Source | Mark::Destination | Mark::Path)) => fill(self.scheme, OPEN, Some(mark)),
            Some(mark) => mix(background, fill(self.scheme, OPEN, Some(mark)), TINT),
        }
    }

    /// The colour of the text: that of walls or of passages, whichever stands out more from the background.
    fn print(&self) -> Color32 {
        let light = |colour: Color32| egui::Rgba::from(colour).intensity();
        let background = light(color(self.scheme.color_bg));
        let far = |colour: Color32| (light(colour) - background).abs();
        let (wall, open) = (color(self.scheme.color_block), color(self.scheme.color_open));
        if far(wall) >= far(open) { wall } else { open }
    }

    /// How far a cell's middle is from the next one's, in maze units; cells are drawn a little smaller.
    fn stride(&self) -> f32 {
        let first = self.centres.first().copied().unwrap_or_default();
        let beside = self
            .centres
            .get(1)
            .filter(|_| self.maze.cols() > 1)
            .map(|next| next.0 - first.0);
        let below = || self.centres.get(self.maze.cols()).map(|next| next.1 - first.1);
        beside.or_else(below).unwrap_or(self.cell_size)
    }

    /// The middle of the cell at a row and column that may lie outside the grid, in maze coordinates.
    fn spot(&self, row: i32, col: i32) -> Point {
        let (x, y) = self.centres.first().copied().unwrap_or_default();
        (x + col as f32 * self.stride(), y + row as f32 * self.stride())
    }

    /// The box around the text, in maze coordinates, if text is shown.
    pub(super) fn text_rect(&self) -> Option<Rect> {
        let text = self.text?;
        let (x, y) = self.spot(text.first.0, text.first.1);
        let stride = self.stride();
        let corner = Pos2::new(x - stride / 2.0, y - stride / 2.0);
        Some(Rect::from_min_size(corner, vec2(text.size.1 as f32, text.size.0 as f32) * stride))
    }

    /// Whether the mouse has yet to see what stands at a row and column.
    fn unseen(&self, row: i32, col: i32) -> bool {
        self.index_of(row, col)
            .is_some_and(|index| self.marks[index] == Some(Mark::Unseen))
    }

    fn index_of(&self, row: i32, col: i32) -> Option<usize> {
        let (row, col) = (usize::try_from(row).ok()?, usize::try_from(col).ok()?);
        (row < self.maze.rows() && col < self.maze.cols()).then(|| row * self.maze.cols() + col)
    }

    /// The colour of a piece of the text, with the light on it as on the cells.
    fn letter_colour(&self, (row, col): (i32, i32), print: Color32, lit: Option<&Lit>) -> Color32 {
        // A letter on a start or goal stands out from its colour.
        let marked = self.index_of(row, col).filter(|&index| self.marks[index].is_some());
        let plain = marked.map_or(print, |index| contrast(self.paper(index)));
        let centre = self.spot(row, col);
        match lit {
            Some(lit) if lit.touches(centre) => lit.colour(centre, plain),
            Some(lit) => toward(plain, lit.light.background, lit.ambient()),
            None => plain,
        }
    }

    /// The pieces of the text on their cells. What the mouse has not seen is left out.
    pub(super) fn draw_text(&self, painter: &egui::Painter, lit: Option<&Lit>) {
        let Some(text) = self.text else { return };
        let pitch = PITCH * self.stride() * self.view.scale;
        let print = self.print();
        let sight = painter.clip_rect().expand(4.0 * pitch);
        let pieces = text.at.iter().filter_map(|&(row, col, kind)| {
            let at = self.to_screen(self.spot(row, col));
            let shown = sight.contains(at) && !self.unseen(row, col);
            shown.then(|| (row, col, kind, at, self.letter_colour((row, col), print, lit)))
        });
        if pitch < LEAST {
            let mut lines = Mesh::default();
            for (row, col, _, at, colour) in pieces {
                let reach = match ((row - text.first.0) % 2, (col - text.first.1) % 2) {
                    (0, 1) => vec2(2.0 * pitch, 0.0),
                    (1, 0) => vec2(0.0, 2.0 * pitch),
                    (0, 0) => Vec2::ZERO,
                    // The rooms of a start and goal are coloured.
                    _ => continue,
                };
                let half = vec2(LINE, LINE) / 2.0;
                lines.add_colored_rect(Rect::from_min_max(at - reach - half, at + reach + half), colour);
            }
            painter.add(Shape::Mesh(Arc::new(lines)));
            return;
        }
        // Each piece is spread to the width of its cells, so that they meet at any zoom. A character is about 0.6 of
        // its font's size wide.
        let font = egui::FontId::monospace((pitch / 0.6).floor().clamp(SIZES.0, SIZES.1));
        let laid = |text: &str| painter.layout_no_wrap(text.to_owned(), font.clone(), Color32::PLACEHOLDER);
        let scale = pitch * 10.0 / laid("0000000000").size().x.max(f32::EPSILON);
        let kinds: Vec<(Arc<egui::Galley>, f32)> = text
            .kinds
            .iter()
            .map(|kind| {
                let mut shape = epaint::TextShape::new(Pos2::ZERO, laid(kind), Color32::PLACEHOLDER);
                shape.transform(egui::emath::TSTransform::from_scaling(scale));
                (shape.galley, kind.chars().count() as f32 * pitch)
            })
            .collect();
        painter.extend(pieces.map(|(_, _, kind, at, colour)| {
            let (galley, width) = &kinds[kind];
            let corner = at - vec2(*width, galley.size().y) / 2.0;
            Shape::Text(epaint::TextShape::new(corner, galley.clone(), colour).with_override_text_color(colour))
        }));
    }
}
