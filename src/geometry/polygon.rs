pub(crate) use crate::geometry::Point;

/// Moves every edge of a convex polygon inward by `gap` so neighbouring cells leave a uniform border.
pub(crate) fn inset(corners: &[Point], gap: f32) -> Vec<Point> {
    shift_edges(corners, |_| gap)
}

/// Moves edge `i` of a convex polygon, from corner `i` to the next, inward by `gap(i)`; a
/// negative gap moves it outward.
pub(crate) fn shift_edges(corners: &[Point], gap: impl Fn(usize) -> f32) -> Vec<Point> {
    let n = corners.len();
    let centre = corners
        .iter()
        .fold((0., 0.), |a, p| (a.0 + p.0 / n as f32, a.1 + p.1 / n as f32));
    let lines: Vec<(Point, Point)> = (0..n)
        .map(|i| {
            let (a, b) = (corners[i], corners[(i + 1) % n]);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let len = (dx * dx + dy * dy).sqrt();
            let mut normal = (-dy / len, dx / len);
            if normal.0 * (centre.0 - a.0) + normal.1 * (centre.1 - a.1) < 0. {
                normal = (-normal.0, -normal.1);
            }
            let gap = gap(i);
            ((a.0 + normal.0 * gap, a.1 + normal.1 * gap), (dx, dy))
        })
        .collect();
    (0..n)
        .map(|i| {
            let ((p, d), (q, e)) = (lines[(i + n - 1) % n], lines[i]);
            let cross = d.0 * e.1 - d.1 * e.0;
            if cross.abs() < 1e-6 {
                return corners[i];
            }
            let t = ((q.0 - p.0) * e.1 - (q.1 - p.1) * e.0) / cross;
            (p.0 + d.0 * t, p.1 + d.1 * t)
        })
        .collect()
}

/// Declares a unit-shape factory for a tiling described by `corners(row, col)`, which returns the
/// convex cell polygon in tiling units (origin at the top-left of the grid, y pointing down).
macro_rules! polygon_unit_shape {
    ($name:ident, $unit:expr, $corners:path) => {
        #[derive(Debug, Copy, Clone)]
        pub(crate) struct $name {
            m: f32,
            b: f32,
            unit: f32,
        }

        impl $crate::geometry::UnitShapeFactory for $name {
            fn new(zoom: f32) -> Self {
                Self {
                    m: $crate::geometry::MARGIN * zoom,
                    b: $crate::geometry::BORDER * zoom,
                    unit: $unit * zoom,
                }
            }

            fn m(&self) -> f32 {
                self.m
            }

            fn b(&self) -> f32 {
                self.b
            }

            fn r(&self) -> f32 {
                self.unit
            }

            fn w(&self) -> f32 {
                self.unit
            }

            fn h(&self) -> f32 {
                self.unit
            }

            fn sides(&self, _r: usize, _c: usize) -> f32 {
                $corners(0, 0).len() as f32
            }

            fn rotation(&self, _r: usize, _c: usize) -> f32 {
                0.
            }

            fn xs(&self, _r: usize, _c: usize) -> f32 {
                0.
            }

            fn ys(&self, _r: usize, _c: usize) -> f32 {
                0.
            }

            fn inner_dimension(&self, rows: usize, cols: usize) -> (u32, u32) {
                let (mut x, mut y) = (0f32, 0f32);
                for r in 0..rows {
                    for c in 0..cols {
                        for (px, py) in $corners(r, c) {
                            x = x.max(px);
                            y = y.max(py);
                        }
                    }
                }
                ((x * self.unit) as u32, (y * self.unit) as u32)
            }

            fn polygon(&self, r: usize, c: usize) -> Vec<$crate::geometry::Point> {
                let corners: Vec<_> = $corners(r, c)
                    .iter()
                    .map(|&(x, y)| (self.m + x * self.unit, self.m + y * self.unit))
                    .collect();
                $crate::geometry::polygon::inset(&corners, self.b / 2.)
            }
        }
    };
}
pub(crate) use polygon_unit_shape;

