//! Cell centres, and headings between neighbours that hold across a grid's joined edges.

use crate::geometry::{Point, cell_layout};
use crate::maze::{Maze, Node, Wrap};
use crate::util::edges;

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

    /// How far apart two points lie, the short way round a joined edge.
    pub(crate) fn distance(&self, a: Point, b: Point) -> f32 {
        let (dx, dy) = self.fold(a, b);
        dx.hypot(dy)
    }

    /// How much of a push along `way`, as [`Seam::fold`] gives it, is left on each axis: all of it, but none halfway
    /// round, where what comes from both sides meets and cancels out.
    pub(crate) fn meeting(&self, way: Point) -> Point {
        let left = |delta: f32, span: Option<f32>| match span {
            Some(span) if span > 0.0 => 1.0 - (2.0 * delta / span).abs().min(1.0).powi(8),
            _ => 1.0,
        };
        (left(way.0, self.across), left(way.1, self.down))
    }

    /// `point` brought into the first span, so points one span apart come out the same.
    pub(super) fn wrapped(&self, (x, y): Point) -> Point {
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

    pub(super) fn at(&self, node: Node) -> Point {
        self.points[node.row * self.cols + node.col]
    }

    /// The heading from `a` to its neighbour `b`, in radians, the short way round a joined edge.
    pub(crate) fn heading(&self, a: Node, b: Node) -> f32 {
        let (dx, dy) = self.seam.fold(self.at(a), self.at(b));
        dy.atan2(dx)
    }
}

/// One end of a stair: a triangle in the cell, pointing up the stack (toward the next floor, lower
/// in the grid) at the end that climbs and down at the other. Both ends share `pair`.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct StairMark {
    pub(crate) pair: usize,
    pub(crate) points: [Point; 3],
}

/// A mark at both ends of every stair of `maze` in use, from the cells' `polygons`.
pub(crate) fn stair_marks(maze: &Maze, polygons: &[Vec<Point>]) -> Vec<StairMark> {
    let cols = maze.cols();
    let mut marks = vec![];
    for (pair, (lower, upper)) in maze.live_stairs().enumerate() {
        for (node, climbs) in [(lower, true), (upper, false)] {
            let Some(polygon) = polygons.get(node.row * cols + node.col) else {
                continue;
            };
            let (x, y) = centre(polygon);
            let reach = polygon.iter().map(|p| (p.0 - x).hypot(p.1 - y)).fold(f32::MAX, f32::min) * 0.5;
            // The next floor lies further down the grid: the climbing end points down the page.
            let sign = if climbs { 1.0 } else { -1.0 };
            let points = [
                (x, y + sign * reach),
                (x - reach * 0.87, y - sign * reach * 0.5),
                (x + reach * 0.87, y - sign * reach * 0.5),
            ];
            marks.push(StairMark { pair, points });
        }
    }
    marks
}

/// One side of a passage across a joined edge: a short bar across where the cell meets the edge,
/// pointing straight out over it. Both sides of a passage share `pair`, so they can share a colour.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Stub {
    pub(crate) pair: usize,
    pub(crate) from: Point,
    pub(crate) to: Point,
}

/// How long a stub is, as a share of the step between the two cells' centres.
const STUB_REACH: f32 = 0.5;

