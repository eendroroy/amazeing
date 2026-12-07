use crate::geometry::polygon::inset;
use crate::geometry::{BORDER, MARGIN, Point, UnitShapeFactory};
use crate::maze::voronoi::Voronoi;

/// Pixels to a square of the layout at zoom 1.
const SQUARE: f32 = 32.0;

/// Draws a Voronoi layout of one seed.
#[derive(Copy, Clone)]
pub(crate) struct VoronoiFactory {
    seed: u32,
    m: f32,
    b: f32,
    square: f32,
}

impl VoronoiFactory {
    pub(crate) fn of(seed: u32, zoom: f32) -> Self {
        Self {
            seed,
            m: MARGIN * zoom,
            b: BORDER * zoom,
            square: SQUARE * zoom,
        }
    }

    fn place(&self, &(x, y): &(f64, f64)) -> Point {
        (self.m + x as f32 * self.square, self.m + y as f32 * self.square)
    }
}

impl UnitShapeFactory for VoronoiFactory {
    fn new(zoom: f32) -> Self {
        Self::of(0, zoom)
    }

    fn m(&self) -> f32 {
        self.m
    }

    fn b(&self) -> f32 {
        self.b
    }

    fn r(&self) -> f32 {
        self.square / 2.0
    }

    fn w(&self) -> f32 {
        self.square
    }

    fn h(&self) -> f32 {
        self.square
    }

    fn sides(&self, _r: usize, _c: usize) -> f32 {
        6.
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
        let side = |count: usize| (count as f32 * self.square + 2.0 * self.m) as u32;
        (side(cols), side(rows))
    }

    fn polygon_in(&self, r: usize, c: usize, rows: usize, cols: usize) -> Vec<Point> {
        let layout = Voronoi::of(rows, cols, self.seed);
        let corners: Vec<Point> = layout.corners(r * cols + c).iter().map(|p| self.place(p)).collect();
        inset(&corners, self.b / 2.)
    }

    fn tile_in(&self, r: usize, c: usize, rows: usize, cols: usize) -> Option<Vec<Point>> {
        let layout = Voronoi::of(rows, cols, self.seed);
        Some(layout.tile(r * cols + c).iter().map(|p| self.place(p)).collect())
    }
}
