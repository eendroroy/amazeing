//! Thin walls: passages drawn as cells grown until they meet, and walls as lines between them.

use crate::geometry::centres::{Seam, centre};
use crate::geometry::polygon::shift_edges;
use crate::geometry::{BORDER, Point, factory_for};
use crate::maze::{Maze, OPEN, Topology, Wrap};
use std::collections::HashMap;

/// A straight piece of wall, from one end to the other.
pub(crate) type Segment = (Point, Point);

/// The outline of every cell of `maze`'s grid at `zoom`, with the gap between cells closed, row
/// by row; empty where a place has no cell. An edge that faces a neighbour moves out to halfway
/// across the gap, and any other moves out by half of [`BORDER`].
pub(crate) fn outlines(maze: &Maze, zoom: f32) -> Vec<Vec<Point>> {
    let (rows, cols) = (maze.rows(), maze.cols());
    let factory = factory_for(maze.unit_shape, zoom);
    let polygons: Vec<Vec<Point>> = (0..rows * cols)
        .map(|i| factory.polygon_in(i / cols, i % cols, rows, cols))
        .collect();
    let grid = maze.grid();
    let gap = factory.b();
    let seam = Seam::of(maze, &polygons);
    // A layout's own tiles end at its edges; across joined edges cells are grown to meet instead.
    let tiles = |row, col| factory.tile_in(row, col, rows, cols).filter(|_| maze.wrap() == Wrap::None);
    let mut outlines: Vec<Vec<Point>> = (0..rows * cols)
        .map(|i| match tiles(i / cols, i % cols) {
            Some(tile) => tile,
            None if polygons[i].is_empty() => vec![],
            None => meet(&polygons, i, &grid.neighbours(i), &seam, gap),
        })
        .collect();
    // Tiles the layout gives already meet; worked-out outlines can miss each other's corners.
    if tiles(0, 0).is_none() {
        weld(&mut outlines, gap * 0.2, &seam);
    }
    outlines
        .into_iter()
        .map(|outline| outline.into_iter().map(snap).collect())
        .collect()
}

/// Moves corners of different cells that lie within `reach` of each other to one point between
/// them. Where a layout's gaps are of uneven width, the lines halfway across them do not all
/// cross where several cells meet, and each cell's corner would land a little apart from the
/// others', leaving a pinhole.
///
/// Across joined edges, corners are compared and moved the short way round, as `seam` says.
fn weld(outlines: &mut [Vec<Point>], reach: f32, seam: &Seam) {
    let corners: Vec<(usize, Point)> = outlines
        .iter()
        .enumerate()
        .flat_map(|(cell, outline)| outline.iter().map(move |&point| (cell, point)))
        .collect();
    let key = |point: Point| {
        let (x, y) = seam.wrapped(point);
        ((x / reach).floor() as i64, (y / reach).floor() as i64)
    };
    let mut buckets: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
    for (index, &(_, point)) in corners.iter().enumerate() {
        buckets.entry(key(point)).or_default().push(index);
    }
    let mut leader: Vec<usize> = (0..corners.len()).collect();
    fn find(leader: &mut [usize], mut at: usize) -> usize {
        while leader[at] != at {
            leader[at] = leader[leader[at]];
            at = leader[at];
        }
        at
    }
    for (index, &(cell, point)) in corners.iter().enumerate() {
        let (bx, by) = key(point);
        for near in (-1..=1).flat_map(|dx| (-1..=1).map(move |dy| (bx + dx, by + dy))) {
            for &other in buckets.get(&near).into_iter().flatten() {
                let (other_cell, other_point) = corners[other];
                if other_cell != cell && distance((0.0, 0.0), seam.fold(point, other_point)) <= reach {
                    let (a, b) = (find(&mut leader, index), find(&mut leader, other));
                    leader[a] = b;
                }
            }
        }
    }
    // Each group's corners are summed as offsets from its first corner, the short way round.
    let mut sums: HashMap<usize, (Point, f32, f32, f32)> = HashMap::new();
    for (index, &(_, point)) in corners.iter().enumerate() {
        let sum = sums.entry(find(&mut leader, index)).or_insert((point, 0.0, 0.0, 0.0));
        let (dx, dy) = seam.fold(sum.0, point);
        *sum = (sum.0, sum.1 + dx, sum.2 + dy, sum.3 + 1.0);
    }
    let mut index = 0;
    for outline in outlines.iter_mut() {
        for point in outline.iter_mut() {
            let (anchor, x, y, count) = sums[&find(&mut leader, index)];
            let meeting = (anchor.0 + x / count, anchor.1 + y / count);
            let (dx, dy) = seam.fold(*point, meeting);
            *point = (point.0 + dx, point.1 + dy);
            index += 1;
        }
    }
}

