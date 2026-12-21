//! Outlines drawn by the app rather than read from a picture: built-in silhouettes and typed
//! text. Each becomes a black and white picture with the grid's proportions, which then cuts the
//! grid as an outline picture does.

use clap::ValueEnum;
use image::{Rgba, RgbaImage};
use skrifa::instance::{LocationRef, Size};
use skrifa::outline::{DrawSettings, OutlinePen};
use skrifa::{FontRef, MetadataProvider};

/// A built-in shape for the maze's outline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, ValueEnum)]
pub enum Silhouette {
    Heart,
    Star,
    Circle,
}

impl Silhouette {
    /// The name the command line, maze codes and presets use.
    pub fn name(self) -> &'static str {
        match self {
            Silhouette::Heart => "heart",
            Silhouette::Star => "star",
            Silhouette::Circle => "circle",
        }
    }

    /// The silhouette of this name, if there is one.
    pub fn named(name: &str) -> Option<Self> {
        Self::from_str(name.trim(), true).ok()
    }

    /// Whether a point lies inside, with both coordinates from -1 to 1, y growing downwards.
    fn holds(self, x: f32, y: f32) -> bool {
        match self {
            Silhouette::Circle => x * x + y * y <= 1.0,
            Silhouette::Heart => {
                // The classic heart curve, raised a little so it sits in the middle.
                let (x, y) = (x * 1.25, -(y * 1.25) + 0.2);
                let a = x * x + y * y - 1.0;
                a * a * a - x * x * y * y * y <= 0.0
            }
            Silhouette::Star => {
                let corners = star_corners();
                inside(&corners, (x, y))
            }
        }
    }
}

/// A five-pointed star's ten corners, its top point up.
fn star_corners() -> Vec<(f32, f32)> {
    (0..10)
        .map(|i| {
            let radius = if i % 2 == 0 { 1.0 } else { 0.45 };
            let angle = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
            (radius * angle.cos(), radius * angle.sin() + 0.1)
        })
        .collect()
}

/// Whether `point` is inside the polygon `corners`, by counting crossings.
fn inside(corners: &[(f32, f32)], (x, y): (f32, f32)) -> bool {
    let mut odd = false;
    for (i, &(x0, y0)) in corners.iter().enumerate() {
        let (x1, y1) = corners[(i + 1) % corners.len()];
        if (y0 > y) != (y1 > y) && x < x0 + (y - y0) * (x1 - x0) / (y1 - y0) {
            odd = !odd;
        }
    }
    odd
}

/// How many times wider than high a grid of `shape` laid out for `rows` by `cols` is.
pub(crate) fn aspect(shape: crate::maze::UnitShape, rows: usize, cols: usize) -> f32 {
    let (rows, cols) = crate::engine::blank::laid_out(shape, rows, cols);
    let (width, height) = crate::geometry::factory_for(shape, 1.0).wh_for(rows, cols);
    width as f32 / (height as f32).max(1.0)
}

/// A blank flat grid cut to `outline`, with how many unconnected parts were left out.
pub(crate) fn outlined_blank(
    shape: crate::maze::UnitShape,
    rows: usize,
    cols: usize,
    outline: &Outline,
) -> Result<(crate::maze::Maze, usize), super::GridError> {
    let picture = outline.picture(aspect(shape, rows, cols))?;
    let mut maze = crate::engine::blank_maze(shape, rows, cols, 1.0);
    let dropped = crate::engine::apply_mask(&mut maze, &picture)?;
    Ok((maze, dropped))
}

/// What cuts the grid: a silhouette or a line of text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outline {
    Shape(Silhouette),
    Text(String),
}

impl Outline {
    /// How presets store it: a silhouette's name, or `text:` and the letters.
    pub fn stored(&self) -> String {
        match self {
            Outline::Shape(silhouette) => silhouette.name().to_owned(),
            Outline::Text(text) => format!("text:{text}"),
        }
    }

