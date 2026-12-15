//! Cell centres, and headings between neighbours that hold across a grid's joined edges.

use crate::geometry::{Point, cell_layout};
use crate::maze::{Maze, Node, Wrap};

/// How far a layout repeats across and down, along the axes whose edges join: a neighbour across
/// a joined edge lies one span away from where it is drawn.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct Seam {
    across: Option<f32>,
    down: Option<f32>,
}

impl Seam {
    /// The spans of `maze`'s layout, from the cells' `polygons`, row by row.
    pub(crate) fn of(maze: &Maze, polygons: &[Vec<Point>]) -> Self {
        let (rows, cols, wrap) = (maze.rows(), maze.cols(), maze.wrap());
        let at = |row: usize, col: usize| centre(&polygons[row * cols + col]);
        // The layout repeats every `period` cells along an axis, so `len` cells span the distance
        // from the first cell to the one `period` before the end, stretched by `len / (len - period)`.
        let across = wrap
            .columns()
            .then(|| (at(0, cols - 1).0 - at(0, 0).0) * cols as f32 / (cols - 1) as f32);
        let period = Wrap::row_period(maze.unit_shape);
        let down = wrap
            .rows()
            .then(|| (at(rows - period, 0).1 - at(0, 0).1) * rows as f32 / (rows - period) as f32);
        Self { across, down }
    }

    /// The way from `from` to `to`, the short way round a joined edge.
    pub(crate) fn fold(&self, from: Point, to: Point) -> Point {
        let fold = |delta: f32, span: Option<f32>| match span {
            Some(span) if span > 0.0 => delta - span * (delta / span).round(),
            _ => delta,
        };
        (fold(to.0 - from.0, self.across), fold(to.1 - from.1, self.down))
    }

    /// `point` brought into the first span, so points one span apart come out the same.
    pub(crate) fn wrapped(&self, (x, y): Point) -> Point {
        let wrap = |value: f32, span: Option<f32>| match span {
            Some(span) if span > 0.0 => value.rem_euclid(span),
            _ => value,
        };
        (wrap(x, self.across), wrap(y, self.down))
    }

    /// How far to move what is drawn at `to` so it lies beside `from`.
    pub(crate) fn shift(&self, from: Point, to: Point) -> Point {
        let (dx, dy) = self.fold(from, to);
        (from.0 + dx - to.0, from.1 + dy - to.1)
    }
}

/// The middle of a polygon's corners.
pub(crate) fn centre(corners: &[Point]) -> Point {
    let sum = corners.iter().fold((0.0, 0.0), |sum, p| (sum.0 + p.0, sum.1 + p.1));
    let count = corners.len().max(1) as f32;
    (sum.0 / count, sum.1 / count)
}

/// Where each cell's centre lies, laid out at zoom 1.
#[derive(Debug, Clone, Default)]
pub(crate) struct Centres {
    cols: usize,
    points: Vec<Point>,
    seam: Seam,
}

impl Centres {
    pub(crate) fn of(maze: &Maze) -> Self {
        let (_, polygons) = cell_layout(maze.unit_shape, maze.rows(), maze.cols(), 1.0);
        Self {
            cols: maze.cols(),
            points: polygons.iter().map(|corners| centre(corners)).collect(),
            seam: Seam::of(maze, &polygons),
        }
    }

    pub(crate) fn at(&self, node: Node) -> Point {
        self.points[node.row * self.cols + node.col]
    }

    /// The heading from `a` to its neighbour `b`, in radians, the short way round a joined edge.
    pub(crate) fn heading(&self, a: Node, b: Node) -> f32 {
        let (dx, dy) = self.seam.fold(self.at(a), self.at(b));
        dy.atan2(dx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::wrapped_blank;
    use crate::geometry::walls::{maze_walls, outlines};
    use crate::maze::{OPEN, UnitShape};
    use std::f32::consts::PI;

    fn open(shape: UnitShape, wrap: Wrap) -> Maze {
        let mut maze = wrapped_blank(shape, 8, 9, wrap, 1.0).unwrap();
        maze.data.iter_mut().flatten().for_each(|cell| *cell = OPEN);
        maze
    }

    #[test]
    fn a_step_over_the_seam_heads_the_short_way() {
        let maze = open(UnitShape::Square, Wrap::Both);
        let (centres, factory) = (Centres::of(&maze), maze.factory());
        let at = |row, col| factory.at(row, col).unwrap();
        let left = centres.heading(at(2, 0), at(2, 8));
        assert!((left.abs() - PI).abs() < 0.01, "{left}");
        assert!(centres.heading(at(2, 8), at(2, 0)).abs() < 0.01);
        let up = centres.heading(at(0, 3), at(7, 3));
        assert!((up + PI / 2.0).abs() < 0.01, "{up}");
    }

    #[test]
    fn neighbours_over_the_seam_lie_one_span_away() {
        for shape in [UnitShape::Square, UnitShape::Hexagon, UnitShape::Triangle] {
            let maze = open(shape, Wrap::Both);
            let (_, polygons) = cell_layout(shape, maze.rows(), maze.cols(), 1.0);
            let seam = Seam::of(&maze, &polygons);
            let factory = maze.factory();
            let cols = maze.cols();
            let near = |a: Node, b: Node| {
                let (dx, dy) =
                    seam.fold(centre(&polygons[a.row * cols + a.col]), centre(&polygons[b.row * cols + b.col]));
                (dx * dx + dy * dy).sqrt()
            };
            let inner = near(factory.at(4, 4).unwrap(), factory.at(4, 5).unwrap());
            for (row, col) in (0..maze.rows()).flat_map(|row| (0..cols).map(move |col| (row, col))) {
                let node = factory.at(row, col).unwrap();
                for next in node.neighbours_iter(&shape) {
                    assert!(near(node, next) < inner * 1.8, "{shape} {node:?} {next:?}");
                }
            }
        }
    }

    #[test]
    fn thin_walls_stay_open_across_the_seam() {
        let maze = open(UnitShape::Square, Wrap::Horizontal);
        let walls = maze_walls(&maze, &outlines(&maze, 1.0), 1.0);
        assert!(!walls.is_empty());
        assert!(walls.iter().all(|&(a, b)| (a.1 - b.1).abs() < 0.01), "only the top and bottom are walled");
        for shape in [UnitShape::Square, UnitShape::Hexagon, UnitShape::Triangle] {
            let torus = open(shape, Wrap::Both);
            let walls = maze_walls(&torus, &outlines(&torus, 1.0), 1.0);
            assert!(walls.is_empty(), "{shape}: {walls:?}");
        }
    }
}
