use crate::geometry::{BORDER, MARGIN, Point, RADIUS, UnitShapeFactory};
use crate::maze::circular::ring_cells;
use std::f32::consts::TAU;

/// Straight pieces to a full circle, when drawing arcs.
const PIECES: usize = 192;

/// Draws the circular grid. A ring cell is its outer arc, clockwise, then its inner arc back
/// again, with as many points on each; it is not convex.
#[derive(Copy, Clone)]
pub(crate) struct CircularFactory {
    m: f32,
    depth: f32,
    gap: f32,
}

impl CircularFactory {
    fn centre(&self, rings: usize) -> f32 {
        // The outermost cells end one margin from the edge, as on other shapes.
        self.m + self.depth * (rings as f32 - 0.5).max(0.0) - self.gap / 2.0
    }
}

impl UnitShapeFactory for CircularFactory {
    fn new(zoom: f32) -> Self {
        Self {
            m: MARGIN * zoom,
            depth: RADIUS * 1.6 * zoom,
            gap: BORDER * zoom,
        }
    }

    fn m(&self) -> f32 {
        self.m
    }

    fn b(&self) -> f32 {
        self.gap
    }

    fn r(&self) -> f32 {
        self.depth / 2.0
    }

    fn w(&self) -> f32 {
        self.depth
    }

    fn h(&self) -> f32 {
        self.depth
    }

    fn sides(&self, _r: usize, _c: usize) -> f32 {
        4.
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

    /// The rings alone decide the size.
    fn wh_for(&self, rows: usize, _cols: usize) -> (u32, u32) {
        let side = (2.0 * self.centre(rows)).ceil() as u32;
        (side, side)
    }

    /// Empty for a place past the end of its ring.
    fn polygon_in(&self, r: usize, c: usize, rows: usize, _cols: usize) -> Vec<Point> {
        let count = ring_cells(r);
        if c >= count {
            return Vec::new();
        }
        let centre = self.centre(rows);
        let at = |radius: f32, turn: f32| {
            let (sin, cos) = (turn * TAU).sin_cos();
            (centre + radius * sin, centre - radius * cos)
        };
        if r == 0 {
            let radius = (self.depth - self.gap) / 2.0;
            return (0..24).map(|i| at(radius, i as f32 / 24.0)).collect();
        }
        let steps = (PIECES / count).max(1);
        let arc = |radius: f32| {
            // Half the gap is cut from each side, as a turn at this radius.
            let trim = self.gap * 0.5 / (radius * TAU);
            let from = c as f32 / count as f32 + trim;
            let to = (c + 1) as f32 / count as f32 - trim;
            (0..=steps).map(move |i| at(radius, from + (to - from) * i as f32 / steps as f32))
        };
        let inner = self.depth * (r as f32 - 0.5) + self.gap * 0.5;
        let outer = self.depth * (r as f32 + 0.5) - self.gap * 0.5;
        arc(outer).chain(arc(inner).rev()).collect()
    }
}
