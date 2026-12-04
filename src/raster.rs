//! Maze pictures as pixels, drawn without a window.

use crate::geometry::{Point, cell_layout, factory_for, perimeter_inset};
use crate::maze::UnitShape;
use image::{Rgb, RgbImage};

/// Samples per pixel along each axis, to smooth slanted edges.
const SAMPLES: u32 = 2;
/// Largest picture drawn, in pixels.
pub(crate) const MAX_PIXELS: u64 = 40_000_000;

pub(crate) fn rgb(color: u32) -> Rgb<u8> {
    let [_, r, g, b] = color.to_be_bytes();
    Rgb([r, g, b])
}

/// Fills a convex polygon given in sample coordinates.
fn fill(image: &mut RgbImage, points: &[Point], color: Rgb<u8>) {
    let top = points.iter().fold(f32::MAX, |m, p| m.min(p.1));
    let bottom = points.iter().fold(f32::MIN, |m, p| m.max(p.1));
    // Rows and columns whose centres are inside.
    let span = |from: f32, to: f32, limit: u32| {
        let first = (from - 0.5).ceil().max(0.0) as u32;
        let end = ((to - 0.5).ceil().max(0.0) as u32).min(limit);
        first..end
    };
    for y in span(top, bottom, image.height()) {
        let centre = y as f32 + 0.5;
        // A line crosses a cell more than twice only where the cell is not convex.
        let mut crossings = Vec::with_capacity(2);
        for (i, a) in points.iter().enumerate() {
            let b = points[(i + 1) % points.len()];
            if (a.1 <= centre) != (b.1 <= centre) {
                let x = a.0 + (centre - a.1) / (b.1 - a.1) * (b.0 - a.0);
                crossings.push(x);
            }
        }
        crossings.sort_by(f32::total_cmp);
        for pair in crossings.as_chunks::<2>().0 {
            for x in span(pair[0], pair[1], image.width()) {
                image.put_pixel(x, y, color);
            }
        }
    }
}

/// A maze layout at one size, ready to be drawn repeatedly with different colours.
pub(crate) struct Painter {
    width: u32,
    height: u32,
    zoom: f32,
    cols: usize,
    /// Corners of every cell, in sample coordinates.
    polygons: Vec<Vec<Point>>,
}

impl Painter {
    pub(crate) fn new(shape: UnitShape, rows: usize, cols: usize, zoom: f32) -> Result<Self, String> {
        let ((width, height), _) = cell_layout(shape, 1, 1, zoom);
        // Checked on an estimate first, so an absurd size is refused before it is laid out.
        let cell = u64::from(width.max(1)).saturating_mul(u64::from(height.max(1)));
        let estimate = match shape {
            // The circular grid's cells share one circle, sized by its rings.
            UnitShape::Circular => {
                let (width, height) = factory_for(shape, zoom).wh_for(rows, cols);
                u64::from(width).saturating_mul(u64::from(height))
            }
            _ => cell.saturating_mul((rows * cols) as u64),
        } / 16;
        let too_large = || "the picture would be too large; use a smaller --zoom".to_owned();
        if estimate > MAX_PIXELS * 4 {
            return Err(too_large());
        }
        let ((width, height), mut polygons) = cell_layout(shape, rows, cols, zoom);
        if width == 0 || height == 0 {
            return Err("the picture would be empty; use a larger --zoom".to_owned());
        }
        if u64::from(width) * u64::from(height) > MAX_PIXELS {
            return Err(too_large());
        }
        for point in polygons.iter_mut().flatten() {
            *point = (point.0 * SAMPLES as f32, point.1 * SAMPLES as f32);
        }
        Ok(Self {
            width,
            height,
            zoom,
            cols,
            polygons,
        })
    }

    /// Draws every cell in its colour; cells coloured as the background are left out.
    pub(crate) fn draw(&self, colors: &[Vec<u32>], background: u32, perimeter: Option<u32>) -> RgbImage {
        let mut large = RgbImage::from_pixel(self.width * SAMPLES, self.height * SAMPLES, rgb(background));
        for (index, polygon) in self.polygons.iter().enumerate() {
            let color = colors[index / self.cols][index % self.cols];
            if color != background {
                fill(&mut large, polygon, rgb(color));
            }
        }
        if let Some(color) = perimeter {
            let inset = perimeter_inset(self.zoom) * SAMPLES as f32;
            let (w, h) = (large.width() as f32, large.height() as f32);
            let half = SAMPLES as f32 / 2.0;
            let mut line = |x0: f32, y0: f32, x1: f32, y1: f32| {
                fill(&mut large, &[(x0, y0), (x1, y0), (x1, y1), (x0, y1)], rgb(color));
            };
            line(inset - half, inset - half, w - inset + half, inset + half);
            line(inset - half, h - inset - half, w - inset + half, h - inset + half);
            line(inset - half, inset - half, inset + half, h - inset + half);
            line(w - inset - half, inset - half, w - inset + half, h - inset + half);
        }
        RgbImage::from_fn(self.width, self.height, |x, y| {
            let mut sum = [0u32; 3];
            for dy in 0..SAMPLES {
                for dx in 0..SAMPLES {
                    let pixel = large.get_pixel(x * SAMPLES + dx, y * SAMPLES + dy);
                    sum.iter_mut().zip(pixel.0).for_each(|(s, c)| *s += u32::from(c));
                }
            }
            Rgb(sum.map(|s| (s / (SAMPLES * SAMPLES)) as u8))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_shape_paints_its_cells() {
        for shape in UnitShape::ALL {
            // A small Penrose grid is mostly void places; it is covered by its own tests.
            if shape == UnitShape::Penrose {
                continue;
            }
            let painter = Painter::new(shape, 5, 5, 1.0).unwrap();
            let mut colors = vec![vec![0u32; 5]; 5];
            let blank = painter.draw(&colors, 0, None);
            assert!(blank.pixels().all(|p| p.0 == [0, 0, 0]), "{shape}");
            colors[2][2] = 0xff0000;
            let one = painter.draw(&colors, 0, None);
            let lit = one.pixels().filter(|p| p.0 == [255, 0, 0]).count();
            assert!(lit > 50, "{shape}: {lit}");
            let framed = painter.draw(&colors, 0, Some(0x00ff00));
            assert!(framed.pixels().any(|p| p.0[1] > 100), "{shape}");
        }
    }

    #[test]
    fn square_cell_covers_the_expected_area() {
        let mut image = RgbImage::new(10, 10);
        fill(&mut image, &[(2.0, 2.0), (6.0, 2.0), (6.0, 5.0), (2.0, 5.0)], Rgb([9, 9, 9]));
        assert_eq!(image.pixels().filter(|p| p.0 == [9, 9, 9]).count(), 12);
    }

    #[test]
    fn unusable_sizes_are_refused() {
        assert!(Painter::new(UnitShape::Square, 500, 500, 1.0).is_err());
        assert!(Painter::new(UnitShape::Square, 3, 3, 0.001).is_err());
        assert!(Painter::new(UnitShape::Square, 3, 3, 1e9).is_err());
    }
}
