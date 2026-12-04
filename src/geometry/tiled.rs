use crate::geometry::polygon::inset;
use crate::geometry::{BORDER, MARGIN};
use crate::geometry::{Point, UnitShapeFactory};
use crate::maze::tiling::Tiling;

/// Draws a tiling described by its polygons.
#[derive(Copy, Clone)]
pub(crate) struct TiledFactory {
    tiling: &'static Tiling,
    m: f32,
    b: f32,
    edge: f32,
}

impl TiledFactory {
    pub(crate) fn of(tiling: &'static Tiling, zoom: f32) -> Self {
        Self {
            tiling,
            m: MARGIN * zoom,
            b: BORDER * zoom,
            edge: tiling.scale * zoom,
        }
    }

    pub(crate) fn corners(&self, r: usize, c: usize) -> Vec<Point> {
        let (low, _) = self.tiling.bounds();
        let place = |value: f64, least: f64| self.m + (value - least) as f32 * self.edge;
        self.tiling
            .corners(r, c)
            .map(|(x, y)| (place(x, low.0), place(y, low.1)))
            .collect()
    }
}

impl UnitShapeFactory for TiledFactory {
    fn new(_zoom: f32) -> Self {
        unreachable!("a tiling is chosen with TiledFactory::of")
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
        self.tiling.period.0 as f32 * self.edge / self.tiling.block.1 as f32
    }

    fn h(&self) -> f32 {
        self.tiling.period.1 as f32 * self.edge / self.tiling.block.0 as f32
    }

    fn sides(&self, r: usize, c: usize) -> f32 {
        self.tiling.neighbours(r, c).len() as f32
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
        let (low, high) = self.tiling.bounds();
        let extent = |count: usize, block: usize, period: f64, span: f64| {
            ((count.div_ceil(block) - 1) as f64 * period + span) as f32 * self.edge
        };
        (
            extent(cols, self.tiling.block.1, self.tiling.period.0, high.0 - low.0) as u32,
            extent(rows, self.tiling.block.0, self.tiling.period.1, high.1 - low.1) as u32,
        )
    }

    fn polygon(&self, r: usize, c: usize) -> Vec<Point> {
        inset(&self.corners(r, c), self.b / 2.)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::polygon::testing::{area, assert_topology_matches_geometry};
    use crate::maze::{NodeFactory, UnitShape};

    fn tiled() -> impl Iterator<Item = (UnitShape, &'static Tiling)> {
        UnitShape::ALL
            .into_iter()
            .filter_map(|shape| shape.tiling().map(|tiling| (shape, tiling)))
    }

    #[test]
    fn every_tiling_covers_its_period_exactly() {
        assert_eq!(tiled().count(), 13);
        for (shape, tiling) in tiled() {
            let factory = TiledFactory::of(tiling, 1.);
            let total: f32 = (0..tiling.block.0 * tiling.block.1)
                .map(|i| area(&factory.corners(i / tiling.block.1, i % tiling.block.1)))
                .sum();
            let period = (tiling.period.0 * tiling.period.1) as f32 * tiling.scale * tiling.scale;
            assert!((total - period).abs() < period * 1e-3, "{shape}: {total} of {period}");
        }
    }

    #[test]
    fn neighbours_are_mutual_and_share_an_edge() {
        for (shape, tiling) in tiled() {
            let factory = TiledFactory::of(tiling, 1.);
            assert_topology_matches_geometry(shape, |r, c| factory.corners(r, c), tiling.scale);
            let grid = NodeFactory::new(24, 24);
            for i in 0..24 * 24 {
                let node = grid.at(i / 24, i % 24).unwrap();
                for next in node.neighbours_iter(&shape) {
                    assert!(next.neighbours_iter(&shape).any(|back| back == node), "{shape} {node:?} {next:?}");
                }
            }
        }
    }

    #[test]
    fn cells_have_the_neighbour_counts_of_their_tiling() {
        use std::collections::BTreeSet;
        let expected: [(UnitShape, &[usize]); 9] = [
            (UnitShape::ElongatedTriangular, &[3, 4]),
            (UnitShape::Trihexagonal, &[3, 6]),
            (UnitShape::SnubSquare, &[3, 4]),
            (UnitShape::Rhombitrihexagonal, &[3, 4, 6]),
            (UnitShape::SnubHexagonal, &[3, 6]),
            (UnitShape::TruncatedTrihexagonal, &[4, 6, 12]),
            (UnitShape::FloretPentagonal, &[5]),
            (UnitShape::Deltoidal, &[4]),
            (UnitShape::TetrakisSquare, &[3]),
        ];
        for (shape, counts) in expected {
            let tiling = shape.tiling().unwrap();
            let found: BTreeSet<usize> = (0..tiling.block.0 * tiling.block.1)
                .map(|i| tiling.neighbours(i / tiling.block.1, i % tiling.block.1).len())
                .collect();
            assert_eq!(found, counts.iter().copied().collect(), "{shape}");
        }
    }
}