/// The stubs of every passage of `maze` that crosses a joined edge, from the cells' `polygons`.
/// Pairs are numbered along the left edge, then the top.
pub(crate) fn seam_stubs(maze: &Maze, polygons: &[Vec<Point>]) -> Vec<Stub> {
    let wrap = maze.wrap();
    if wrap == Wrap::None {
        return vec![];
    }
    let (rows, cols) = (maze.rows(), maze.cols());
    let (seam, factory) = (Seam::of(maze, polygons), maze.factory());
    let mid = |index: usize| centre(&polygons[index]);
    // Every crossing has a cell in the first column or, on a torus, the first row.
    let left = (0..rows).map(|row| (row, 0));
    let top = (0..cols).filter(|_| wrap.rows()).map(|col| (0, col));
    let mut seen = std::collections::HashSet::new();
    let mut stubs = vec![];
    for node in left.chain(top).filter_map(|(row, col)| factory.at(row, col)) {
        if maze[node] != crate::maze::OPEN {
            continue;
        }
        let here = node.row * cols + node.col;
        for next in node.neighbours_open_iter(maze, &maze.unit_shape) {
            let there = next.row * cols + next.col;
            let (a, b) = (mid(here), mid(there));
            let (dx, dy) = seam.fold(a, b);
            let crosses = (a.0 + dx - b.0).abs() + (a.1 + dy - b.1).abs() > 0.01;
            if !crosses || !seen.insert((here.min(there), here.max(there))) {
                continue;
            }
            let pair = seen.len() - 1;
            // Straight out across the edge crossed, however slanted the step itself is.
            let (across, down) = ((a.0 + dx - b.0).abs() > 0.01, (a.1 + dy - b.1).abs() > 0.01);
            let reach = dx.hypot(dy) * STUB_REACH;
            for (from, (dx, dy)) in [(a, (dx, dy)), (b, seam.fold(b, a))] {
                let edge = (from.0 + dx / 2.0, from.1 + dy / 2.0);
                let out = (if across { dx.signum() } else { 0.0 }, if down { dy.signum() } else { 0.0 });
                let length = out.0.hypot(out.1);
                // Half inside, half out, so it shows even where the picture ends at the edge.
                let half = (out.0 / length * reach / 2.0, out.1 / length * reach / 2.0);
                let (from, to) = ((edge.0 - half.0, edge.1 - half.1), (edge.0 + half.0, edge.1 + half.1));
                stubs.push(Stub { pair, from, to });
            }
        }
    }
    stubs
}

/// The colour of pair `pair`'s stubs, as `0xRRGGBB`: hues spread by the golden ratio, so pairs
/// numbered close together differ, bright enough to read on light and dark themes.
pub(crate) fn pair_color(pair: usize) -> u32 {
    let hue = (pair as f32 * 0.618_034).fract() * 6.0;
    let (value, saturation) = (0.9, 0.8);
    let chroma = value * saturation;
    let x = chroma * (1.0 - (hue % 2.0 - 1.0).abs());
    let (r, g, b) = match hue as u32 {
        0 => (chroma, x, 0.0),
        1 => (x, chroma, 0.0),
        2 => (0.0, chroma, x),
        3 => (0.0, x, chroma),
        4 => (x, 0.0, chroma),
        _ => (chroma, 0.0, x),
    };
    let byte = |channel: f32| ((channel + value - chroma) * 255.0).round() as u32;
    (byte(r) << 16) | (byte(g) << 8) | byte(b)
}

/// How thick the lines across a bridge's sides are, as a share of a cell.
pub(crate) const BRIDGE_WIDTH: f32 = 0.12;

/// How far in from a bridge's sides its rails lie when walls are blocks, as a share of the way to
/// its middle: the gaps between block cells would hide them on the sides.
pub(crate) const BRIDGE_INSET: f32 = 0.3;

/// The two sides of each standing bridge that face its tunnel, and on hexagons the sides its walls close beside
/// the tunnel's ends, from the cells' `polygons` (or outlines), drawn as walls so the passage over the bridge
/// reads as closed to the one under it; moved `inset` of the way toward the middle of their cell.
pub(crate) fn bridge_sides(maze: &Maze, polygons: &[Vec<Point>], inset: f32) -> Vec<(Point, Point)> {
    let corners = |node: Node| &polygons[node.row * maze.cols() + node.col][..];
    let mut sides = vec![];
    for (bridge, axis) in maze.crossings() {
        if maze.live(bridge).is_none() || corners(bridge).len() < 3 {
            continue;
        }
        let (x, y) = axis.drawn();
        sides.extend([(-x, -y), (x, y)].map(|toward| side_facing(corners(bridge), toward, inset)));
        for (end, beside) in maze.parted_by(bridge) {
            let (from, to) = (centre(corners(end)), centre(corners(beside)));
            sides.push(side_facing(corners(end), (to.0 - from.0, to.1 - from.1), inset));
        }
    }
    sides
}

