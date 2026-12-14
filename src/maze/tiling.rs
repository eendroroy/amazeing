//! Repeating tilings described by their polygons. Which cells are neighbours (those sharing an
//! edge, or part of one) is worked out from the polygons, so a new tiling only has to say where its cells are.
//!
//! Each tiling repeats on a rectangle. The cells of one rectangle are laid out as a block of
//! `block.0` rows and `block.1` columns of the maze grid. Lengths are in edges of the pattern,
//! and y points down.

use std::f64::consts::PI;
use std::sync::LazyLock;

pub type Corner = (f64, f64);

/// One period of a tiling.
pub struct Tiling {
    /// Rows and columns of the grid taken by one period.
    pub block: (usize, usize),
    /// Width and height of one period.
    pub period: (f64, f64),
    /// Pixels for one edge length at zoom 1.
    pub scale: f32,
    /// The corners of each cell of the period, row by row, going round it.
    cells: Vec<Vec<Corner>>,
    /// The neighbours of each cell, as row and column offsets, going round it.
    offsets: Vec<Vec<(isize, isize)>>,
}

impl Tiling {
    fn slot(&self, row: usize, col: usize) -> usize {
        row % self.block.0 * self.block.1 + col % self.block.1
    }

    /// The corners of the cell at `(row, col)`.
    pub fn corners(&self, row: usize, col: usize) -> impl Iterator<Item = Corner> + '_ {
        let shift = ((col / self.block.1) as f64 * self.period.0, (row / self.block.0) as f64 * self.period.1);
        self.cells[self.slot(row, col)]
            .iter()
            .map(move |&(x, y)| (x + shift.0, y + shift.1))
    }

    /// Offsets to the neighbours of the cell at `(row, col)`, in turning order.
    pub fn neighbours(&self, row: usize, col: usize) -> &[(isize, isize)] {
        &self.offsets[self.slot(row, col)]
    }

    /// The least x and y of any cell of the first period, and the greatest.
    pub fn bounds(&self) -> (Corner, Corner) {
        let all = || self.cells.iter().flatten();
        let fold = |start: f64, pick: fn(f64, f64) -> f64, of: fn(&Corner) -> f64| all().map(of).fold(start, pick);
        (
            (fold(f64::MAX, f64::min, |c| c.0), fold(f64::MAX, f64::min, |c| c.1)),
            (fold(f64::MIN, f64::max, |c| c.0), fold(f64::MIN, f64::max, |c| c.1)),
        )
    }
}

fn centroid(cell: &[Corner]) -> Corner {
    let sum = cell.iter().fold((0.0, 0.0), |sum, c| (sum.0 + c.0, sum.1 + c.1));
    (sum.0 / cell.len() as f64, sum.1 / cell.len() as f64)
}

fn same(a: Corner, b: Corner) -> bool {
    (a.0 - b.0).abs() < 1e-6 && (a.1 - b.1).abs() < 1e-6
}

fn moved(cell: &[Corner], x: f64, y: f64) -> Vec<Corner> {
    cell.iter().map(|c| (c.0 + x, c.1 + y)).collect()
}

/// `point` brought into the first period.
fn wrapped(point: Corner, period: Corner) -> Corner {
    let wrap = |value: f64, size: f64| {
        let inside = value.rem_euclid(size);
        if size - inside < 1e-6 { 0.0 } else { inside }
    };
    (wrap(point.0, period.0), wrap(point.1, period.1))
}

/// Keeps one of every set of cells that repeat each other, moved to have its centre in the
/// first period.
fn one_period(cells: Vec<Vec<Corner>>, period: Corner) -> Vec<Vec<Corner>> {
    let mut kept: Vec<(Corner, Vec<Corner>)> = vec![];
    for cell in cells {
        let centre = centroid(&cell);
        let inside = wrapped(centre, period);
        if !kept.iter().any(|(other, _)| same(*other, inside)) {
            kept.push((inside, moved(&cell, inside.0 - centre.0, inside.1 - centre.1)));
        }
    }
    kept.into_iter().map(|(_, cell)| cell).collect()
}

