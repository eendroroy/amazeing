//! Cells with slightly rounded corners, as the window and the pictures draw them.

use super::Point;

/// How far along each edge a cell's corners are rounded, in pixels at zoom 1, before
/// [`MAX_ROUNDING`] keeps it to a share of short edges.
const ROUNDING: f32 = 4.0;
/// The most of an edge a rounded corner takes from either end.
const MAX_ROUNDING: f32 = 0.3;
/// Corners blunter than this, in radians, are points along a curve and stay as they are.
const SHARPEST_KEPT: f32 = 2.6;

/// How many points each rounded corner of a grid of `cells` gets: fewer as cells grow many and
/// small, and none past that, when corners stay sharp.
pub(crate) fn corner_samples(cells: usize) -> usize {
    match cells {
        0..=10_000 => 5,
        10_001..=60_000 => 3,
        _ => 0,
    }
}

/// Every cell's polygon, laid out at `zoom`, with its corners rounded.
pub(crate) fn soften(polygons: &[Vec<Point>], zoom: f32) -> Vec<Vec<Point>> {
    let samples = corner_samples(polygons.len());
    polygons.iter().map(|polygon| rounded(polygon, zoom, samples)).collect()
}

/// `polygon`, laid out at `zoom`, with each corner a short curve of `samples` points. Points
/// along a curved side, such as a ring cell's arcs, are not corners: a corner's curve reaches
/// along them, and the points it passes are left out.
pub(crate) fn rounded(polygon: &[Point], zoom: f32, samples: usize) -> Vec<Point> {
    let n = polygon.len();
    if n < 3 || samples < 2 {
        return polygon.to_vec();
    }
    let at = |i: usize| polygon[i % n];
    let length = |i: usize| distance(at(i), at(i + 1));
    let corners: Vec<usize> = (0..n).filter(|&i| is_corner(at(i + n - 1), at(i), at(i + 1))).collect();
    if corners.is_empty() {
        return polygon.to_vec();
    }
    // Along the outline from each corner to the next, and so how far each corner may reach.
    let sides: Vec<f32> = corners
        .iter()
        .enumerate()
        .map(|(k, &from)| {
            let to = corners[(k + 1) % corners.len()];
            let steps = (to + n - from - 1) % n + 1;
            (from..from + steps).map(length).sum()
        })
        .collect();
    let reach: Vec<f32> = (0..corners.len())
        .map(|k| {
            let before = sides[(k + corners.len() - 1) % corners.len()];
            (ROUNDING * zoom).min(MAX_ROUNDING * before).min(MAX_ROUNDING * sides[k])
        })
        .collect();

    let mut out = Vec::with_capacity(n + corners.len() * samples);
    for (k, &corner) in corners.iter().enumerate() {
        let next = corners[(k + 1) % corners.len()];
        let p = at(corner);
        let from = along(polygon, corner, reach[k], false);
        let to = along(polygon, corner, reach[k], true);
        // A quadratic curve from one side to the other, pulled toward the corner.
        for step in 0..samples {
            let t = step as f32 / (samples - 1) as f32;
            let (u, v, w) = ((1.0 - t) * (1.0 - t), 2.0 * t * (1.0 - t), t * t);
            out.push((u * from.0 + v * p.0 + w * to.0, u * from.1 + v * p.1 + w * to.1));
        }
        // The points between this corner and the next that neither curve passes.
        let steps = (next + n - corner - 1) % n + 1;
        let (mut gone, side) = (0.0, sides[k]);
        for i in corner + 1..corner + steps {
            gone += length(i - 1);
            if gone > reach[k] && side - gone > reach[(k + 1) % corners.len()] {
                out.push(at(i));
            }
        }
    }
    out
}

/// Whether `p` turns sharply enough between `a` and `b` to be rounded.
fn is_corner(a: Point, p: Point, b: Point) -> bool {
    let (to_a, to_b) = ((a.0 - p.0, a.1 - p.1), (b.0 - p.0, b.1 - p.1));
    let (la, lb) = (to_a.0.hypot(to_a.1), to_b.0.hypot(to_b.1));
    if la <= f32::EPSILON || lb <= f32::EPSILON {
        return false;
    }
    ((to_a.0 * to_b.0 + to_a.1 * to_b.1) / (la * lb)).clamp(-1.0, 1.0).acos() <= SHARPEST_KEPT
}

fn distance(a: Point, b: Point) -> f32 {
    (b.0 - a.0).hypot(b.1 - a.1)
}

/// The point `reach` along the outline from corner `from`, forward or back.
fn along(polygon: &[Point], from: usize, reach: f32, forward: bool) -> Point {
    let n = polygon.len();
    let step = |i: usize| if forward { (i + 1) % n } else { (i + n - 1) % n };
    let (mut here, mut left) = (from, reach);
    for _ in 0..n {
        let there = step(here);
        let (a, b) = (polygon[here], polygon[there]);
        let length = distance(a, b);
        if length >= left {
            let t = if length > 0.0 { left / length } else { 0.0 };
            return (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
        }
        left -= length;
        here = there;
    }
    polygon[from]
}