/// Rounds a corner to a 64th of a pixel, so that neighbours worked out separately share it
/// exactly. Corners that differ by rounding error leave a hairline between cells where an edge
/// falls on a row of pixels.
fn snap((x, y): Point) -> Point {
    ((x * 64.0).round() / 64.0, (y * 64.0).round() / 64.0)
}

/// `cell`'s polygon with each edge moved out to halfway across the gap to the neighbour it faces.
fn meet(polygons: &[Vec<Point>], cell: usize, neighbours: &[usize], seam: &Seam, gap: f32) -> Vec<Point> {
    let corners = &polygons[cell];
    let here = centre(corners);
    let facing: Vec<(Segment, Point)> = neighbours
        .iter()
        .flat_map(|&next| {
            let (dx, dy) = seam.shift(here, centre(&polygons[next]));
            let moved = move |(x, y): Point| (x + dx, y + dy);
            sides(&polygons[next]).map(move |((a, b), normal)| ((moved(a), moved(b)), normal))
        })
        .collect();
    let shifts: Vec<f32> = sides(corners)
        .map(|((a, b), normal)| {
            let length = distance(a, b);
            let along = ((b.0 - a.0) / length, (b.1 - a.1) / length);
            let out = |p: Point| (p.0 - a.0) * normal.0 + (p.1 - a.1) * normal.1;
            let at = |p: Point| (p.0 - a.0) * along.0 + (p.1 - a.1) * along.1;
            facing
                .iter()
                .filter(|&&((c, d), other)| {
                    let opposite = normal.0 * other.0 + normal.1 * other.1 < -0.99;
                    let across = (out(c) + out(d)) / 2.0;
                    let level = (out(c) - out(d)).abs() < gap * 0.05;
                    let beside = at(c).max(at(d)).min(length) - at(c).min(at(d)).max(0.0) > length * 0.1;
                    opposite && level && beside && across > 0.0 && across < gap * 2.5
                })
                .map(|&((c, d), _)| (out(c) + out(d)) / 4.0)
                .reduce(f32::min)
                .unwrap_or(gap / 2.0)
        })
        .collect();
    shift_edges(corners, |i| -shifts[i])
}

/// How thick a wall is drawn by default, in pixels at zoom 1.
pub(crate) const WALL_WIDTH: f32 = BORDER * 0.6;
/// The thinnest and thickest walls that may be asked for, in pixels at zoom 1.
pub(crate) const WALL_WIDTHS: std::ops::RangeInclusive<f32> = 0.5..=10.0;

/// How far apart two edges may be and still count as shared, at `zoom`.
fn tolerance(zoom: f32) -> f32 {
    BORDER * 0.05 * zoom
}

/// The shortest wall drawn on its own, at `zoom`. Where a layout leaves gaps of uneven width, as
/// the octagon-and-square one does, neighbouring outlines miss each other's corners by a little,
/// and shorter pieces that join no other are only those slivers.
fn least_wall(zoom: f32) -> f32 {
    BORDER * 0.2 * zoom
}

/// The stretches of `cell`'s outline that no neighbour for which `covers` holds shares. A
/// neighbour across a joined edge is moved by `seam` to lie beside the cell.
pub(crate) fn cell_walls(
    outlines: &[Vec<Point>],
    neighbours: &[usize],
    cell: usize,
    covers: impl Fn(usize) -> bool,
    seam: &Seam,
    zoom: f32,
) -> Vec<Segment> {
    let (eps, least) = (tolerance(zoom), least_wall(zoom));
    let here = centre(&outlines[cell]);
    let facing: Vec<Segment> = neighbours
        .iter()
        .filter(|&&next| covers(next))
        .flat_map(|&next| {
            let (dx, dy) = seam.shift(here, centre(&outlines[next]));
            let moved = move |(x, y): Point| (x + dx, y + dy);
            edges(&outlines[next]).map(move |(a, b)| (moved(a), moved(b)))
        })
        .collect();
    let mut walls = vec![];
    for (a, b) in edges(&outlines[cell]) {
        let length = distance(a, b);
        if length <= eps {
            continue;
        }
        let along = ((b.0 - a.0) / length, (b.1 - a.1) / length);
        let off = |p: Point| (p.0 - a.0) * along.1 - (p.1 - a.1) * along.0;
        let at = |p: Point| (p.0 - a.0) * along.0 + (p.1 - a.1) * along.1;
        // The stretches of this edge that facing edges lie on.
        let mut shared: Vec<(f32, f32)> = facing
            .iter()
            .filter(|&&(c, d)| off(c).abs() <= eps && off(d).abs() <= eps)
            .map(|&(c, d)| (at(c).min(at(d)).max(0.0), at(c).max(at(d)).min(length)))
            .filter(|(from, to)| to > from)
            .collect();
        shared.sort_by(|x, y| x.0.total_cmp(&y.0));
        let point = |t: f32| (a.0 + along.0 * t, a.1 + along.1 * t);
        let mut start = 0.0;
        for (from, to) in shared {
            if from - start > eps {
                walls.push((point(start), point(from)));
            }
            start = f32::max(start, to);
        }
        if length - start > eps {
            walls.push((point(start), point(length)));
        }
    }
    let joined = |p: Point, q: Point| distance(p, q) <= eps;
    let count = walls.len();
    (0..count)
        .filter(|&i| {
            let (a, b) = walls[i];
            let (before, after) = (walls[(i + count - 1) % count], walls[(i + 1) % count]);
            distance(a, b) > least || (count > 1 && (joined(before.1, a) || joined(b, after.0)))
        })
        .map(|i| walls[i])
        .collect()
}

