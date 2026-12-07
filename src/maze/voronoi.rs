//! The Voronoi layout: one point in every grid square, moved at random inside it, and for each
//! point a cell of the area nearer to it than to any other.
//!
//! Cells are numbered like their squares, row by row. The same size and seed give the same cells,
//! worked out once and then kept.

use crate::maze::Random;
use crate::maze::layout_cache::LayoutCache;
use std::cell::RefCell;
use std::rc::Rc;

/// How far a point may move, as a share of its square.
const SPREAD: f64 = 0.8;
/// Cells sharing less edge than this, in squares, are not neighbours.
const LEAST_EDGE: f64 = 0.15;

pub type Corner = (f64, f64);

pub struct Voronoi {
    /// The corners of each cell, in squares, going round it, without its very short edges.
    corners: Vec<Vec<Corner>>,
    /// The corners of each cell with every edge, which meet its neighbours' exactly.
    tiles: Vec<Vec<Corner>>,
    /// The neighbours of each cell, going round it.
    neighbours: Vec<Vec<usize>>,
}

impl Voronoi {
    pub fn new(rows: usize, cols: usize, seed: u32) -> Self {
        let mut random = Random::new(seed);
        let mut moved = || 0.5 + (random.below(1 << 20) as f64 / f64::from(1 << 20) - 0.5) * SPREAD;
        let sites: Vec<Corner> = (0..rows * cols)
            .map(|i| ((i % cols) as f64 + moved(), (i / cols) as f64 + moved()))
            .collect();
        let cells: Vec<_> = (0..rows * cols).map(|i| cell(i, &sites, rows, cols)).collect();
        let mut corners = Vec::with_capacity(cells.len());
        let mut tiles = Vec::with_capacity(cells.len());
        let mut sharing = Vec::with_capacity(cells.len());
        for (drawn, tile, found) in cells {
            corners.push(drawn);
            tiles.push(tile);
            sharing.push(found);
        }
        // Kept only where both cells see the shared edge, so that rounding cannot make it one-way.
        let neighbours = sharing
            .iter()
            .enumerate()
            .map(|(i, found)| found.iter().copied().filter(|&n| sharing[n].contains(&i)).collect())
            .collect();
        Self { corners, tiles, neighbours }
    }

    /// The layout of this size and seed, worked out if it is not at hand.
    pub fn of(rows: usize, cols: usize, seed: u32) -> Rc<Self> {
        thread_local! {
            static LAYOUTS: RefCell<LayoutCache<(usize, usize, u32), Voronoi>> = const { RefCell::new(LayoutCache::new()) };
        }
        LAYOUTS.with_borrow_mut(|kept| kept.get_or_make((rows, cols, seed), || Self::new(rows, cols, seed)))
    }

    pub fn corners(&self, cell: usize) -> &[Corner] {
        &self.corners[cell]
    }

    /// Like [`Self::corners`], keeping the very short edges.
    pub(crate) fn tile(&self, cell: usize) -> &[Corner] {
        &self.tiles[cell]
    }

    /// The cells touching `cell`, going round it.
    pub fn neighbours(&self, cell: usize) -> &[usize] {
        &self.neighbours[cell]
    }
}

/// The corners of cell `at` to draw, all of its corners, and the cells it shares an edge with.
fn cell(at: usize, sites: &[Corner], rows: usize, cols: usize) -> (Vec<Corner>, Vec<Corner>, Vec<usize>) {
    let (row, col) = (at / cols, at % cols);
    let (width, height) = (cols as f64, rows as f64);
    // Each corner with the cell across the edge that starts there, if any.
    let mut shape: Vec<(Corner, Option<usize>)> =
        vec![((0.0, 0.0), None), ((width, 0.0), None), ((width, height), None), ((0.0, height), None)];
    let here = sites[at];
    for r in row.saturating_sub(3)..(row + 4).min(rows) {
        for c in col.saturating_sub(3)..(col + 4).min(cols) {
            let other = r * cols + c;
            if other != at {
                shape = cut(&shape, here, sites[other], other);
            }
        }
    }
    let count = shape.len();
    let mut corners = Vec::new();
    let mut sharing = Vec::new();
    for i in 0..count {
        let ((a, across), (b, _)) = (shape[i], shape[(i + 1) % count]);
        let length = (b.0 - a.0).hypot(b.1 - a.1);
        // Very short edges are left out of the drawing too, as insetting them folds the cell.
        if length > 0.05 {
            corners.push(a);
        }
        if let Some(other) = across.filter(|_| length > LEAST_EDGE) {
            sharing.push(other);
        }
    }
    let tile = shape.into_iter().map(|(corner, _)| corner).collect();
    (corners, tile, sharing)
}

/// The part of `shape` nearer to `here` than to `there`.
fn cut(shape: &[(Corner, Option<usize>)], here: Corner, there: Corner, other: usize) -> Vec<(Corner, Option<usize>)> {
    let normal = (there.0 - here.0, there.1 - here.1);
    let middle = ((here.0 + there.0) / 2.0, (here.1 + there.1) / 2.0);
    let beyond = |p: Corner| (p.0 - middle.0) * normal.0 + (p.1 - middle.1) * normal.1;
    let mut kept = Vec::with_capacity(shape.len() + 1);
    for i in 0..shape.len() {
        let ((a, across), (b, _)) = (shape[i], shape[(i + 1) % shape.len()]);
        let (da, db) = (beyond(a), beyond(b));
        let crossing = || {
            let t = da / (da - db);
            (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
        };
        if da <= 0.0 {
            kept.push((a, across));
            if db > 0.0 {
                kept.push((crossing(), Some(other)));
            }
        } else if db <= 0.0 {
            kept.push((crossing(), across));
        }
    }
    kept
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cells_cover_the_area_with_mutual_neighbours_and_repeat() {
        for seed in 0..50 {
            let layout = Voronoi::new(20, 25, seed);
            let area: f64 = layout
                .corners
                .iter()
                .map(|c| {
                    let sum: f64 = (0..c.len())
                        .map(|i| c[i].0 * c[(i + 1) % c.len()].1 - c[(i + 1) % c.len()].0 * c[i].1)
                        .sum();
                    sum.abs() / 2.0
                })
                .sum();
            assert!((area - 500.0).abs() < 1.0, "seed {seed}: {area}");
            for cell in 0..500 {
                let next = layout.neighbours(cell);
                assert!(next.len() <= crate::maze::node::MOST_NEIGHBOURS, "seed {seed} cell {cell}: {}", next.len());
                assert!(next.iter().all(|&n| n != cell && layout.neighbours(n).contains(&cell)));
            }
            assert_eq!(layout.corners, Voronoi::new(20, 25, seed).corners);
        }
    }
}
