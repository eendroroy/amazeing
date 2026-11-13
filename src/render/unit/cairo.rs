use crate::render::unit::UnitShapeFactory;
use crate::render::unit::polygon::{inset, polygon_mesh};
use crate::render::{BORDER, MARGIN};
use macroquad::color::Color;
use macroquad::models::Mesh;

/// Edge length of the underlying snub square tiling, before zoom.
const EDGE: f32 = 30.;
/// Lattice period `(1 + sqrt(3)) / sqrt(2)` in units of `EDGE`.
const PERIOD: f32 = 1.931_851_7;
/// Largest distance from a block origin to a pentagon corner (units of `EDGE`).
const REACH: f32 = 1.170_05;

/// Pentagon corners relative to the block origin, indexed by `[row % 2][col % 2]`, in units of `EDGE`.
/// They are the centres of the faces around each vertex of the snub square tiling (the Cairo tiling is its dual).
const PENTAGONS: [[[(f32, f32); 5]; 2]; 2] = [
    [
        [(-0.96593, -0.96593), (-0.20412, -0.7618), (0.0, 0.0), (-0.7618, 0.20412), (-1.17005, -0.20412)],
        [(0.20412, -1.17005), (0.96593, -0.96593), (0.7618, -0.20412), (0.0, 0.0), (-0.20412, -0.7618)],
    ],
    [
        [(-0.7618, 0.20412), (0.0, 0.0), (0.20412, 0.7618), (-0.20412, 1.17005), (-0.96593, 0.96593)],
        [(0.7618, -0.20412), (1.17005, 0.20412), (0.96593, 0.96593), (0.20412, 0.7618), (0.0, 0.0)],
    ],
];

/// Cairo pentagonal tiling. One lattice period holds a 2x2 block of cells.
#[derive(Debug, Copy, Clone)]
pub(crate) struct CairoUnitShapeFactory {
    m: f32,
    b: f32,
    edge: f32,
}

impl CairoUnitShapeFactory {
    fn corners(&self, r: usize, c: usize) -> [(f32, f32); 5] {
        let origin = (
            self.m + (REACH + (c / 2) as f32 * PERIOD) * self.edge,
            self.m + (REACH + (r / 2) as f32 * PERIOD) * self.edge,
        );
        PENTAGONS[r % 2][c % 2].map(|(x, y)| (origin.0 + x * self.edge, origin.1 + y * self.edge))
    }
}

impl UnitShapeFactory for CairoUnitShapeFactory {
    fn new(zoom: f32) -> Self {
        Self {
            m: MARGIN * zoom,
            b: BORDER * zoom,
            edge: EDGE * zoom,
        }
    }

    fn m(&self) -> f32 {
        self.m
    }

    fn b(&self) -> f32 {
        self.b
    }

    fn r(&self) -> f32 {
        self.edge
    }

    fn w(&self) -> f32 {
        PERIOD * self.edge / 2.
    }

    fn h(&self) -> f32 {
        PERIOD * self.edge / 2.
    }

    fn sides(&self, _r: usize, _c: usize) -> f32 {
        5.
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
        let extent = |n: usize| ((n.div_ceil(2) - 1) as f32 * PERIOD + 2. * REACH) * self.edge;
        (extent(cols) as u32, extent(rows) as u32)
    }

    fn shape(&self, r: usize, c: usize, _rows: usize, _cols: usize, color: Color) -> Mesh {
        polygon_mesh(&inset(&self.corners(r, c), self.b / 2.), color)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area(p: &[(f32, f32)]) -> f32 {
        crate::render::unit::polygon::testing::area(p)
    }

    #[test]
    fn topology_matches_geometry() {
        let f = CairoUnitShapeFactory::new(1.);
        crate::render::unit::polygon::testing::assert_topology_matches_geometry(
            crate::maze::UnitShape::Cairo,
            |r, c| f.corners(r, c).to_vec(),
            EDGE,
        );
    }

    #[test]
    fn block_tiles_the_lattice_period_exactly() {
        let total: f32 = PENTAGONS.iter().flatten().map(|p| area(&p[..])).sum();
        assert!((total - PERIOD * PERIOD).abs() < 1e-3, "{total}");
    }

    #[test]
    #[allow(clippy::needless_range_loop)]
    fn pentagons_are_convex_and_inset_shrinks_them() {
        let f = CairoUnitShapeFactory::new(1.);
        for r in 0..2 {
            for c in 0..2 {
                let p = PENTAGONS[r][c];
                let signs: Vec<f32> = (0..5)
                    .map(|i| {
                        let (a, b, d) = (p[i], p[(i + 1) % 5], p[(i + 2) % 5]);
                        (b.0 - a.0) * (d.1 - b.1) - (b.1 - a.1) * (d.0 - b.0)
                    })
                    .collect();
                assert!(signs.iter().all(|s| *s > 0.) || signs.iter().all(|s| *s < 0.), "({r},{c}) not convex");
                let outer = f.corners(r, c);
                assert!(area(&inset(&outer, 1.)[..]) < area(&outer));
            }
        }
    }
}