    /// The outline a preset stored, if it names one.
    pub fn from_stored(stored: &str) -> Option<Self> {
        match stored.strip_prefix("text:") {
            Some(text) => Some(Outline::Text(text.chars().take(MOST_LETTERS).collect())),
            None => Silhouette::named(stored).map(Outline::Shape),
        }
    }
}

/// The longest side of an outline picture, in pixels.
const SIDE: f32 = 480.0;
/// Room left around the outline, as a share of each side.
const MARGIN: f32 = 0.04;
const INK: Rgba<u8> = Rgba([0, 0, 0, 255]);
const PAPER: Rgba<u8> = Rgba([255, 255, 255, 255]);

impl Outline {
    /// A picture of the outline, `aspect` times as wide as high, as the grid it cuts is.
    pub(crate) fn picture(&self, aspect: f32) -> Result<RgbaImage, super::GridError> {
        let aspect = if aspect.is_finite() && aspect > 0.0 {
            aspect.clamp(0.05, 20.0)
        } else {
            1.0
        };
        let (width, height) = if aspect >= 1.0 { (SIDE, SIDE / aspect) } else { (SIDE * aspect, SIDE) };
        let (width, height) = (width.round().max(8.0) as u32, height.round().max(8.0) as u32);
        match self {
            Outline::Shape(silhouette) => Ok(shape_picture(*silhouette, width, height)),
            Outline::Text(text) => text_picture(text, width, height),
        }
    }
}

fn shape_picture(silhouette: Silhouette, width: u32, height: u32) -> RgbaImage {
    // A square in the middle, as large as the margin lets it be.
    let side = width.min(height) as f32 * (1.0 - 2.0 * MARGIN);
    let (cx, cy) = (width as f32 / 2.0, height as f32 / 2.0);
    RgbaImage::from_fn(width, height, |x, y| {
        let (u, v) = ((x as f32 + 0.5 - cx) / (side / 2.0), (y as f32 + 0.5 - cy) / (side / 2.0));
        if silhouette.holds(u, v) { INK } else { PAPER }
    })
}

/// A straight piece of outline, from one point to another.
type Edge = ((f32, f32), (f32, f32));

/// The letters' outlines as straight edges, in font units with y growing downwards.
#[derive(Default)]
struct Edges {
    edges: Vec<Edge>,
    start: (f32, f32),
    at: (f32, f32),
    shift: f32,
}

impl Edges {
    fn to(&mut self, point: (f32, f32)) {
        if point != self.at {
            self.edges.push((self.at, point));
        }
        self.at = point;
    }

    fn place(&self, x: f32, y: f32) -> (f32, f32) {
        (x + self.shift, -y)
    }
}

/// Steps along each curve, enough for a smooth edge at the picture's size.
const CURVE_STEPS: usize = 8;

impl OutlinePen for Edges {
    fn move_to(&mut self, x: f32, y: f32) {
        self.start = self.place(x, y);
        self.at = self.start;
    }

    fn line_to(&mut self, x: f32, y: f32) {
        let point = self.place(x, y);
        self.to(point);
    }

    fn quad_to(&mut self, cx0: f32, cy0: f32, x: f32, y: f32) {
        let (from, control, end) = (self.at, self.place(cx0, cy0), self.place(x, y));
        for step in 1..=CURVE_STEPS {
            let t = step as f32 / CURVE_STEPS as f32;
            let s = 1.0 - t;
            let point = (
                s * s * from.0 + 2.0 * s * t * control.0 + t * t * end.0,
                s * s * from.1 + 2.0 * s * t * control.1 + t * t * end.1,
            );
            self.to(point);
        }
    }