/// Every wall of the maze: the stretches of each open cell's outline that meet no open cell.
pub(crate) fn maze_walls(maze: &Maze, outlines: &[Vec<Point>], zoom: f32) -> Vec<Segment> {
    owned_walls(maze, outlines, zoom).into_iter().map(|(_, wall)| wall).collect()
}

/// Boundary segments paired with the passage cell that supplies their color.
pub(crate) fn owned_walls(maze: &Maze, outlines: &[Vec<Point>], zoom: f32) -> Vec<(usize, Segment)> {
    let cols = maze.cols();
    let open = |index: usize| maze.data[index / cols][index % cols] == OPEN && !outlines[index].is_empty();
    let seam = Seam::of(maze, outlines);
    (0..outlines.len())
        .filter(|&index| open(index))
        .flat_map(|index| {
            cell_walls(outlines, &touching(maze, index), index, open, &seam, zoom)
                .into_iter()
                .map(move |wall| (index, wall))
        })
        .collect()
}

/// The cells beside `cell` that a step from it reaches directly: a bridge and the ends of the
/// tunnel under it are beside each other, but walled off.
pub(crate) fn touching(maze: &Maze, cell: usize) -> Vec<usize> {
    let cols = maze.cols();
    let neighbours = maze.grid().neighbours(cell);
    let Some(node) = maze.factory().at(cell / cols, cell % cols) else {
        return neighbours;
    };
    neighbours
        .into_iter()
        .filter(|&next| {
            let beside = maze.factory().at(next / cols, next % cols);
            beside.is_some_and(|beside| maze.step_through(node, beside) == Some(beside))
        })
        .collect()
}

fn distance(a: Point, b: Point) -> f32 {
    ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt()
}

/// The edges of a polygon, each from one corner to the next.
fn edges(corners: &[Point]) -> impl Iterator<Item = Segment> + '_ {
    (0..corners.len()).map(|i| (corners[i], corners[(i + 1) % corners.len()]))
}

