//! Maze pictures as pixels, drawn without a window.

use crate::geometry::centres::{BRIDGE_INSET, BRIDGE_WIDTH, Seam, bridge_sides, pair_color, seam_stubs, stair_marks};
use crate::geometry::walls::{Segment, outlines, owned_walls};
use crate::geometry::{Point, cell_layout, factory_for, perimeter_inset, soften};
use crate::maze::{Maze, OPEN, UnitShape};
use crate::util::edges;
use image::{Rgb, RgbImage};

/// Samples per pixel along each axis, to smooth slanted edges.
const SAMPLES: u32 = 2;
/// Largest picture drawn, in pixels.
pub(crate) const MAX_PIXELS: u64 = 40_000_000;

pub(crate) fn rgb(color: u32) -> Rgb<u8> {
    let [_, r, g, b] = color.to_be_bytes();
    Rgb([r, g, b])
}

/// The colour of a pixel, as [`rgb`] takes it.
#[cfg(test)]
pub(crate) fn rgb_of(Rgb([r, g, b]): Rgb<u8>) -> u32 {
    u32::from_be_bytes([0, r, g, b])
}

/// Fills a polygon given in sample coordinates.
pub(crate) fn fill(image: &mut RgbImage, points: &[Point], color: Rgb<u8>) {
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
        for (a, b) in edges(points) {
            if (a.1 <= centre) != (b.1 <= centre) {
                // Worked out from the top end, so that cells sharing an edge, which go round it
                // the other way, find the same crossing to the last bit and leave no gap.
                let (top, end) = if a.1 < b.1 { (a, b) } else { (b, a) };
                let x = top.0 + (centre - top.1) / (end.1 - top.1) * (end.0 - top.0);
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

/// The corners of a bar `width` thick from `a` to `b`, reaching half its width past each end so
/// that bars meeting at a corner leave no notch.
fn bar(a: Point, b: Point, width: f32) -> [Point; 4] {
    let length = (b.0 - a.0).hypot(b.1 - a.1).max(f32::MIN_POSITIVE);
    let along = ((b.0 - a.0) / length * width / 2.0, (b.1 - a.1) / length * width / 2.0);
    let across = (-along.1, along.0);
    [
        (a.0 - along.0 + across.0, a.1 - along.1 + across.1),
        (b.0 + along.0 + across.0, b.1 + along.1 + across.1),
        (b.0 + along.0 - across.0, b.1 + along.1 - across.1),
        (a.0 - along.0 - across.0, a.1 - along.1 - across.1),
    ]
}

/// A maze layout at one size, ready to be drawn repeatedly with different colours.
pub(crate) struct Painter {
    width: u32,
    height: u32,
    zoom: f32,
    cols: usize,
    /// Corners of every cell, in sample coordinates.
    polygons: Vec<Vec<Point>>,
    /// Set when walls are drawn thin.
    thin: Option<Thin>,
    /// Bars marking passages across joined edges, with their colours, in sample coordinates.
    stubs: Vec<(Point, Point, u32)>,
    /// Triangles at the ends of stairs, and their colours.
    stairs: Vec<(Vec<Point>, u32)>,
    /// Lines across the sides of bridges, with their width and colour, in sample coordinates.
    bridges: Vec<(Point, Point, f32, u32)>,
}

/// What a maze with thin walls adds to its picture, in sample coordinates.
struct Thin {
    /// Which cells are drawn: the passages.
    passages: Vec<bool>,
    walls: Vec<(usize, Segment)>,
    walls_only: bool,
    width: f32,
    color: u32,
}

/// Why a picture cannot be drawn; worded in `gui/errors.rs`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum PictureError {
    /// More pixels than a picture may have.
    TooLarge,
    /// No pixels at all, at so small a zoom.
    Empty,
}

impl Painter {
    pub(crate) fn new(shape: UnitShape, rows: usize, cols: usize, zoom: f32) -> Result<Self, PictureError> {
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
        if estimate > MAX_PIXELS * 4 {
            return Err(PictureError::TooLarge);
        }
        let ((width, height), polygons) = cell_layout(shape, rows, cols, zoom);
        let mut polygons = soften(&polygons, zoom);
        if width == 0 || height == 0 {
            return Err(PictureError::Empty);
        }
        if u64::from(width) * u64::from(height) > MAX_PIXELS {
            return Err(PictureError::TooLarge);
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
            thin: None,
            stubs: vec![],
            stairs: vec![],
            bridges: vec![],
        })
    }

    /// Draws `maze`'s passages grown until they meet, its wall cells as nothing, and its walls as
    /// lines in `color`, `width` pixels thick at zoom 1.
    pub(crate) fn with_thin_walls(mut self, maze: &Maze, color: u32, width: f32) -> Self {
        let scale = |(x, y): Point| (x * SAMPLES as f32, y * SAMPLES as f32);
        let tiles = outlines(maze, self.zoom);
        let walls = owned_walls(maze, &tiles, self.zoom);
        self.polygons = tiles.into_iter().map(|tile| tile.into_iter().map(scale).collect()).collect();
        self.thin = Some(Thin {
            passages: maze.data.iter().flatten().map(|&cell| cell == OPEN).collect(),
            walls: walls.into_iter().map(|(index, (a, b))| (index, (scale(a), scale(b)))).collect(),
            walls_only: false,
            // No thinner than a pixel, so that walls show on a small picture.
            width: (width * self.zoom).max(1.0) * SAMPLES as f32,
            color,
        });
        self
    }

    /// Draws only boundary strokes, colored by their owning passage cells.
    pub(crate) fn with_walls_only(mut self, maze: &Maze, width: f32) -> Self {
        self = self.with_thin_walls(maze, 0, width);
        self.thin.as_mut().unwrap().walls_only = true;
        self
    }

    /// Marks each of `maze`'s passages across a joined edge with a bar on both sides, a colour per
    /// passage, as the window does.
    pub(crate) fn with_seam_stubs(mut self, maze: &Maze) -> Self {
        let (_, polygons) = cell_layout(maze.unit_shape, maze.rows(), maze.cols(), self.zoom);
        let scale = |(x, y): Point| (x * SAMPLES as f32, y * SAMPLES as f32);
        self.stubs = seam_stubs(maze, &polygons)
            .into_iter()
            .map(|stub| (scale(stub.from), scale(stub.to), pair_color(stub.pair)))
            .collect();
        self
    }

    /// Marks both ends of each of `maze`'s stairs with a triangle, a colour per stair, as the
    /// window does.
    pub(crate) fn with_stairs(mut self, maze: &Maze) -> Self {
        let (_, polygons) = cell_layout(maze.unit_shape, maze.rows(), maze.cols(), self.zoom);
        let scale = |(x, y): Point| (x * SAMPLES as f32, y * SAMPLES as f32);
        self.stairs = stair_marks(maze, &polygons)
            .into_iter()
            .map(|mark| (mark.points.iter().map(|&point| scale(point)).collect(), pair_color(mark.pair)))
            .collect();
        self
    }

    /// Closes off the sides of each of `maze`'s bridges that face the tunnel under it, in `color`,
    /// as the window does when walls are blocks; thin walls close them off already.
    pub(crate) fn with_bridges(mut self, maze: &Maze, color: u32) -> Self {
        let (_, polygons) = cell_layout(maze.unit_shape, maze.rows(), maze.cols(), self.zoom);
        let scale = |(x, y): Point| (x * SAMPLES as f32, y * SAMPLES as f32);
        let width = self.cell_size() * BRIDGE_WIDTH * SAMPLES as f32;
        self.bridges = bridge_sides(maze, &polygons, BRIDGE_INSET)
            .into_iter()
            .map(|(from, to)| (scale(from), scale(to), width.max(SAMPLES as f32), color))
            .collect();
        self
    }

    /// The picture's width and height, in pixels.
    pub(crate) fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    /// Each cell's centre, in pixels; a cell with no shape gets the corner.
    pub(crate) fn centres(&self) -> Vec<Point> {
        let samples = SAMPLES as f32;
        self.polygons
            .iter()
            .map(|polygon| {
                let count = polygon.len().max(1) as f32;
                let (x, y) = polygon.iter().fold((0.0, 0.0), |(x, y), point| (x + point.0, y + point.1));
                (x / count / samples, y / count / samples)
            })
            .collect()
    }

    /// How far the picture repeats across `maze`'s joined edges, in pixels.
    pub(crate) fn seam(&self, maze: &Maze) -> Seam {
        let (_, polygons) = cell_layout(maze.unit_shape, maze.rows(), maze.cols(), self.zoom);
        Seam::of(maze, &polygons)
    }

    /// How wide a cell is, in pixels.
    pub(crate) fn cell_size(&self) -> f32 {
        let polygon = self.polygons.iter().find(|polygon| !polygon.is_empty());
        polygon.map_or(1.0, |polygon| {
            let (low, high) = polygon
                .iter()
                .fold((f32::MAX, f32::MIN), |(low, high), point| (low.min(point.0), high.max(point.0)));
            (high - low) / SAMPLES as f32
        })
    }

    /// Draws every cell in its colour; cells coloured as the background are left out.
    pub(crate) fn draw(&self, colors: &[Vec<u32>], background: u32, perimeter: Option<u32>) -> RgbImage {
        self.draw_lit(colors, background, perimeter, |_, plain| plain)
    }

    /// As [`Painter::draw`], with each thin wall in `wall(middle, plain)`: the colour for a wall
    /// whose middle is at `middle`, in pixels, and whose own colour is `plain`.
    pub(crate) fn draw_lit(
        &self,
        colors: &[Vec<u32>],
        background: u32,
        perimeter: Option<u32>,
        wall: impl Fn(Point, u32) -> u32,
    ) -> RgbImage {
        let mut large = RgbImage::from_pixel(self.width * SAMPLES, self.height * SAMPLES, rgb(background));
        for (index, polygon) in self.polygons.iter().enumerate() {
            let color = colors[index / self.cols][index % self.cols];
            let shown = self.thin.as_ref().is_none_or(|thin| thin.passages[index]);
            if color != background && shown {
                let color = if self.thin.as_ref().is_some_and(|thin| thin.walls_only) {
                    crate::svg::blend(background, color, crate::svg::WALL_ONLY_TINT)
                } else {
                    color
                };
                fill(&mut large, polygon, rgb(color));
            }
        }
        if let Some(thin) = &self.thin {
            let samples = SAMPLES as f32;
            for &(index, (a, b)) in &thin.walls {
                let middle = ((a.0 + b.0) / 2.0 / samples, (a.1 + b.1) / 2.0 / samples);
                fill(
                    &mut large,
                    &bar(a, b, thin.width),
                    rgb(wall(
                        middle,
                        if thin.walls_only {
                            colors[index / self.cols][index % self.cols]
                        } else {
                            thin.color
                        },
                    )),
                );
            }
        }
        for &(from, to, width, color) in &self.bridges {
            fill(&mut large, &bar(from, to, width), rgb(color));
        }
        for (points, color) in &self.stairs {
            fill(&mut large, points, rgb(*color));
        }
        for &(from, to, color) in &self.stubs {
            let width = (to.0 - from.0).hypot(to.1 - from.1) * 0.45;
            fill(&mut large, &bar(from, to, width), rgb(color));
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
    use crate::maze::{Maze, OPEN};

    #[test]
    fn walls_only_paints_boundaries_with_owner_colors() {
        let maze = Maze::new(UnitShape::Square, 1, 2, OPEN);
        let painter = Painter::new(UnitShape::Square, 1, 2, 2.0).unwrap().with_walls_only(&maze, 3.0);
        let colors = vec![vec![0xff0000, 0x00ff00]];
        let image = painter.draw(&colors, 0, None);
        let pixel = |(x, y): Point| rgb_of(*image.get_pixel(x as u32, y as u32));
        let centres = painter.centres();
        assert_eq!(pixel(centres[0]), crate::svg::blend(0, colors[0][0], crate::svg::WALL_ONLY_TINT));
        assert_eq!(pixel(centres[1]), crate::svg::blend(0, colors[0][1], crate::svg::WALL_ONLY_TINT));
        assert_ne!(pixel(((centres[0].0 + centres[1].0) / 2.0, centres[0].1)), colors[0][0]);
        let thin = painter.thin.as_ref().unwrap();
        for &(index, (a, b)) in &thin.walls {
            let middle = ((a.0 + b.0) / (2 * SAMPLES) as f32, (a.1 + b.1) / (2 * SAMPLES) as f32);
            assert_eq!(pixel(middle), colors[0][index]);
        }
    }

    #[test]
    fn every_shape_paints_its_cells() {
        for shape in UnitShape::ALL {
            // A small Penrose grid is mostly void places; it is covered by its own tests.
            if matches!(shape, UnitShape::Penrose | UnitShape::AmmannBeenker) {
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

    /// With thin walls, an open grid is one passage: no pixel inside it lets the background through.
    #[test]
    fn thin_walls_leave_no_pinholes_between_passages() {
        let (open, wall, background) = (0x60_80_a0_u32, 0xff_ff_ff_u32, 0x00_00_00_u32);
        let mut holes = vec![];
        for (shape, zoom) in UnitShape::ALL
            .into_iter()
            .flat_map(|shape| [0.5, 1.0, 1.7].map(|zoom| (shape, zoom)))
        {
            let (rows, cols) = if matches!(shape, UnitShape::Penrose | UnitShape::AmmannBeenker) {
                (14, 14)
            } else {
                (8, 9)
            };
            let maze = Maze::new(shape, rows, cols, OPEN);
            let picture = Painter::new(shape, rows, cols, zoom)
                .unwrap()
                .with_thin_walls(&maze, wall, crate::geometry::walls::WALL_WIDTH)
                .draw(&vec![vec![open; cols]; rows], background, None);
            // A blend of the passage and the background, with no wall in it, is a hole.
            let [_, r, g, b] = open.to_be_bytes();
            let count = picture
                .pixels()
                .filter(|p| {
                    let [pr, pg, pb] = p.0;
                    let share = f32::from(pg) / f32::from(g);
                    share > 0.05
                        && share < 0.95
                        && (f32::from(pr) - f32::from(r) * share).abs() < 3.0
                        && (f32::from(pb) - f32::from(b) * share).abs() < 3.0
                })
                .count();
            if count > 0 {
                holes.push(format!("{shape} at {zoom}: {count}"));
            }
        }
        assert!(holes.is_empty(), "{holes:?}");
    }

    #[test]
    fn thicker_walls_cover_more_of_the_picture() {
        let maze = Maze::new(UnitShape::Square, 4, 4, OPEN);
        let colors = vec![vec![0x60_80_a0; 4]; 4];
        let walled = |width: f32| {
            let picture = Painter::new(UnitShape::Square, 4, 4, 1.0)
                .unwrap()
                .with_thin_walls(&maze, 0xff_ff_ff, width)
                .draw(&colors, 0, None);
            picture.pixels().filter(|p| p.0 == [255, 255, 255]).count()
        };
        let (thin, thick) = (walled(1.0), walled(8.0));
        assert!(thin > 0 && thick > thin * 4, "{thin} and {thick}");
    }

    #[test]
    fn square_cell_covers_the_expected_area() {
        let mut image = RgbImage::new(10, 10);
        fill(&mut image, &[(2.0, 2.0), (6.0, 2.0), (6.0, 5.0), (2.0, 5.0)], Rgb([9, 9, 9]));
        assert_eq!(image.pixels().filter(|p| p.0 == [9, 9, 9]).count(), 12);
    }

    #[test]
    fn unusable_sizes_are_refused() {
        assert_eq!(Painter::new(UnitShape::Square, 500, 500, 1.0).err(), Some(PictureError::TooLarge));
        assert_eq!(Painter::new(UnitShape::Square, 3, 3, 0.001).err(), Some(PictureError::Empty));
        assert_eq!(Painter::new(UnitShape::Square, 3, 3, 1e9).err(), Some(PictureError::TooLarge));
    }

    #[test]
    fn thin_walls_can_each_take_their_own_colour() {
        let mut maze = Maze::new(UnitShape::Square, 6, 6, OPEN);
        (0..6).for_each(|row| maze.data[row][3] = crate::maze::BLOCK);
        let painter = Painter::new(UnitShape::Square, 6, 6, 4.0)
            .unwrap()
            .with_thin_walls(&maze, 0x0011_2233, 3.0);
        let colors = vec![vec![0x0044_5566; 6]; 6];
        let red = rgb(0x00ff_0000);
        let (width, _) = painter.size();
        let left = |at: Point, plain| if at.0 < width as f32 / 2.0 { 0x00ff_0000 } else { plain };
        let picture = painter.draw_lit(&colors, 0, None, left);
        let reds: Vec<u32> = picture
            .enumerate_pixels()
            .filter(|(_, _, pixel)| **pixel == red)
            .map(|(x, _, _)| x)
            .collect();
        assert!(!reds.is_empty() && reds.iter().all(|&x| x < width / 2 + 4), "only walls on the left are red");
        assert!(painter.draw(&colors, 0, None).pixels().all(|pixel| *pixel != red));
    }

    #[test]
    fn a_wrapped_maze_picture_shows_its_seam_marks() {
        let mut maze = crate::engine::wrapped_blank(UnitShape::Square, 5, 6, crate::maze::Wrap::Both, 1.0).unwrap();
        maze.data.iter_mut().flatten().for_each(|cell| *cell = OPEN);
        let colors = vec![vec![0x00ff_ffff; 6]; 5];
        let painter = Painter::new(UnitShape::Square, 5, 6, 1.0).unwrap();
        let plain = painter.draw(&colors, 0, None);
        let marked = painter.with_seam_stubs(&maze).draw(&colors, 0, None);
        let first = rgb(pair_color(0));
        assert!(!plain.pixels().any(|&p| p == first));
        assert!(marked.pixels().any(|&p| p == first));
    }
}
