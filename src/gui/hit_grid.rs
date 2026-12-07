type Point = (f32, f32);

/// Uniform bucket grid over cell polygons: a point query only inspects the few cells whose
/// (tolerance-expanded) bounding box overlaps the bucket, instead of scanning every cell.
pub(crate) struct HitGrid {
    origin: Point,
    bucket: f32,
    nx: usize,
    ny: usize,
    tolerance: f32,
    buckets: Vec<Vec<u32>>,
}

impl HitGrid {
    /// `polygons` are convex; `tolerance` is how far outside a polygon a click still selects it
    /// (so clicks in the gap between cells pick the closest cell).
    pub(crate) fn new<'a>(polygons: impl Iterator<Item = &'a [Point]> + Clone, tolerance: f32) -> Self {
        let boxes: Vec<(Point, Point)> = polygons.map(bounding_box).collect();
        let (mut lo, mut hi) = ((f32::MAX, f32::MAX), (f32::MIN, f32::MIN));
        let mut extent_sum = 0.;
        for (a, b) in boxes.iter().filter(|(a, _)| a.0 <= f32::MAX) {
            lo = (lo.0.min(a.0), lo.1.min(a.1));
            hi = (hi.0.max(b.0), hi.1.max(b.1));
            extent_sum += (b.0 - a.0).max(b.1 - a.1);
        }
        if boxes.is_empty() {
            return Self {
                origin: (0., 0.),
                bucket: 1.,
                nx: 0,
                ny: 0,
                tolerance,
                buckets: vec![],
            };
        }
        lo = (lo.0 - tolerance, lo.1 - tolerance);
        hi = (hi.0 + tolerance, hi.1 + tolerance);
        let bucket = (extent_sum / boxes.len() as f32).max(1.);
        let nx = (((hi.0 - lo.0) / bucket).floor() as usize + 1).max(1);
        let ny = (((hi.1 - lo.1) / bucket).floor() as usize + 1).max(1);
        let mut grid = Self {
            origin: lo,
            bucket,
            nx,
            ny,
            tolerance,
            buckets: vec![vec![]; nx * ny],
        };
        for (index, (a, b)) in boxes.iter().enumerate() {
            let (x0, y0) = grid.coords((a.0 - tolerance, a.1 - tolerance));
            let (x1, y1) = grid.coords((b.0 + tolerance, b.1 + tolerance));
            for y in y0..=y1 {
                for x in x0..=x1 {
                    grid.buckets[y * nx + x].push(index as u32);
                }
            }
        }
        grid
    }

    fn coords(&self, (x, y): Point) -> (usize, usize) {
        let clamp = |v: f32, n: usize| (((v / self.bucket).floor().max(0.)) as usize).min(n - 1);
        (clamp(x - self.origin.0, self.nx), clamp(y - self.origin.1, self.ny))
    }

    /// Index of the cell under `p`; failing that, the closest cell within the tolerance.
    pub(crate) fn query<'a>(&self, p: Point, polygon: impl Fn(usize) -> &'a [Point]) -> Option<usize> {
        if self.buckets.is_empty() {
            return None;
        }
        let (x, y) = (p.0 - self.origin.0, p.1 - self.origin.1);
        if x < 0. || y < 0. || x > self.nx as f32 * self.bucket || y > self.ny as f32 * self.bucket {
            return None;
        }
        let (bx, by) = self.coords(p);
        let mut best: Option<(f32, usize)> = None;
        for &candidate in &self.buckets[by * self.nx + bx] {
            let poly = polygon(candidate as usize);
            let distance = if contains(poly, p) { 0. } else { distance_to(poly, p) };
            if distance <= self.tolerance && best.is_none_or(|(d, _)| distance < d) {
                best = Some((distance, candidate as usize));
            }
        }
        best.map(|(_, index)| index)
    }
}

fn bounding_box(poly: &[Point]) -> (Point, Point) {
    poly.iter().fold(((f32::MAX, f32::MAX), (f32::MIN, f32::MIN)), |(lo, hi), p| {
        ((lo.0.min(p.0), lo.1.min(p.1)), (hi.0.max(p.0), hi.1.max(p.1)))
    })
}

/// Whether `p` is in the polygon, of either winding order. In a convex one, points on an edge count
/// as inside.
pub(crate) fn contains(poly: &[Point], p: Point) -> bool {
    let n = poly.len();
    if n < 3 {
        return false;
    }
    let (mut positive, mut negative) = (false, false);
    for i in 0..n {
        let (a, b) = (poly[i], poly[(i + 1) % n]);
        let cross = (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0);
        positive |= cross > 0.;
        negative |= cross < 0.;
        if positive && negative {
            // Outside, unless the polygon is not convex.
            return !is_convex(poly) && crosses_oddly(poly, p);
        }
    }
    true
}

fn is_convex(poly: &[Point]) -> bool {
    let n = poly.len();
    let (mut positive, mut negative) = (false, false);
    for i in 0..n {
        let (a, b, c) = (poly[i], poly[(i + 1) % n], poly[(i + 2) % n]);
        let turn = (b.0 - a.0) * (c.1 - b.1) - (b.1 - a.1) * (c.0 - b.0);
        positive |= turn > 1e-3;
        negative |= turn < -1e-3;
    }
    !(positive && negative)
}