/// The cells of the period and of those around it.
fn surroundings(
    cells: &[Vec<Corner>],
    period: Corner,
) -> impl Iterator<Item = (usize, isize, isize, Vec<Corner>)> + '_ {
    (-2..=2).flat_map(move |dy: isize| {
        (-2..=2).flat_map(move |dx: isize| {
            cells
                .iter()
                .enumerate()
                .map(move |(i, cell)| (i, dx, dy, moved(cell, dx as f64 * period.0, dy as f64 * period.1)))
        })
    })
}

/// The part of `edge` that `other` runs along, as fractions of its length.
fn overlap(edge: (Corner, Corner), other: (Corner, Corner)) -> Option<(f64, f64)> {
    let (a, b) = edge;
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let off_line = |p: Corner| (dx * (p.1 - a.1) - dy * (p.0 - a.0)).abs() > 1e-6;
    if off_line(other.0) || off_line(other.1) {
        return None;
    }
    let along = |p: Corner| ((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx * dx + dy * dy);
    let (c, d) = (along(other.0), along(other.1));
    let (from, to) = (c.min(d).max(0.0), c.max(d).min(1.0));
    (to - from > 1e-6).then_some((from, to))
}

fn build(block: (usize, usize), period: Corner, scale: f32, cells: Vec<Vec<Corner>>) -> Tiling {
    let mut cells = one_period(cells, period);
    assert_eq!(cells.len(), block.0 * block.1, "a block must hold exactly one period");
    // Rows of the block from top to bottom, each from left to right.
    let key = |v: f64| (v * 1e4).round() as i64;
    cells.sort_by_key(|cell| {
        let c = centroid(cell);
        (key(c.1), key(c.0))
    });
    for row in cells.chunks_mut(block.1) {
        row.sort_by_key(|cell| {
            let c = centroid(cell);
            (key(c.0), key(c.1))
        });
    }

    let around: Vec<_> = surroundings(&cells, period).collect();
    let offsets = cells
        .iter()
        .enumerate()
        .map(|(at, cell)| {
            let centre = centroid(cell);
            let mut found: Vec<(f64, (isize, isize))> = vec![];
            for i in 0..cell.len() {
                let (a, b) = (cell[i], cell[(i + 1) % cell.len()]);
                let others = || around.iter().filter(|(other, dx, dy, _)| (*other, *dx, *dy) != (at, 0, 0));
                let mut add = |&(other, dx, dy, _): &(usize, isize, isize, Vec<Corner>), middle: Corner| {
                    let (row, col) = ((at / block.1) as isize, (at % block.1) as isize);
                    let offset = (
                        dy * block.0 as isize + (other / block.1) as isize - row,
                        dx * block.1 as isize + (other % block.1) as isize - col,
                    );
                    let angle = (middle.1 - centre.1).atan2(middle.0 - centre.0);
                    found.push((angle, offset));
                };
                let whole =
                    others().find(|(_, _, _, corners)| [a, b].iter().all(|&end| corners.iter().any(|&c| same(c, end))));
                if let Some(beside) = whole {
                    add(beside, ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0));
                } else {
                    // The edge is split between cells that each share a part of it.
                    let mut covered = 0.0;
                    for beside in others() {
                        let corners = &beside.3;
                        for j in 0..corners.len() {
                            if let Some((from, to)) = overlap((a, b), (corners[j], corners[(j + 1) % corners.len()])) {
                                covered += to - from;
                                let along = (from + to) / 2.0;
                                add(beside, (a.0 + (b.0 - a.0) * along, a.1 + (b.1 - a.1) * along));
                            }
                        }
                    }
                    assert!((covered - 1.0).abs() < 1e-6, "every edge of a tiling is shared");
                }
            }
            found.sort_by(|a, b| a.0.total_cmp(&b.0));
            found.into_iter().map(|(_, offset)| offset).collect()
        })
        .collect();
    Tiling {
        block,
        period,
        scale,
        cells,
        offsets,
    }
}

