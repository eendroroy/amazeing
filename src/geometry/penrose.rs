use crate::geometry::polygon::inset;
use crate::geometry::{BORDER, MARGIN, Point, UnitShapeFactory};
use crate::maze::penrose::{COLUMN, Penrose};

/// Pixels to a rhombus edge at zoom 1.
const EDGE: f32 = 34.0;

/// Draws the Penrose layout.
#[derive(Copy, Clone)]
pub(crate) struct PenroseFactory {
    m: f32,
    b: f32,
    edge: f32,
}

impl UnitShapeFactory for PenroseFactory {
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
        self.edge / 2.0
    }

    fn w(&self) -> f32 {
        self.edge * COLUMN as f32
    }

    fn h(&self) -> f32 {
        self.edge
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

    fn wh_for(&self, rows: usize, cols: usize) -> (u32, u32) {
        let side = |count: usize, each: f32| (count as f32 * each + 2.0 * self.m) as u32;
        (side(cols, self.w()), side(rows, self.h()))
    }

    /// Empty for a void place.
    fn polygon_in(&self, r: usize, c: usize, rows: usize, cols: usize) -> Vec<Point> {
        let place = |&(x, y): &(f64, f64)| (self.m + x as f32 * self.edge, self.m + y as f32 * self.edge);
        match Penrose::of(rows, cols).corners(r * cols + c) {
            Some(corners) => inset(&corners.iter().map(place).collect::<Vec<_>>(), self.b / 2.),
            None => Vec::new(),
        }
    }
}