    fn curve_to(&mut self, cx0: f32, cy0: f32, cx1: f32, cy1: f32, x: f32, y: f32) {
        let (from, a, b, end) = (self.at, self.place(cx0, cy0), self.place(cx1, cy1), self.place(x, y));
        for step in 1..=CURVE_STEPS {
            let t = step as f32 / CURVE_STEPS as f32;
            let s = 1.0 - t;
            let mix = |p: f32, q: f32, r: f32, w: f32| {
                s * s * s * p + 3.0 * s * s * t * q + 3.0 * s * t * t * r + t * t * t * w
            };
            self.to((mix(from.0, a.0, b.0, end.0), mix(from.1, a.1, b.1, end.1)));
        }
    }

    fn close(&mut self) {
        let start = self.start;
        self.to(start);
    }
}

/// The most letters a text outline takes.
pub const MOST_LETTERS: usize = 24;

/// The letters of `text` in the bundled font, joined by a bar along their foot, filling the
/// picture's width or height.
fn text_picture(text: &str, width: u32, height: u32) -> Result<RgbaImage, super::GridError> {
    let text = text.trim();
    if text.is_empty() {
        return Err(super::GridError::OutlineNoText);
    }
    if text.chars().count() > MOST_LETTERS {
        return Err(super::GridError::OutlineTooLong(MOST_LETTERS));
    }
    let font =
        FontRef::new(epaint_default_fonts::HACK_REGULAR).map_err(|e| super::GridError::OutlineFont(e.to_string()))?;
    let size = Size::new(100.0);
    let (charmap, glyphs) = (font.charmap(), font.outline_glyphs());
    let metrics = font.glyph_metrics(size, LocationRef::default());
    let mut pen = Edges::default();
    for letter in text.chars() {
        let Some(id) = charmap.map(letter) else {
            pen.shift += 60.0;
            continue;
        };
        if let Some(glyph) = glyphs.get(id) {
            let _ = glyph.draw(DrawSettings::unhinted(size, LocationRef::default()), &mut pen);
        }
        pen.shift += metrics.advance_width(id).unwrap_or(60.0);
    }
    if pen.edges.is_empty() {
        return Err(super::GridError::OutlineNoLetters);
    }
    // A bar along the foot of the letters joins them into one outline.
    let (left, right) = pen
        .edges
        .iter()
        .flat_map(|&(a, b)| [a.0, b.0])
        .fold((f32::MAX, f32::MIN), |(l, r), x| (l.min(x), r.max(x)));
    // In font units, y up from the baseline; the letters' edges are already placed.
    pen.shift = 0.0;
    let (below, above) = (-7.0, 2.0);
    pen.move_to(left, below);
    pen.line_to(right, below);
    pen.line_to(right, above);
    pen.line_to(left, above);
    pen.close();
    let (low, high) = pen
        .edges
        .iter()
        .flat_map(|&(a, b)| [a.1, b.1])
        .fold((f32::MAX, f32::MIN), |(l, h), y| (l.min(y), h.max(y)));
    // Fit the letters' box in the picture, leaving the margin.
    let (span_x, span_y) = (right - left, high - low);
    let room = (width as f32 * (1.0 - 2.0 * MARGIN), height as f32 * (1.0 - 2.0 * MARGIN));
    let scale = (room.0 / span_x).min(room.1 / span_y);
    let offset =
        ((width as f32 - span_x * scale) / 2.0 - left * scale, (height as f32 - span_y * scale) / 2.0 - low * scale);
    let edges: Vec<_> = pen
        .edges
        .iter()
        .map(|&(a, b)| {
            let at = |p: (f32, f32)| (p.0 * scale + offset.0, p.1 * scale + offset.1);
            (at(a), at(b))
        })
        .collect();
    let mut ink = fill(&edges, width, height);
    // Strokes thickened, so the thin parts of letters still hold passages.
    thicken(&mut ink, width, height, (3.0 * scale).round() as usize);
    Ok(RgbaImage::from_fn(width, height, |x, y| if ink[(y * width + x) as usize] { INK } else { PAPER }))
}

