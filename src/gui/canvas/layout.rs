//! Where things are: cells in maze units and on screen, floors, zoom, and the cell under a point.

use super::*;

impl Canvas {
    /// The middle of a cell, in maze coordinates.
    pub(in crate::gui) fn centre_of(&self, node: Node) -> Point {
        self.centres[node.row * self.maze.cols() + node.col]
    }

    pub(in crate::gui) fn node(&self, row: usize, col: usize) -> Option<Node> {
        self.maze.factory().at(row, col)
    }

    /// The maze's size in maze units, before zooming.
    pub(in crate::gui) fn extent(&self) -> Vec2 {
        self.size
    }

    pub(in crate::gui) fn fit(&mut self) {
        self.follow_fit = true;
    }

    /// The floor shown alone, if one is.
    pub(in crate::gui) fn floor(&self) -> Option<usize> {
        self.floor.filter(|&floor| floor < self.maze.floors() && self.maze.floors() > 1)
    }

    /// Shows only `floor`, fitted to the window, or every floor; a maze of one floor shows it all.
    pub(in crate::gui) fn show_floor(&mut self, floor: Option<usize>) {
        let floor = floor.filter(|&floor| floor < self.maze.floors() && self.maze.floors() > 1);
        if floor != self.floor() {
            self.floor = floor;
            self.follow_fit = true;
        }
    }

    /// The part of the maze in view, in maze units: one floor's cells, or the whole maze.
    pub(super) fn focus(&self) -> Rect {
        let whole = Rect::from_min_size(Pos2::ZERO, self.size);
        let Some(floor) = self.floor() else { return whole };
        let cols = self.maze.cols();
        let points = self
            .maze
            .floor_rows(floor)
            .flat_map(|row| (0..cols).map(move |col| row * cols + col))
            .flat_map(|index| self.polygons[index].iter());
        let mut rect = Rect::NOTHING;
        for &(x, y) in points {
            rect.extend_with(egui::pos2(x, y));
        }
        if rect.is_positive() { rect } else { whole }
    }

    /// How far the same cell lies from one floor to the next, in maze units.
    pub(super) fn floor_step(&self) -> Vec2 {
        let cols = self.maze.cols();
        let band = self.maze.floor_band();
        let (a, b) = (0, band * cols);
        match (self.centres.get(a), self.centres.get(b)) {
            (Some(a), Some(b)) => vec2(b.0 - a.0, b.1 - a.1),
            _ => Vec2::ZERO,
        }
    }

    #[cfg(test)]
    pub(in crate::gui) fn scale(&self) -> f32 {
        self.view.scale
    }

    /// The zoom as people read it: 1 draws a typical cell `CELL_UNIT` points across, whatever the
    /// shape. Shapes lay out in units of their own, so `scale` alone would differ between them.
    pub(in crate::gui) fn zoom(&self) -> f32 {
        self.view.scale * self.cell_size / CELL_UNIT
    }

    /// Where the whole maze is drawn, in a canvas covering `area`.
    pub(in crate::gui) fn maze_rect(&self, area: Rect) -> Rect {
        Rect::from_min_size(area.min + self.view.offset, self.size * self.view.scale)
    }

    /// Where a cell's middle is drawn, in a canvas whose corner is at `origin`.
    #[cfg(test)]
    pub(in crate::gui) fn screen_of(&self, origin: Pos2, node: Node) -> Pos2 {
        self.to_screen(origin, self.centre_of(node))
    }

    /// Where a cell's corners are drawn, as a highlight follows them.
    #[cfg(test)]
    pub(in crate::gui) fn screen_corners(&self, origin: Pos2, node: Node) -> Vec<Pos2> {
        let index = node.row * self.maze.cols() + node.col;
        let corners = self.thin.as_ref().map_or(&self.shapes[index], |thin| &thin.outlines[index]);
        corners.iter().map(|&corner| self.to_screen(origin, corner)).collect()
    }

    /// How far from a cell's middle the cells next to it reach on screen, in points.
    pub(in crate::gui) fn neighbours_reach(&self, node: Node) -> f32 {
        let index = node.row * self.maze.cols() + node.col;
        let middle = centre(&self.polygons[index]);
        // A neighbour across a joined edge is drawn on the far side; it reaches as if beside.
        let seam = crate::geometry::centres::Seam::of(&self.maze, &self.polygons);
        let far = self.maze.grid().neighbours(index).into_iter().flat_map(|cell| {
            let (dx, dy) = seam.shift(middle, centre(&self.polygons[cell]));
            self.polygons[cell].iter().map(move |c| (c.0 + dx, c.1 + dy))
        });
        far.map(|c: Point| (c.0 - middle.0).hypot(c.1 - middle.1)).fold(0.0, f32::max) * self.view.scale
    }

    /// How far a cell reaches from its middle to its nearest side on screen, in points.
    pub(in crate::gui) fn room(&self, node: Node) -> f32 {
        let corners = &self.polygons[node.row * self.maze.cols() + node.col];
        distance_to(corners, centre(corners)) * self.view.scale
    }

    /// Row and column of the cell at a maze position, if it is part of the maze.
    pub(super) fn cell_at(&self, point: Point) -> Option<(usize, usize)> {
        let index = self.hit_grid.query(point, |i| self.polygons[i].as_slice())?;
        let (row, col) = (index / self.maze.cols(), index % self.maze.cols());
        let on_floor = self.floor().is_none_or(|floor| self.maze.floor_rows(floor).contains(&row));
        (on_floor && matches!(self.maze.data[row][col], OPEN | BLOCK)).then_some((row, col))
    }
}