/// Whether a ray to the right of `p` crosses the edges an odd number of times.
fn crosses_oddly(poly: &[Point], p: Point) -> bool {
    let n = poly.len();
    (0..n)
        .filter(|&i| {
            let (a, b) = (poly[i], poly[(i + 1) % n]);
            (a.1 > p.1) != (b.1 > p.1) && p.0 < a.0 + (p.1 - a.1) / (b.1 - a.1) * (b.0 - a.0)
        })
        .count()
        % 2
        == 1
}

/// How far `p` is from the nearest side of `poly`.
pub(super) fn distance_to(poly: &[Point], p: Point) -> f32 {
    let n = poly.len();
    (0..n)
        .map(|i| {
            let (a, b) = (poly[i], poly[(i + 1) % n]);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let length_sq = dx * dx + dy * dy;
            let t = if length_sq == 0. {
                0.
            } else {
                (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / length_sq).clamp(0., 1.)
            };
            ((a.0 + t * dx - p.0).powi(2) + (a.1 + t * dy - p.1).powi(2)).sqrt()
        })
        .fold(f32::MAX, f32::min)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::{BORDER, MARGIN};
    use crate::maze::UnitShape;

    fn shape_polygons(shape: UnitShape, rows: usize, cols: usize, zoom: f32) -> Vec<Vec<Point>> {
        let maze = crate::engine::blank_maze(shape, rows, cols, zoom);
        crate::geometry::cell_layout(shape, maze.rows(), maze.cols(), zoom).1
    }

    #[test]
    fn contains_handles_both_windings_and_edges() {
        let ccw = [(0., 0.), (2., 0.), (2., 2.), (0., 2.)];
        let cw: Vec<Point> = ccw.iter().rev().copied().collect();
        for poly in [&ccw[..], &cw[..]] {
            assert!(contains(poly, (1., 1.)));
            assert!(contains(poly, (2., 1.)));
            assert!(!contains(poly, (2.1, 1.)));
        }
    }

    #[test]
    fn gap_clicks_pick_the_closest_cell() {
        let a = [(0., 0.), (10., 0.), (10., 10.), (0., 10.)];
        let b = [(14., 0.), (24., 0.), (24., 10.), (14., 10.)];
        let polys = [a.to_vec(), b.to_vec()];
        let grid = HitGrid::new(polys.iter().map(|p| p.as_slice()), 4.);
        let at = |p| grid.query(p, |i| polys[i].as_slice());
        assert_eq!(at((11., 5.)), Some(0));
        assert_eq!(at((13., 5.)), Some(1));
        assert_eq!(at((30., 5.)), None);
        assert_eq!(at((-50., 5.)), None);
    }

    #[test]
    fn every_shape_maps_centres_and_random_points_like_brute_force() {
        for shape in UnitShape::ALL {
            let polys = shape_polygons(shape, 12, 12, 1.);
            let tolerance = BORDER;
            let grid = HitGrid::new(polys.iter().map(|p| p.as_slice()), tolerance);
            let at = |p| grid.query(p, |i| polys[i].as_slice());
            // A place past the end of a ring has no polygon.
            for (i, poly) in polys.iter().enumerate().filter(|(_, poly)| !poly.is_empty()) {
                let n = poly.len() as f32;
                let centre = (poly.iter().map(|p| p.0).sum::<f32>() / n, poly.iter().map(|p| p.1).sum::<f32>() / n);
                assert_eq!(at(centre), Some(i), "{shape} cell {i}");
            }
            let (lo, hi) = polys.iter().fold(((f32::MAX, f32::MAX), (0f32, 0f32)), |(lo, hi), poly| {
                let (a, b) = bounding_box(poly);
                ((lo.0.min(a.0), lo.1.min(a.1)), (hi.0.max(b.0), hi.1.max(b.1)))
            });
            assert!(lo.0 >= MARGIN * 0.5, "{shape} polygons start inside margin");
            let mut seed = 12345u32;
            let mut next = || {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                (seed >> 8) as f32 / (1u32 << 24) as f32
            };
            for _ in 0..4000 {
                let p = (lo.0 - 10. + next() * (hi.0 - lo.0 + 20.), lo.1 - 10. + next() * (hi.1 - lo.1 + 20.));
                let reference = polys
                    .iter()
                    .enumerate()
                    .map(|(i, poly)| (if contains(poly, p) { 0. } else { distance_to(poly, p) }, i))
                    .filter(|(d, _)| *d <= tolerance)
                    .min_by(|a, b| a.0.total_cmp(&b.0));
                match (at(p), reference) {
                    (Some(found), Some((d, _))) => {
                        let found_distance =
                            if contains(&polys[found], p) { 0. } else { distance_to(&polys[found], p) };
                        assert!((found_distance - d).abs() < 1e-3, "{shape} {p:?}");
                    }
                    (None, None) => {}
                    other => panic!("{shape} {p:?}: {other:?}"),
                }
            }
        }
    }
}