/// The edges of a convex polygon, each with its unit normal pointing out of the polygon.
fn sides(corners: &[Point]) -> impl Iterator<Item = (Segment, Point)> + '_ {
    let n = corners.len() as f32;
    let centre = corners.iter().fold((0.0, 0.0), |s, p| (s.0 + p.0 / n, s.1 + p.1 / n));
    edges(corners).map(move |(a, b)| {
        let length = distance(a, b).max(f32::MIN_POSITIVE);
        let mut normal = ((b.1 - a.1) / length, (a.0 - b.0) / length);
        if normal.0 * (centre.0 - a.0) + normal.1 * (centre.1 - a.1) > 0.0 {
            normal = (-normal.0, -normal.1);
        }
        ((a, b), normal)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maze::{BLOCK, UnitShape, VOID};

    /// Shapes and sizes big enough to have cells with a full set of neighbours.
    fn grids() -> impl Iterator<Item = Maze> {
        UnitShape::ALL.into_iter().map(|shape| match shape {
            UnitShape::Penrose | UnitShape::AmmannBeenker => Maze::new(shape, 14, 14, OPEN),
            _ => Maze::new(shape, 8, 9, OPEN),
        })
    }

    /// The walls of cell `index`, found against the open cells of `maze`.
    fn walls_of(maze: &Maze, outlines: &[Vec<Point>], index: usize) -> Vec<Segment> {
        let cols = maze.cols();
        let open = |i: usize| maze.data[i / cols][i % cols] == OPEN && !outlines[i].is_empty();
        cell_walls(outlines, &maze.grid().neighbours(index), index, open, &Seam::default(), 1.0)
    }

    /// A point just off the middle of a wall, on the side away from `cell`'s middle.
    fn beyond(outline: &[Point], (a, b): Segment) -> Point {
        let n = outline.len() as f32;
        let centre = outline.iter().fold((0.0, 0.0), |s, p| (s.0 + p.0 / n, s.1 + p.1 / n));
        let middle = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
        let (dx, dy) = (middle.0 - centre.0, middle.1 - centre.1);
        let length = (dx * dx + dy * dy).sqrt();
        (middle.0 + dx / length * 0.5, middle.1 + dy / length * 0.5)
    }

    fn contains(corners: &[Point], (x, y): Point) -> bool {
        let mut inside = false;
        for ((ax, ay), (bx, by)) in edges(corners) {
            if (ay > y) != (by > y) && x < ax + (y - ay) / (by - ay) * (bx - ax) {
                inside = !inside;
            }
        }
        inside
    }

    #[test]
    fn neighbouring_outlines_meet_along_a_shared_edge() {
        for maze in grids() {
            let shape = maze.unit_shape;
            let outlines = outlines(&maze, 1.0);
            for index in 0..outlines.len() {
                for next in maze.grid().neighbours(index) {
                    if outlines[index].is_empty() || outlines[next].is_empty() {
                        continue;
                    }
                    let covered = cell_walls(&outlines, &[next], index, |_| true, &Seam::default(), 1.0);
                    let alone = cell_walls(&outlines, &[], index, |_| true, &Seam::default(), 1.0);
                    let length = |walls: &[Segment]| walls.iter().map(|&(a, b)| distance(a, b)).sum::<f32>();
                    assert!(length(&covered) < length(&alone) - 1.0, "{shape}: {index} and {next} do not meet");
                }
            }
        }
    }

    #[test]
    fn an_open_grid_has_walls_only_where_cells_lack_a_neighbour() {
        for maze in grids() {
            let shape = maze.unit_shape;
            let outlines = outlines(&maze, 1.0);
            for index in (0..outlines.len()).filter(|&i| !outlines[i].is_empty()) {
                for wall in walls_of(&maze, &outlines, index) {
                    // Past every wall there is no open cell, only the outside or a hole.
                    let past = beyond(&outlines[index], wall);
                    let reached = maze
                        .grid()
                        .neighbours(index)
                        .into_iter()
                        .find(|&n| contains(&outlines[n], past));
                    assert_eq!(reached, None, "{shape}: wall of {index} at {wall:?} borders {reached:?}");
                }
            }
        }
    }

    #[test]
    fn blocking_a_cell_walls_it_off_from_its_open_neighbours_only() {
        for mut maze in grids() {
            let shape = maze.unit_shape;
            let outlines = outlines(&maze, 1.0);
            let length = |walls: &[Segment]| walls.iter().map(|&(a, b)| distance(a, b)).sum::<f32>();
            let open_walls: Vec<f32> = (0..outlines.len()).map(|i| length(&walls_of(&maze, &outlines, i))).collect();
            let grid = maze.grid();
            let cell = (0..outlines.len())
                .filter(|&i| !outlines[i].is_empty())
                .max_by_key(|&i| grid.neighbours(i).iter().filter(|&&n| !outlines[n].is_empty()).count())
                .unwrap();
            let cols = maze.cols();
            maze.data[cell / cols][cell % cols] = BLOCK;
            let around = grid.neighbours(cell);
            for index in (0..outlines.len()).filter(|&i| i != cell && !outlines[i].is_empty()) {
                let walls = walls_of(&maze, &outlines, index);
                if around.contains(&index) {
                    assert!(length(&walls) > open_walls[index] + 1.0, "{shape}: {index} beside {cell} gained no wall");
                    assert!(walls.iter().any(|&w| contains(&outlines[cell], beyond(&outlines[index], w))), "{shape}");
                } else {
                    assert!(
                        (length(&walls) - open_walls[index]).abs() < 0.01,
                        "{shape}: {index} away from {cell} changed"
                    );
                }
            }
            let total = length(&maze_walls(&maze, &outlines, 1.0));
            assert!(total > open_walls.iter().sum::<f32>() - open_walls[cell] + 1.0, "{shape}");
            // A hole walls its neighbours off just as a wall cell does.
            maze.data[cell / cols][cell % cols] = VOID;
            assert!((length(&maze_walls(&maze, &outlines, 1.0)) - total).abs() < 0.01, "{shape}");
        }
    }
}