/// Test helpers shared by the tiling modules: checks that the neighbour table of a shape matches
/// the cells that actually share an edge segment in its geometry.
#[cfg(test)]
pub(crate) mod testing {
    use super::Point;
    use crate::maze::{NodeFactory, UnitShape};
    use std::collections::BTreeSet;

    fn overlap(a: Point, b: Point, c: Point, d: Point, eps: f32) -> f32 {
        let (ux, uy) = (b.0 - a.0, b.1 - a.1);
        let len = (ux * ux + uy * uy).sqrt();
        let (ux, uy) = (ux / len, uy / len);
        let cross = |p: Point| (p.0 - a.0) * uy - (p.1 - a.1) * ux;
        if cross(c).abs() > eps || cross(d).abs() > eps {
            return 0.;
        }
        let along = |p: Point| (p.0 - a.0) * ux + (p.1 - a.1) * uy;
        let (lo, hi) = (along(c).min(along(d)).max(0.), along(c).max(along(d)).min(len));
        (hi - lo).max(0.)
    }

    fn share_edge(p: &[Point], q: &[Point], eps: f32) -> bool {
        let edges = |s: &[Point]| (0..s.len()).map(|i| (s[i], s[(i + 1) % s.len()])).collect::<Vec<_>>();
        edges(p)
            .iter()
            .any(|&(a, b)| edges(q).iter().any(|&(c, d)| overlap(a, b, c, d, eps) > eps * 10.))
    }

    pub(crate) fn area(p: &[Point]) -> f32 {
        (0..p.len())
            .map(|i| p[i].0 * p[(i + 1) % p.len()].1 - p[(i + 1) % p.len()].0 * p[i].1)
            .sum::<f32>()
            .abs()
            / 2.
    }

    pub(crate) fn is_convex(p: &[Point]) -> bool {
        let signs: Vec<f32> = (0..p.len())
            .map(|i| {
                let (a, b, c) = (p[i], p[(i + 1) % p.len()], p[(i + 2) % p.len()]);
                (b.0 - a.0) * (c.1 - b.1) - (b.1 - a.1) * (c.0 - b.0)
            })
            .collect();
        signs.iter().all(|s| *s > 0.) || signs.iter().all(|s| *s < 0.)
    }

    /// `corners` returns the polygon of a cell; `scale` is the typical edge length.
    pub(crate) fn assert_topology_matches_geometry(
        shape: UnitShape,
        corners: impl Fn(usize, usize) -> Vec<Point>,
        scale: f32,
    ) {
        let (rows, cols) = (16usize, 28usize);
        let factory = NodeFactory::new(rows, cols);
        let polys: Vec<Vec<Point>> = (0..rows)
            .flat_map(|r| (0..cols).map(move |c| (r, c)))
            .map(|(r, c)| corners(r, c))
            .collect();
        let poly = |r: usize, c: usize| &polys[r * cols + c];
        for r in 5..rows - 5 {
            for c in 9..cols - 9 {
                assert!(is_convex(poly(r, c)), "{shape} ({r},{c}) not convex");
                let mut geometric = BTreeSet::new();
                for dr in -5isize..=5 {
                    for dc in -9isize..=9 {
                        if (dr, dc) == (0, 0) {
                            continue;
                        }
                        let (nr, nc) = ((r as isize + dr) as usize, (c as isize + dc) as usize);
                        if share_edge(poly(r, c), poly(nr, nc), scale * 1e-3) {
                            geometric.insert((nr, nc));
                        }
                    }
                }
                let node = factory.at(r, c).unwrap();
                let table: BTreeSet<(usize, usize)> = node.neighbours(&shape).iter().map(|n| (n.row, n.col)).collect();
                assert_eq!(table, geometric, "{shape} ({r},{c})");
            }
        }
    }
}