/// A polygon with a corner on the circle of `radius` at each of `count` angles from `first`.
fn regular(centre: Corner, radius: f64, count: usize, first: f64) -> Vec<Corner> {
    (0..count)
        .map(|i| {
            let angle = first + i as f64 * 2.0 * PI / count as f64;
            (centre.0 + radius * angle.cos(), centre.1 + radius * angle.sin())
        })
        .collect()
}

/// The unit triangles between the corners of `cells`, repeated over the plane.
fn unit_triangles(cells: &[Vec<Corner>], period: Corner) -> Vec<Vec<Corner>> {
    let mut points: Vec<Corner> = vec![];
    for (_, _, _, cell) in surroundings(cells, period) {
        for corner in cell {
            if !points.iter().any(|&p| same(p, corner)) {
                points.push(corner);
            }
        }
    }
    let unit = |a: Corner, b: Corner| ((a.0 - b.0).hypot(a.1 - b.1) - 1.0).abs() < 1e-6;
    // Only triangles reaching into the first period are needed.
    let near = |p: &Corner| p.0 > -2.0 && p.1 > -2.0 && p.0 < period.0 + 2.0 && p.1 < period.1 + 2.0;
    let points: Vec<Corner> = points.into_iter().filter(near).collect();
    let mut triangles = vec![];
    for (i, &a) in points.iter().enumerate() {
        let beside: Vec<Corner> = points[i + 1..].iter().copied().filter(|&b| unit(a, b)).collect();
        for (j, &b) in beside.iter().enumerate() {
            for &c in &beside[j + 1..] {
                if unit(b, c) {
                    let mut triangle = vec![a, b, c];
                    let centre = centroid(&triangle);
                    triangle.sort_by(|p, q| {
                        let angle = |c: &Corner| (c.1 - centre.1).atan2(c.0 - centre.0);
                        angle(p).total_cmp(&angle(q))
                    });
                    triangles.push(triangle);
                }
            }
        }
    }
    triangles
}

/// The tiling with a cell around every corner of `of`, joining the centres of the cells there.
fn dual(of: &Tiling, block: (usize, usize), scale: f32) -> Tiling {
    let period = of.period;
    let around: Vec<_> = surroundings(&of.cells, period).collect();
    let mut cells = vec![];
    let mut seen: Vec<Corner> = vec![];
    for &corner in of.cells.iter().flatten() {
        let inside = wrapped(corner, period);
        if seen.iter().any(|&other| same(other, inside)) {
            continue;
        }
        seen.push(inside);
        let mut centres: Vec<Corner> = around
            .iter()
            .filter(|(_, _, _, cell)| cell.iter().any(|&c| same(c, inside)))
            .map(|(_, _, _, cell)| centroid(cell))
            .collect();
        centres.sort_by(|p, q| {
            let angle = |c: &Corner| (c.1 - inside.1).atan2(c.0 - inside.0);
            angle(p).total_cmp(&angle(q))
        });
        cells.push(centres);
    }
    build(block, period, scale, cells)
}

/// Sides of an equilateral triangle: half the square root of three.
fn half_root_three() -> f64 {
    3f64.sqrt() / 2.0
}

/// Centres of a triangular lattice with spacing `d`, two to the rectangle `d` by `d * sqrt(3)`.
fn triangular_lattice(d: f64) -> ([Corner; 2], Corner) {
    let height = d * half_root_three();
    ([(0.0, 0.0), (d / 2.0, height)], (d, 2.0 * height))
}

/// Squares standing on the sides of a cell at `centre` that face 0, 60 and 120 degrees,
/// `apothem` away.
fn squares_around(centre: Corner, apothem: f64) -> impl Iterator<Item = Vec<Corner>> {
    (0..3).map(move |k| {
        let (sin, cos) = (k as f64 * PI / 3.0).sin_cos();
        [(apothem, -0.5), (apothem + 1.0, -0.5), (apothem + 1.0, 0.5), (apothem, 0.5)]
            .iter()
            .map(|&(x, y)| (centre.0 + x * cos - y * sin, centre.1 + x * sin + y * cos))
            .collect()
    })
}