/// The side of a cell whose middle lies farthest `toward` a direction, moved `inset` of the way to the cell's middle.
fn side_facing(corners: &[Point], toward: Point, inset: f32) -> (Point, Point) {
    let middle = centre(corners);
    let reach =
        |(p, q): &(Point, Point)| ((p.0 + q.0) / 2.0 - middle.0) * toward.0 + ((p.1 + q.1) / 2.0 - middle.1) * toward.1;
    let (p, q) = edges(corners)
        .max_by(|a, b| reach(a).total_cmp(&reach(b)))
        .expect("a cell has sides");
    let (mx, my) = ((p.0 + q.0) / 2.0, (p.1 + q.1) / 2.0);
    let (dx, dy) = ((middle.0 - mx) * inset, (middle.1 - my) * inset);
    ((p.0 + dx, p.1 + dy), (q.0 + dx, q.1 + dy))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::wrapped_blank;
    use crate::geometry::walls::{maze_walls, outlines};
    use crate::maze::{OPEN, UnitShape};
    use std::f32::consts::PI;

    fn contains(corners: &[Point], (x, y): Point) -> bool {
        let mut inside = false;
        for i in 0..corners.len() {
            let ((ax, ay), (bx, by)) = (corners[i], corners[(i + 1) % corners.len()]);
            if (ay > y) != (by > y) && x < ax + (y - ay) / (by - ay) * (bx - ax) {
                inside = !inside;
            }
        }
        inside
    }

    fn open(shape: UnitShape, wrap: Wrap) -> Maze {
        let mut maze = wrapped_blank(shape, 8, 9, wrap, 1.0).unwrap();
        maze.data.iter_mut().flatten().for_each(|cell| *cell = OPEN);
        maze
    }

    #[test]
    fn each_passage_over_the_seam_has_two_stubs_pointing_out() {
        assert!(seam_stubs(&open(UnitShape::Square, Wrap::None), &[]).is_empty());
        for shape in [UnitShape::Square, UnitShape::Hexagon, UnitShape::Triangle] {
            for wrap in [Wrap::Horizontal, Wrap::Both] {
                let maze = open(shape, wrap);
                let (_, polygons) = cell_layout(shape, maze.rows(), maze.cols(), 1.0);
                let stubs = seam_stubs(&maze, &polygons);
                assert!(!stubs.is_empty() && stubs.len().is_multiple_of(2), "{shape} {wrap}");
                for pair in stubs.chunks(2) {
                    assert_eq!(pair[0].pair, pair[1].pair);
                    for stub in pair {
                        // Each reaches out past the grid's edge.
                        // It starts beside the cell and ends in no cell at all.
                        let within = |p: Point| polygons.iter().any(|corners| contains(corners, p));
                        assert!(!within(stub.to), "{shape} {wrap} {stub:?}");
                        let step = (stub.to.0 - stub.from.0).hypot(stub.to.1 - stub.from.1);
                        assert!(step > 1.0, "{shape} {wrap} {stub:?}");
                    }
                }
            }
        }
        // A closed cell has no passage to mark.
        let mut maze = open(UnitShape::Square, Wrap::Horizontal);
        let (_, polygons) = cell_layout(UnitShape::Square, maze.rows(), maze.cols(), 1.0);
        let before = seam_stubs(&maze, &polygons).len();
        maze.data[3][0] = crate::maze::BLOCK;
        assert_eq!(seam_stubs(&maze, &polygons).len(), before - 2);
        let colors: std::collections::HashSet<u32> = (0..12).map(pair_color).collect();
        assert_eq!(colors.len(), 12, "neighbouring pairs differ");
        assert_eq!(pair_color(0), 0xe52e2e);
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
