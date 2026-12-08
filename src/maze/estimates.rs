//! Estimates exact on open grids, for shapes where rows and columns do not track distance.
//!
//! - [`Lattice`]: for a repeating shape, the steps between two cells on a larger open grid of it. The maze's own
//!   grid sits inside that grid with the same neighbours, so no route in the maze is shorter.
//! - [`ring_heuristic`]: for the circular grid, a bound from the rings to cross and the angle to turn.

use crate::maze::circular::ring_cells;
use crate::maze::heuristics::SCALE;
use crate::maze::{Node, NodeFactory, UnitShape};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

/// The most table entries one lattice may take, in all its tables together (2 bytes each).
const MOST_ENTRIES: usize = 16_000_000;
/// Lattices kept for reuse, newest last.
const KEPT: usize = 4;

/// Steps from each cell of one period to every cell of a grid big enough to hold the maze from there.
#[derive(Debug)]
pub(crate) struct Lattice {
    /// Rows and columns after which the shape repeats.
    period: (usize, usize),
    /// Where the maze's first period sits in the big grid.
    origin: (usize, usize),
    cols: usize,
    /// For each cell of a period, row by row, the steps to every cell of the big grid.
    steps: Vec<Vec<u16>>,
}

type Key = (UnitShape, usize, usize);
static LATTICES: Mutex<Vec<(Key, Arc<Lattice>)>> = Mutex::new(Vec::new());

impl Lattice {
    /// The lattice for mazes of `shape` with `rows` and `cols`, or none when the shape does not repeat or its
    /// tables would be too big.
    pub(crate) fn of(shape: UnitShape, rows: usize, cols: usize) -> Option<Arc<Lattice>> {
        let key = (shape, rows, cols);
        let mut kept = LATTICES.lock().unwrap_or_else(|poison| poison.into_inner());
        if let Some(at) = kept.iter().position(|(k, _)| *k == key) {
            let found = kept.remove(at);
            let lattice = found.1.clone();
            kept.push(found);
            return Some(lattice);
        }
        let lattice = Arc::new(Lattice::build(shape, rows, cols)?);
        if kept.len() == KEPT {
            kept.remove(0);
        }
        kept.push((key, lattice.clone()));
        Some(lattice)
    }

    fn build(shape: UnitShape, rows: usize, cols: usize) -> Option<Lattice> {
        let (p, q) = period(shape)?;
        // Room for the maze on every side of any period cell it is measured from.
        let origin = (rows.div_ceil(p) * p, cols.div_ceil(q) * q);
        let (big_rows, big_cols) = (origin.0 + rows + p, origin.1 + cols + q);
        if p * q * big_rows * big_cols > MOST_ENTRIES {
            return None;
        }
        let factory = NodeFactory::new(big_rows, big_cols);
        let mut steps = Vec::with_capacity(p * q);
        for row in 0..p {
            for col in 0..q {
                let start = (origin.0 + row) * big_cols + origin.1 + col;
                let mut table = vec![u16::MAX; big_rows * big_cols];
                table[start] = 0;
                let mut queue = VecDeque::from([start]);
                while let Some(cell) = queue.pop_front() {
                    let node = factory.at(cell / big_cols, cell % big_cols)?;
                    for next in node.neighbours_iter(&shape) {
                        let index = next.row * big_cols + next.col;
                        if table[index] == u16::MAX {
                            table[index] = table[cell].saturating_add(1);
                            queue.push_back(index);
                        }
                    }
                }
                steps.push(table);
            }
        }
        Some(Lattice {
            period: (p, q),
            origin,
            cols: big_cols,
            steps,
        })
    }

    /// Steps from `node` to `goal` (× `SCALE`), at most those of any route in a maze of this grid.
    #[inline]
    pub(crate) fn estimate(&self, node: Node, goal: Node) -> u32 {
        let (p, q) = self.period;
        let (row, col) = (node.row % p, node.col % q);
        let goal_row = goal.row + self.origin.0 + row - node.row;
        let goal_col = goal.col + self.origin.1 + col - node.col;
        let steps = self.steps[row * q + col][goal_row * self.cols + goal_col];
        // Unreached cells (none on a connected grid) count as nothing, which is still safe.
        if steps == u16::MAX { 0 } else { u32::from(steps) * SCALE }
    }
}

/// Rows and columns after which `shape`'s neighbours repeat, or none for shapes that never repeat.
fn period(shape: UnitShape) -> Option<(usize, usize)> {
    use UnitShape::*;
    if matches!(shape, Circular | Voronoi(_) | Penrose) {
        return None;
    }
    if let Some(tiling) = shape.tiling() {
        return Some(tiling.block);
    }
    const SIDE: usize = 24;
    let factory = NodeFactory::new(SIDE, SIDE);
    let offsets = |row: usize, col: usize| -> Vec<(isize, isize)> {
        let node = factory.at(row, col).expect("inside the grid");
        let mut found: Vec<_> = node
            .neighbours_iter(&shape)
            .map(|n| (n.row as isize - row as isize, n.col as isize - col as isize))
            .collect();
        found.sort();
        found
    };
    let repeats = |p: usize, q: usize| {
        (4..12).all(|row| {
            (4..12).all(|col| offsets(row, col) == offsets(row + p, col) && offsets(row, col) == offsets(row, col + q))
        })
    };
    let mut periods: Vec<(usize, usize)> = (1..=6).flat_map(|p| (1..=6).map(move |q| (p, q))).collect();
    periods.sort_by_key(|&(p, q)| p * q);
    periods.into_iter().find(|&(p, q)| repeats(p, q))
}

/// Steps from `node` to `goal` (× `SCALE`), at most those of any route in a circular maze. A route either passes the
/// centre, crossing every ring from both ends, or stays out at some least ring `m`, where no step turns further than
/// one cell of ring `m`.
pub(crate) fn ring_heuristic(node: Node, goal: Node) -> u32 {
    let (a, b) = (node.row, goal.row);
    if a == 0 || b == 0 {
        return a.abs_diff(b) as u32 * SCALE;
    }
    let turn = |n: Node| (n.col as f64 + 0.5) / ring_cells(n.row) as f64;
    let apart = (turn(node) - turn(goal)).abs();
    let apart = apart.min(1.0 - apart);
    let scale = SCALE as f64;
    // Through the centre.
    let mut best = ((a + b) as f64 * scale) as u32;
    for least in 1..=a.min(b) {
        let crossing = (a + b - 2 * least) as f64;
        let turning = apart * ring_cells(least) as f64;
        best = best.min((crossing.max(turning) * scale) as u32);
    }
    best
}