/// Pixels inside `edges` by the nonzero rule, row by row.
fn fill(edges: &[Edge], width: u32, height: u32) -> Vec<bool> {
    let mut ink = vec![false; (width * height) as usize];
    let mut crossings: Vec<(f32, i32)> = vec![];
    for y in 0..height {
        let line = y as f32 + 0.5;
        crossings.clear();
        for &((x0, y0), (x1, y1)) in edges {
            if (y0 <= line) != (y1 <= line) {
                let x = x0 + (line - y0) * (x1 - x0) / (y1 - y0);
                crossings.push((x, if y1 > y0 { 1 } else { -1 }));
            }
        }
        crossings.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut winding = 0;
        for pair in crossings.windows(2) {
            winding += pair[0].1;
            if winding != 0 {
                let from = (pair[0].0 - 0.5).ceil().max(0.0) as u32;
                let to = ((pair[1].0 - 0.5).floor().min(width as f32 - 1.0)).max(-1.0) as i64;
                for x in from as i64..=to {
                    ink[(y * width) as usize + x as usize] = true;
                }
            }
        }
    }
    ink
}

/// Grows the ink by `reach` pixels each way.
fn thicken(ink: &mut [bool], width: u32, height: u32, reach: usize) {
    if reach == 0 {
        return;
    }
    let (w, h) = (width as usize, height as usize);
    let mut across = vec![false; ink.len()];
    for y in 0..h {
        for x in 0..w {
            let (from, to) = (x.saturating_sub(reach), (x + reach).min(w - 1));
            across[y * w + x] = (from..=to).any(|i| ink[y * w + i]);
        }
    }
    for y in 0..h {
        for x in 0..w {
            let (from, to) = (y.saturating_sub(reach), (y + reach).min(h - 1));
            ink[y * w + x] = (from..=to).any(|j| across[j * w + x]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{apply_mask, blank_maze};
    use crate::maze::{BLOCK, UnitShape};

    fn inked(picture: &RgbaImage) -> f32 {
        picture.pixels().filter(|p| p.0[0] == 0).count() as f32 / (picture.width() * picture.height()) as f32
    }

    #[test]
    fn each_silhouette_fills_the_middle_and_keeps_the_proportions() {
        for silhouette in Silhouette::value_variants() {
            let picture = Outline::Shape(*silhouette).picture(2.0).unwrap();
            assert_eq!(picture.width(), 2 * picture.height(), "{silhouette:?}");
            let (w, h) = (picture.width() / 2, picture.height() / 2);
            assert_eq!(picture.get_pixel(w, h).0[0], 0, "{silhouette:?}: the middle is inside");
            assert_eq!(picture.get_pixel(1, 1).0[0], 255, "{silhouette:?}: a corner is outside");
            assert!((0.1..0.5).contains(&inked(&picture)), "{silhouette:?}");
            assert_eq!(Silhouette::named(silhouette.name()), Some(*silhouette));
        }
    }

    #[test]
    fn text_becomes_one_outline_that_cuts_a_grid_into_one_part() {
        let picture = Outline::Text("MAZE".to_owned()).picture(3.0).unwrap();
        assert!((0.15..0.8).contains(&inked(&picture)), "{}", inked(&picture));
        for shape in [UnitShape::Square, UnitShape::Hexagon] {
            let mut maze = blank_maze(shape, 31, 91, 1.0);
            let dropped = apply_mask(&mut maze, &picture).unwrap();
            assert_eq!(dropped, 0, "{shape}: the bar joins the letters");
            let kept = maze.data.iter().flatten().filter(|&&c| c == BLOCK).count();
            assert!(kept > 31 * 91 / 6, "{shape}: {kept}");
        }
        assert!(Outline::Text("  ".to_owned()).picture(1.0).is_err());
        assert!(Outline::Text("x".repeat(MOST_LETTERS + 1)).picture(1.0).is_err());
    }
}
