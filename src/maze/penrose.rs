//! The Penrose layout of thick and thin rhombi, which never repeats.
//!
//! A wheel of ten triangles is split by the golden ratio until its triangles have unit rhombus
//! edges, and the pairs that share a base are joined. The rhombi wholly inside the area are kept.
//!
//! A row is a band one edge high, holding the rhombi whose centres are in it, left to right and
//! in the middle of the row's columns; the other columns are void. The area is as wide as the
//! columns times [`COLUMN`], so the numbers of rows and columns alone decide the layout.

use std::cell::RefCell;
use std::collections::HashMap;
use std::f64::consts::PI;
use std::rc::Rc;

/// Width of the area for each column, in rhombus edges. A band holds about 1.23 rhombi for each
/// edge of width on average, and at times well above that.
pub const COLUMN: f64 = 0.45;
/// Positions closer than this count as the same.
const CLOSE: f64 = 1e-6;
/// Layouts kept at once, on each thread.
const KEPT: usize = 4;

pub type Corner = (f64, f64);

/// Half a rhombus: whether it is half of a thick one, its apex, and the ends of its base.
#[derive(Clone, Copy)]
struct Half {
    thick: bool,
    apex: Corner,
    base: [Corner; 2],
}

pub struct Penrose {
    /// The corners of the rhombus in each place of the grid, row by row.
    corners: Vec<Option<[Corner; 4]>>,
    /// The places touching each one, going round it.
    neighbours: Vec<Vec<usize>>,
}

