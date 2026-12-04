//! Cell layout for every unit shape, as plain points independent of any renderer.

mod brick;
mod cairo;
mod circular;
mod herringbone;
mod hexagon;
mod octagon;
mod octagon_sq;
mod penrose;
pub(crate) mod polygon;
mod regular;
mod rhombus;
mod square;
mod tiled;
mod triangle;
mod voronoi;

pub(crate) use brick::BrickUnitShapeFactory;
pub(crate) use cairo::CairoUnitShapeFactory;
pub(crate) use circular::CircularFactory;
pub(crate) use herringbone::HerringboneUnitShapeFactory;
pub(crate) use hexagon::HexagonUnitShapeFactory;
pub(crate) use octagon::OctagonUnitShapeFactory;
pub(crate) use octagon_sq::OctagonSquareUnitShapeFactory;
pub(crate) use penrose::PenroseFactory;
pub(crate) use rhombus::RhombusUnitShapeFactory;
pub(crate) use square::SquareUnitShapeFactory;
pub(crate) use tiled::TiledFactory;
pub(crate) use triangle::TriangleUnitShapeFactory;
pub(crate) use voronoi::VoronoiFactory;

use crate::maze::UnitShape;
use regular::regular_polygon;

/// Distance from the canvas edge to the perimeter line: one border outside the grid.
pub(crate) fn perimeter_inset(zoom: f32) -> f32 {
    (MARGIN - BORDER) * zoom
}

/// A position in pixels, with the origin at the top-left and y pointing down.
pub type Point = (f32, f32);

/// Margin around the drawn grid (pixels at base zoom).
pub(crate) const MARGIN: f32 = 15.;
/// Gap between adjacent cells (pixels at base zoom).
pub(crate) const BORDER: f32 = 5.;
/// Circumscribed-circle radius of one cell (pixels at base zoom).
pub(crate) const RADIUS: f32 = 20.;

#[allow(dead_code)]
pub(crate) trait UnitShapeFactory: Send + Sync {
    fn new(zoom: f32) -> Self
    where
        Self: Sized;

    fn m(&self) -> f32;
    fn b(&self) -> f32;
    fn r(&self) -> f32;
    fn w(&self) -> f32;
    fn h(&self) -> f32;

    fn mbr(&self) -> (f32, f32, f32) {
        (self.m(), self.b(), self.r())
    }

    fn wh(&self) -> (f32, f32) {
        (self.w(), self.h())
    }

    fn sides(&self, r: usize, c: usize) -> f32;
    fn rotation(&self, r: usize, c: usize) -> f32;

    fn xs(&self, r: usize, c: usize) -> f32;
    fn ys(&self, r: usize, c: usize) -> f32;
    fn xys(&self, r: usize, c: usize) -> (f32, f32) {
        (self.xs(r, c), self.ys(r, c))
    }

    fn inner_dimension(&self, rows: usize, cols: usize) -> (u32, u32) {
        (
            (cols as f32 * self.w() + (cols - 1) as f32 * self.b()) as u32,
            (rows as f32 * self.h() + (rows - 1) as f32 * self.b()) as u32,
        )
    }

    fn wh_for(&self, rows: usize, cols: usize) -> (u32, u32) {
        let (iw, ih) = self.inner_dimension(rows, cols);
        ((2. * self.m() + iw as f32) as u32, (2. * self.m() + ih as f32) as u32)
    }

    /// Corners of the convex polygon drawn for cell `(r, c)`, in pixels.
    fn polygon(&self, r: usize, c: usize) -> Vec<Point> {
        regular_polygon(self.mbr(), self.wh(), self.sides(r, c) as u8, self.rotation(r, c), (r, c), self.xys(r, c))
    }

    /// Like [`Self::polygon`], for a grid of a known size, which the circular and Voronoi grids
    /// depend on.
    fn polygon_in(&self, r: usize, c: usize, _rows: usize, _cols: usize) -> Vec<Point> {
        self.polygon(r, c)
    }
}

/// Canvas size and the polygon of every cell, row by row, for a `rows` x `cols` maze.
pub fn cell_layout(unit_shape: UnitShape, rows: usize, cols: usize, zoom: f32) -> ((u32, u32), Vec<Vec<Point>>) {
    let factory = factory_for(unit_shape, zoom);
    let polygons = (0..rows * cols)
        .map(|i| factory.polygon_in(i / cols, i % cols, rows, cols))
        .collect();
    (factory.wh_for(rows, cols), polygons)
}

/// The layout of `unit_shape` at the given zoom.
pub(crate) fn factory_for(unit_shape: UnitShape, zoom: f32) -> Box<dyn UnitShapeFactory> {
    if let Some(tiling) = unit_shape.tiling() {
        return Box::new(TiledFactory::of(tiling, zoom));
    }
    match unit_shape {
        UnitShape::Triangle => Box::new(TriangleUnitShapeFactory::new(zoom)),
        UnitShape::Square => Box::new(SquareUnitShapeFactory::new(zoom)),
        UnitShape::Rhombus => Box::new(RhombusUnitShapeFactory::new(zoom)),
        UnitShape::Hexagon => Box::new(HexagonUnitShapeFactory::new(zoom)),
        UnitShape::Octagon => Box::new(OctagonUnitShapeFactory::new(zoom)),
        UnitShape::OctagonSquare => Box::new(OctagonSquareUnitShapeFactory::new(zoom)),
        UnitShape::Brick => Box::new(BrickUnitShapeFactory::new(zoom)),
        UnitShape::Cairo => Box::new(CairoUnitShapeFactory::new(zoom)),
        UnitShape::Circular => Box::new(CircularFactory::new(zoom)),
        UnitShape::Penrose => Box::new(PenroseFactory::new(zoom)),
        UnitShape::Voronoi(seed) => Box::new(VoronoiFactory::of(seed, zoom)),
        UnitShape::Herringbone => Box::new(HerringboneUnitShapeFactory::new(zoom)),
        _ => unreachable!("tilings are handled above"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Which cell centres fall inside the perimeter decides the cells a new maze can use.
    #[test]
    fn perimeter_encloses_the_same_cells_at_every_zoom() {
        let inside = |shape, zoom| -> Vec<bool> {
            let factory = factory_for(shape, zoom);
            let (width, height) = factory.wh_for(13, 12);
            let inset = perimeter_inset(zoom);
            (0..13 * 12)
                .map(|i| {
                    let points = factory.polygon_in(i / 12, i % 12, 13, 12);
                    let x = points.iter().map(|p| p.0).sum::<f32>() / points.len() as f32;
                    let y = points.iter().map(|p| p.1).sum::<f32>() / points.len() as f32;
                    x > inset && x < width as f32 - inset && y > inset && y < height as f32 - inset
                })
                .collect()
        };
        for shape in UnitShape::ALL {
            for zoom in [0.35, 0.5, 2.0, 3.0] {
                assert_eq!(inside(shape, zoom), inside(shape, 1.0), "{shape} at {zoom}");
            }
        }
    }
}