pub static ELONGATED_TRIANGULAR: LazyLock<Tiling> = LazyLock::new(|| {
    let s = half_root_three();
    let period = (1.0, 2.0 + 2.0 * s);
    let mut cells = vec![];
    // A band of squares and a band of triangles, then the same again moved half an edge.
    for (band, x) in [(0.0, 0.0), (1.0 + s, 0.5)] {
        let (top, low) = (band + 1.0, band + 1.0 + s);
        cells.push(vec![(x, band), (x + 1.0, band), (x + 1.0, top), (x, top)]);
        cells.push(vec![(x, top), (x + 0.5, low), (x - 0.5, low)]);
        cells.push(vec![(x, top), (x + 1.0, top), (x + 0.5, low)]);
    }
    build((6, 1), period, 32.0, cells)
});

pub static TRIHEXAGONAL: LazyLock<Tiling> = LazyLock::new(|| {
    let (centres, period) = triangular_lattice(2.0);
    let hexagons: Vec<_> = centres.iter().map(|&c| regular(c, 1.0, 6, 0.0)).collect();
    let mut cells = unit_triangles(&hexagons, period);
    cells.extend(hexagons);
    build((3, 2), period, 32.0, cells)
});

pub static SNUB_SQUARE: LazyLock<Tiling> = LazyLock::new(|| {
    let side = (6f64.sqrt() + 2f64.sqrt()) / 2.0;
    let period = (side, side);
    // Squares turned 15 degrees one way and the other, with triangles between.
    let radius = 0.5f64.sqrt();
    let squares =
        vec![regular((0.0, 0.0), radius, 4, PI / 3.0), regular((side / 2.0, side / 2.0), radius, 4, PI / 6.0)];
    let mut cells = unit_triangles(&squares, period);
    cells.extend(squares);
    build((2, 3), period, 34.0, cells)
});

pub static RHOMBITRIHEXAGONAL: LazyLock<Tiling> = LazyLock::new(|| {
    let apothem = half_root_three();
    let (centres, period) = triangular_lattice(2.0 * apothem + 1.0);
    let mut cells: Vec<_> = centres.iter().map(|&c| regular(c, 1.0, 6, PI / 6.0)).collect();
    cells.extend(centres.iter().flat_map(|&c| squares_around(c, apothem)));
    cells.extend(unit_triangles(&cells, period));
    build((4, 3), period, 30.0, cells)
});

pub static SNUB_HEXAGONAL: LazyLock<Tiling> = LazyLock::new(|| {
    // A triangular lattice in which every seventh point is the middle of a hexagon; turned so
    // that those middles line up across.
    let turn = -(half_root_three() / 2.5).atan();
    let point = |i: i32, j: i32| {
        let (x, y) = (f64::from(i) + f64::from(j) / 2.0, f64::from(j) * half_root_three());
        (x * turn.cos() - y * turn.sin(), x * turn.sin() + y * turn.cos())
    };
    let middle = |i: i32, j: i32| (i + 5 * j).rem_euclid(7) == 0;
    let (_, period) = triangular_lattice(7f64.sqrt());
    let mut cells = vec![];
    for i in -12..=12 {
        for j in -12..=12 {
            if middle(i, j) {
                cells.push(regular(point(i, j), 1.0, 6, turn));
            }
            for triangle in [[(i, j), (i + 1, j), (i, j + 1)], [(i + 1, j), (i + 1, j + 1), (i, j + 1)]] {
                if triangle.iter().all(|&(a, b)| !middle(a, b)) {
                    cells.push(triangle.iter().map(|&(a, b)| point(a, b)).collect());
                }
            }
        }
    }
    build((6, 3), period, 32.0, cells)
});

/// Radius of a regular polygon with unit sides.
fn unit_radius(sides: usize) -> f64 {
    0.5 / (PI / sides as f64).sin()
}

/// Distance from the middle of a regular twelve-sided cell with unit sides to a side.
fn twelve_apothem() -> f64 {
    (2.0 + 3f64.sqrt()) / 2.0
}

