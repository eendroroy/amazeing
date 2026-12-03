use crate::geometry::{BORDER, MARGIN, RADIUS};
use crate::geometry::{Point, UnitShapeFactory};
use crate::util::IsDivisible;

/// Running-bond bricks: every odd row is shifted by half a brick. Topologically this is the
/// hexagonal offset grid, drawn as rectangles.
#[derive(Debug, Copy, Clone)]
pub(crate) struct BrickUnitShapeFactory {
    m: f32,
    b: f32,
    r: f32,
    w: f32,
    h: f32,
}

impl UnitShapeFactory for BrickUnitShapeFactory {
    fn new(zoom: f32) -> Self {
        Self {
            m: MARGIN * zoom,
            b: BORDER * zoom,
            r: RADIUS * zoom,
            w: RADIUS * zoom * 2.4,
            h: RADIUS * zoom * 1.2,
        }
    }

    fn m(&self) -> f32 {
        self.m
    }

    fn b(&self) -> f32 {
        self.b
    }

    fn r(&self) -> f32 {
        self.r
    }

    fn w(&self) -> f32 {
        self.w
    }

    fn h(&self) -> f32 {
        self.h
    }

    fn sides(&self, _r: usize, _c: usize) -> f32 {
        4.
    }

    fn rotation(&self, _r: usize, _c: usize) -> f32 {
        45.
    }

    fn xs(&self, r: usize, _c: usize) -> f32 {
        if r.is_odd() { (self.w + self.b) / 2. } else { 0. }
    }

    fn ys(&self, _r: usize, _c: usize) -> f32 {
        0.
    }

    fn inner_dimension(&self, rows: usize, cols: usize) -> (u32, u32) {
        (
            (cols as f32 * self.w + (cols - 1) as f32 * self.b + (self.w + self.b) / 2.) as u32,
            (rows as f32 * self.h + (rows - 1) as f32 * self.b) as u32,
        )
    }

    fn polygon(&self, r: usize, c: usize) -> Vec<Point> {
        let (xs, ys) = self.xys(r, c);
        let (x, y) = (self.m + c as f32 * (self.w + self.b) + xs, self.m + r as f32 * (self.h + self.b) + ys);
        vec![(x, y), (x + self.w, y), (x + self.w, y + self.h), (x, y + self.h)]
    }
}