fn between(a: Corner, b: Corner, t: f64) -> Corner {
    (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
}

fn middle(a: Corner, b: Corner) -> Corner {
    between(a, b, 0.5)
}

/// The neighbours of each rhombus: those across its sides, going round it.
fn adjacency(corners: &[[Corner; 4]]) -> Vec<Vec<usize>> {
    let mut sides: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
    for (cell, c) in corners.iter().enumerate() {
        for i in 0..4 {
            sides.entry(key(middle(c[i], c[(i + 1) % 4]))).or_default().push(cell);
        }
    }
    corners
        .iter()
        .enumerate()
        .map(|(cell, c)| {
            let centre = middle(c[0], c[2]);
            let mut found: Vec<(f64, usize)> = (0..4)
                .filter_map(|i| {
                    let side = middle(c[i], c[(i + 1) % 4]);
                    let next = sides[&key(side)].iter().copied().find(|&n| n != cell)?;
                    Some(((side.1 - centre.1).atan2(side.0 - centre.0), next))
                })
                .collect();
            found.sort_by(|a, b| a.0.total_cmp(&b.0));
            found.into_iter().map(|(_, next)| next).collect()
        })
        .collect()
}

/// Which rhombi belong to the largest part joined by sides; the boundary can leave a few apart.
fn largest_part(neighbours: &[Vec<usize>]) -> Vec<bool> {
    let mut part = vec![usize::MAX; neighbours.len()];
    let mut sizes = Vec::new();
    for start in 0..neighbours.len() {
        if part[start] != usize::MAX {
            continue;
        }
        let (mut stack, mut size) = (vec![start], 0);
        part[start] = sizes.len();
        while let Some(cell) = stack.pop() {
            size += 1;
            for &next in &neighbours[cell] {
                if part[next] == usize::MAX {
                    part[next] = sizes.len();
                    stack.push(next);
                }
            }
        }
        sizes.push(size);
    }
    let largest = (0..sizes.len()).max_by_key(|&i| sizes[i]);
    part.into_iter().map(|p| Some(p) == largest).collect()
}

/// A point rounded, so that the same point reached two ways is found again.
fn key(p: Corner) -> (i64, i64) {
    ((p.0 * 1e6).round() as i64, (p.1 * 1e6).round() as i64)
}

fn split(half: Half, into: &mut Vec<Half>) {
    let ratio = 2.0 / (1.0 + 5f64.sqrt());
    let Half { thick, apex: a, base: [b, c] } = half;
    let half = |thick, apex, from, to| Half { thick, apex, base: [from, to] };
    if thick {
        let q = between(b, a, ratio);
        let r = between(b, c, ratio);
        into.extend([half(true, r, c, a), half(true, q, r, b), half(false, r, q, a)]);
    } else {
        let p = between(a, b, ratio);
        into.extend([half(false, c, p, b), half(true, p, c, a)]);
    }
}

impl Penrose {
    /// The rhombi wholly inside an area of `width` by `height` edges around the middle of the
    /// wheel, with their corners measured from its top left.
    fn rhombi(width: f64, height: f64) -> Vec<[Corner; 4]> {
        let golden = (1.0 + 5f64.sqrt()) / 2.0;
        let reach = (width / 2.0).hypot(height / 2.0) + 2.0;
        let levels = (reach / (PI / 10.0).cos()).log(golden).ceil() as i32;
        let radius = golden.powi(levels);
        let spoke = |i: i32| {
            let (sin, cos) = (f64::from(2 * i - 1) * PI / 10.0).sin_cos();
            (radius * cos, radius * sin)
        };
        let mut halves: Vec<Half> = (0..10)
            .map(|i| {
                let (mut b, mut c) = (spoke(i), spoke(i + 1));
                if i % 2 == 0 {
                    std::mem::swap(&mut b, &mut c);
                }
                Half {
                    thick: false,
                    apex: (0.0, 0.0),
                    base: [b, c],
                }
            })
            .collect();
        // Triangles wholly outside the area are dropped as they are split.
        let near = |h: &Half| {
            let all = [h.apex, h.base[0], h.base[1]];
            let outside = |axis: fn(Corner) -> f64, limit: f64| {
                all.iter().all(|&p| axis(p) > limit) || all.iter().all(|&p| axis(p) < -limit)
            };
            !outside(|p| p.0, width / 2.0 + 2.0) && !outside(|p| p.1, height / 2.0 + 2.0)
        };
        for _ in 0..levels {
            let mut next = Vec::new();
            for half in halves {
                split(half, &mut next);
            }
            next.retain(near);
            halves = next;
        }

        let mut waiting: HashMap<(i64, i64), Half> = HashMap::new();
        let mut corners = Vec::new();
        for half in halves {
            let base = key(middle(half.base[0], half.base[1]));
            let Some(other) = waiting.remove(&base).filter(|other| other.thick == half.thick) else {
                waiting.insert(base, half);
                continue;
            };
            let rhombus = [half.apex, half.base[0], other.apex, half.base[1]];
            let inside = |p: &Corner| p.0.abs() <= width / 2.0 + CLOSE && p.1.abs() <= height / 2.0 + CLOSE;
            if rhombus.iter().all(inside) {
                corners.push(rhombus.map(|p| (p.0 + width / 2.0, p.1 + height / 2.0)));
            }
        }
        let joined = largest_part(&adjacency(&corners));
        corners
            .into_iter()
            .zip(joined)
            .filter_map(|(c, joined)| joined.then_some(c))
            .collect()
    }

    pub fn new(rows: usize, cols: usize) -> Self {
        let mut bands: Vec<Vec<[Corner; 4]>> = vec![Vec::new(); rows];
        for c in Self::rhombi(cols as f64 * COLUMN, rows as f64) {
            // The allowance keeps a centre on a boundary in one band on every platform.
            let band = (middle(c[0], c[2]).1 + CLOSE).floor() as usize;
            bands[band.min(rows - 1)].push(c);
        }
        let mut places: Vec<Option<[Corner; 4]>> = vec![None; rows * cols];
        for (row, mut band) in bands.into_iter().enumerate() {
            band.sort_by_key(|c| key(middle(c[0], c[2])));
            // Only a few columns are too few for a band; then its rightmost rhombi are left out.
            band.truncate(cols);
            let from = (cols - band.len()) / 2;
            for (i, c) in band.into_iter().enumerate() {
                places[row * cols + from + i] = Some(c);
            }
        }
        let (taken, kept): (Vec<usize>, Vec<[Corner; 4]>) =
            places.iter().enumerate().filter_map(|(i, c)| c.map(|c| (i, c))).unzip();
        let mut neighbours = vec![Vec::new(); places.len()];
        for (&place, found) in taken.iter().zip(adjacency(&kept)) {
            neighbours[place] = found.into_iter().map(|n| taken[n]).collect();
        }
        Self { corners: places, neighbours }
    }

    /// The layout of this size, worked out if it is not at hand.
    pub fn of(rows: usize, cols: usize) -> Rc<Self> {
        type Kept = Vec<((usize, usize), Rc<Penrose>)>;
        thread_local! {
            static LAYOUTS: RefCell<Kept> = const { RefCell::new(Vec::new()) };
        }
        let key = (rows, cols);
        LAYOUTS.with_borrow_mut(|kept| {
            if let Some((_, layout)) = kept.iter().find(|(other, _)| *other == key) {
                return layout.clone();
            }
            let layout = Rc::new(Self::new(rows, cols));
            kept.truncate(KEPT - 1);
            kept.insert(0, (key, layout.clone()));
            layout
        })
    }

    /// The corners of the rhombus in a place, in edges; `None` where there is none.
    pub fn corners(&self, place: usize) -> Option<&[Corner; 4]> {
        self.corners[place].as_ref()
    }

    /// The places touching `place`, going round it.
    pub fn neighbours(&self, place: usize) -> &[usize] {
        &self.neighbours[place]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rhombi_have_unit_edges_mutual_neighbours_and_fit_their_rows() {
        for (rows, cols) in
            [(4, 8), (11, 19), (20, 33), (21, 20), (64, 107), (100, 12), (12, 200), (101, 18), (500, 10)]
        {
            let layout = Penrose::new(rows, cols);
            let width = cols as f64 * COLUMN;
            let all = Penrose::rhombi(width, rows as f64).len();
            let placed = layout.corners.iter().flatten().count();
            assert_eq!(placed, all, "{rows} by {cols}: a band overflowed");
            if rows.min(cols) >= 10 {
                assert!(placed as f64 > rows as f64 * width * 0.6, "{rows} by {cols}: {placed}");
            }
            for (place, c) in layout.corners.iter().enumerate() {
                let next = layout.neighbours(place);
                let Some(c) = c else {
                    assert!(next.is_empty());
                    continue;
                };
                for i in 0..4 {
                    let (a, b) = (c[i], c[(i + 1) % 4]);
                    assert!(((a.0 - b.0).hypot(a.1 - b.1) - 1.0).abs() < 1e-6, "{place}");
                }
                assert!(!next.is_empty() && next.len() <= 4);
                // Away from the boundary there is a rhombus across every side.
                let centre = middle(c[0], c[2]);
                if centre.0 > 3.0 && centre.0 < width - 3.0 && centre.1 > 3.0 && centre.1 < rows as f64 - 3.0 {
                    assert_eq!(next.len(), 4, "{rows} by {cols}: {place}");
                }
                assert!(next.iter().all(|&n| n != place && layout.neighbours(n).contains(&place)));
            }
        }
    }
}