pub static TRUNCATED_TRIHEXAGONAL: LazyLock<Tiling> = LazyLock::new(|| {
    let d = 2.0 * twelve_apothem() + 1.0;
    let (centres, period) = triangular_lattice(d);
    let mut cells = vec![];
    for &centre in &centres {
        cells.push(regular(centre, unit_radius(12), 12, PI / 12.0));
        cells.extend(squares_around(centre, twelve_apothem()));
        // Hexagons sit in the middle of each triangle of the lattice.
        let third = d * 3f64.sqrt() / 6.0;
        for (x, y) in [(d / 2.0, third), (d, 2.0 * third)] {
            cells.push(regular((centre.0 + x, centre.1 + y), 1.0, 6, 0.0));
        }
    }
    build((4, 3), period, 24.0, cells)
});

/// Octagons and squares: the `octagon-square` shape, octagons on even rows and squares on odd ones.
pub static TRUNCATED_SQUARE: LazyLock<Tiling> = LazyLock::new(|| {
    let side = 1.0 + 2f64.sqrt();
    let cells = vec![
        regular((0.0, 0.0), unit_radius(8), 8, PI / 8.0),
        regular((side / 2.0, side / 2.0), unit_radius(4), 4, 0.0),
    ];
    // An octagon as wide as the older drawing of this shape, 20 pixels from its centre to a corner.
    build((2, 1), (side, side), 15.3, cells)
});

/// The Cairo pentagonal tiling.
pub static CAIRO: LazyLock<Tiling> = LazyLock::new(|| dual(&SNUB_SQUARE, (2, 2), 30.0));
pub static FLORET_PENTAGONAL: LazyLock<Tiling> = LazyLock::new(|| dual(&SNUB_HEXAGONAL, (4, 3), 48.0));
pub static DELTOIDAL: LazyLock<Tiling> = LazyLock::new(|| dual(&RHOMBITRIHEXAGONAL, (4, 3), 44.0));
pub static TETRAKIS_SQUARE: LazyLock<Tiling> = LazyLock::new(|| dual(&TRUNCATED_SQUARE, (2, 2), 30.0));
pub static PRISMATIC_PENTAGONAL: LazyLock<Tiling> = LazyLock::new(|| dual(&ELONGATED_TRIANGULAR, (4, 1), 32.0));
pub static KISRHOMBILLE: LazyLock<Tiling> = LazyLock::new(|| dual(&TRUNCATED_TRIHEXAGONAL, (6, 4), 30.0));

/// The rectangle with its top-left corner at `(x, y)`.
fn rectangle(x: f64, y: f64, width: f64, height: f64) -> Vec<Corner> {
    vec![(x, y), (x + width, y), (x + width, y + height), (x, y + height)]
}

pub static PYTHAGOREAN: LazyLock<Tiling> = LazyLock::new(|| {
    // Squares of side 2 and 1, each pair repeating along (2, 1) and (-1, 2).
    let cells = (0..5)
        .flat_map(|i| {
            let (x, y) = (f64::from(2 * i), f64::from(i));
            [rectangle(x, y, 2.0, 2.0), rectangle(x + 2.0, y, 1.0, 1.0)]
        })
        .collect();
    build((5, 2), (5.0, 5.0), 24.0, cells)
});

pub static BASKETWEAVE: LazyLock<Tiling> = LazyLock::new(|| {
    // Squares of two bricks, lying and standing in turn.
    let mut cells = vec![];
    for (x, y) in [(0.0, 0.0), (2.0, 2.0)] {
        cells.extend([rectangle(x, y, 2.0, 1.0), rectangle(x, y + 1.0, 2.0, 1.0)]);
    }
    for (x, y) in [(2.0, 0.0), (0.0, 2.0)] {
        cells.extend([rectangle(x, y, 1.0, 2.0), rectangle(x + 1.0, y, 1.0, 2.0)]);
    }
    build((4, 2), (4.0, 4.0), 28.0, cells)
});
