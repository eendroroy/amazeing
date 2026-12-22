//! Estimates exact on open grids, for shapes where rows and columns do not track distance.
//!
//! - [`Lattice`]: for a repeating shape, the steps between two cells on a larger open grid of it. The maze's own
//!   grid sits inside that grid with the same neighbours, so no route in the maze is shorter.
//! - [`ring_heuristic`]: for the circular grid, a bound from the rings to cross and the angle to turn.
//! - [`Landmarks`]: for one maze, walls and terrain included, a bound from the cheapest costs out of a few cells.

use crate::maze::circular::ring_cells;
use crate::maze::heuristics::SCALE;
use crate::maze::{Maze, Node, NodeFactory, OPEN, UnitShape, Wrap};
use std::cmp::Reverse;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use web_time::Instant;

/// The most table entries one lattice may take, in all its tables together (2 bytes each).
const MOST_ENTRIES: usize = 16_000_000;
/// Lattices kept for reuse, newest last.
const KEPT: usize = 4;

/// Steps from each cell of one period to every cell of a grid big enough to hold the maze from there.
#[derive(Debug)]
pub(super) struct Lattice {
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
    pub(super) fn of(shape: UnitShape, rows: usize, cols: usize) -> Option<Arc<Lattice>> {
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
    pub(super) fn estimate(&self, node: Node, goal: Node) -> u32 {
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
    if matches!(shape, Circular | Voronoi(_) | Penrose | AmmannBeenker) {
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
pub(super) fn ring_heuristic(node: Node, goal: Node) -> u32 {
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

/// Landmarks picked in one maze, if it has room for their tables.
const LANDMARKS: usize = 8;
/// The most cost entries all landmarks of one maze may take together (4 bytes each).
const MOST_COSTS: usize = 8_000_000;
/// The most cost entries the kept landmarks may take together; the oldest go first.
const MOST_KEPT_COSTS: usize = 2 * MOST_COSTS;

/// Landmarks made recently, newest last. A race, Statistics and the overlay solve one maze several times.
static KEPT_LANDMARKS: Mutex<Vec<Arc<Landmarks>>> = Mutex::new(Vec::new());

/// The cheapest costs from a few far-apart cells to every cell of one maze. By the triangle inequality, how much
/// nearer one cell is to a landmark than another bounds the cost between them from below, walls and terrain included.
#[derive(Debug)]
pub(crate) struct Landmarks {
    shape: UnitShape,
    cols: usize,
    /// The maze's cells, row by row, to tell whether a maze is the one these were made for.
    cells: Vec<i8>,
    /// What joins cells that do not lie side by side, as steps differ with it on the same cells.
    joins: Joins,
    /// What entering each cell costs, row by row.
    costs: Vec<u32>,
    /// For each landmark, the cheapest cost from it to every cell, or `u32::MAX` where it cannot reach.
    from: Vec<Vec<u32>>,
    /// How long picking the landmarks and measuring the maze from them took.
    made_in: Duration,
}

/// Joined edges, then tunnels and stairs as the maze's file has them.
type Joins = (Wrap, Option<String>, Option<String>);

fn joins(maze: &Maze) -> Joins {
    (maze.wrap(), maze.crossings_text(), maze.stairs_text())
}

impl Landmarks {
    /// Landmarks for `maze`, or none when it has no open cell or is too big for their tables. They are kept for
    /// reuse while the maze's cells, terrain, shape and joins stay the same.
    pub(super) fn of(maze: &Maze) -> Option<Arc<Landmarks>> {
        let mut kept = KEPT_LANDMARKS.lock().unwrap_or_else(|poison| poison.into_inner());
        // Made under the lock, so that two solves of one maze at once make it only once.
        Landmarks::kept_or_made(&mut kept, maze)
    }

    /// The landmarks in `kept` made for `maze`, or new ones, kept newest last.
    fn kept_or_made(kept: &mut Vec<Arc<Landmarks>>, maze: &Maze) -> Option<Arc<Landmarks>> {
        let (rows, cols) = (maze.rows(), maze.cols());
        let factory = maze.factory();
        let cells: Vec<i8> = maze.data.iter().flatten().copied().collect();
        let costs: Vec<u32> = (0..rows * cols)
            .map(|cell| factory.at(cell / cols, cell % cols).map_or(1, |node| maze.cost(node)))
            .collect();
        let joins = joins(maze);
        let made_for = |kept: &Landmarks| {
            kept.shape == maze.unit_shape
                && kept.cols == cols
                && kept.joins == joins
                && kept.cells == cells
                && kept.costs == costs
        };
        if let Some(at) = kept.iter().position(|landmarks| made_for(landmarks)) {
            let found = kept.remove(at);
            kept.push(found.clone());
            return Some(found);
        }
        let landmarks = Arc::new(Landmarks::make(maze, cells, costs)?);
        kept.push(landmarks.clone());
        let entries = |kept: &[Arc<Landmarks>]| -> usize { kept.iter().map(|l| l.from.len() * l.costs.len()).sum() };
        while kept.len() > KEPT || (kept.len() > 1 && entries(kept) > MOST_KEPT_COSTS) {
            kept.remove(0);
        }
        Some(landmarks)
    }

    /// How long making these landmarks took, when they were first made.
    pub(super) fn made_in(&self) -> Duration {
        self.made_in
    }

    /// How many landmarks were picked.
    pub(crate) fn count(&self) -> usize {
        self.from.len()
    }

    /// The cell (row by row) of the `k`-th landmark picked: the one it costs nothing to reach from it, since every
    /// cell costs at least one to enter.
    pub(crate) fn cell_of(&self, k: usize) -> usize {
        self.from[k]
            .iter()
            .position(|&cost| cost == 0)
            .expect("a landmark reaches itself")
    }

    /// The cells (row by row) the `k`-th landmark reaches, nearest first, in at most `most` bands of about equal
    /// spans of cost, none empty. The landmark itself is in none.
    pub(crate) fn waves(&self, k: usize, most: usize) -> Vec<Vec<usize>> {
        let table = &self.from[k];
        let reached = || table.iter().enumerate().filter(|&(_, &cost)| cost != 0 && cost != u32::MAX);
        let Some(far) = reached().map(|(_, &cost)| cost).max() else {
            return vec![];
        };
        let bands = (far as usize).min(most.max(1));
        let mut waves = vec![Vec::new(); bands];
        for (cell, &cost) in reached() {
            // Costs `1..=far` spread over the bands, nearest in the first.
            waves[(cost as usize - 1) * bands / far as usize].push(cell);
        }
        waves.retain(|wave| !wave.is_empty());
        waves
    }

    /// Picks the landmarks and measures the maze from each. Each landmark is the open cell costliest to reach from
    /// those already picked, so they spread to the maze's far ends.
    fn make(maze: &Maze, cells: Vec<i8>, costs: Vec<u32>) -> Option<Landmarks> {
        let started = Instant::now();
        let count = LANDMARKS.min(MOST_COSTS / cells.len().max(1));
        let open = |cell: usize| cells[cell] == OPEN;
        // The first open cell lies on the maze's edge, which is where landmarks do most good.
        let first = (0..cells.len()).find(|&cell| open(cell))?;
        if count == 0 {
            return None;
        }
        let passages = Passages::of(maze, &cells);
        let mut landmarks = Landmarks {
            shape: maze.unit_shape,
            cols: maze.cols(),
            cells: Vec::new(),
            joins: joins(maze),
            costs,
            from: Vec::with_capacity(count),
            made_in: Duration::ZERO,
        };
        let first = landmarks.cheapest_from(&passages, first);
        // The cost to each cell from the nearest landmark so far.
        let mut nearest = first.clone();
        landmarks.from.push(first);
        while landmarks.from.len() < count {
            let far = (0..cells.len())
                .filter(|&cell| open(cell) && nearest[cell] != u32::MAX)
                .max_by_key(|&cell| (nearest[cell], Reverse(cell)))?;
            if nearest[far] == 0 {
                break;
            }
            let table = landmarks.cheapest_from(&passages, far);
            nearest
                .iter_mut()
                .zip(&table)
                .for_each(|(near, &cost)| *near = (*near).min(cost));
            landmarks.from.push(table);
        }
        landmarks.cells = cells;
        landmarks.made_in = started.elapsed();
        Some(landmarks)
    }

    /// The cheapest cost from `start` to every cell, stepping as the solvers do: to open neighbours, paying what the
    /// cell entered costs. Without terrain every step costs one and a plain breadth-first search does; with it, a
    /// queue of one bucket per cost, since costs are small whole numbers.
    fn cheapest_from(&self, passages: &Passages, start: usize) -> Vec<u32> {
        let mut table = vec![u32::MAX; self.costs.len()];
        table[start] = 0;
        let most = self.costs.iter().copied().max().unwrap_or(1);
        if most == 1 {
            let mut queue = Vec::with_capacity(self.costs.len());
            queue.push(start);
            let mut head = 0;
            while let Some(&cell) = queue.get(head) {
                head += 1;
                let next_cost = table[cell] + 1;
                for &next in passages.from(cell) {
                    let next = next as usize;
                    if table[next] == u32::MAX {
                        table[next] = next_cost;
                        queue.push(next);
                    }
                }
            }
            return table;
        }
        // Every cost is at least one and at most `most`, so the buckets for costs `cost..=cost + most` never overlap.
        let width = most as usize + 1;
        let mut buckets = vec![Vec::new(); width];
        buckets[0].push(start);
        let (mut waiting, mut cost) = (1usize, 0u32);
        while waiting > 0 {
            let slot = cost as usize % width;
            while let Some(cell) = buckets[slot].pop() {
                waiting -= 1;
                if table[cell] != cost {
                    continue;
                }
                for &next in passages.from(cell) {
                    let next = next as usize;
                    let next_cost = cost + self.costs[next];
                    if next_cost < table[next] {
                        table[next] = next_cost;
                        buckets[next_cost as usize % width].push(next);
                        waiting += 1;
                    }
                }
            }
            cost += 1;
        }
        table
    }

    /// The cost from `node` to `goal` (× `SCALE`), at most that of any route in the maze the landmarks were picked in.
    ///
    /// With `D` the cost from a landmark `L` and `c` a cell's cost, `L → goal` costs at most `L → node → goal`, so
    /// `node → goal ≥ D(goal) − D(node)`. A step costs the cell entered, so going back along a route costs
    /// `D(x) + c(L) − c(x)`, and `node → L ≤ node → goal → L` gives `node → goal ≥ D(node) − D(goal) + c(goal) − c(node)`.
    #[inline]
    pub(super) fn estimate(&self, node: Node, goal: Node) -> u32 {
        let (at, to) = (node.row * self.cols + node.col, goal.row * self.cols + goal.col);
        let (at_cost, to_cost) = (self.costs[at], self.costs[to]);
        let mut best = 0;
        for table in &self.from {
            let (from_at, from_to) = (table[at], table[to]);
            // A cell no landmark reaches lies apart from the others and says nothing.
            if from_at == u32::MAX || from_to == u32::MAX {
                continue;
            }
            let towards = from_to.saturating_sub(from_at);
            let back = (from_at + to_cost).saturating_sub(from_to + at_cost);
            best = best.max(towards).max(back);
        }
        best.saturating_mul(SCALE)
    }
}

/// The open neighbours of every open cell, worked out once for all the landmarks' searches.
struct Passages {
    /// Where each cell's neighbours start in `cells`; one more entry than there are cells.
    starts: Vec<u32>,
    cells: Vec<u32>,
}

impl Passages {
    fn of(maze: &Maze, cells: &[i8]) -> Self {
        let cols = maze.cols();
        let factory = maze.factory();
        let mut starts = Vec::with_capacity(cells.len() + 1);
        let mut found = Vec::with_capacity(cells.len() * 3);
        for (cell, &kind) in cells.iter().enumerate() {
            starts.push(found.len() as u32);
            if let (OPEN, Some(node)) = (kind, factory.at(cell / cols, cell % cols)) {
                let open = node.neighbours_open_iter(maze, &maze.unit_shape);
                found.extend(open.map(|next| (next.row * cols + next.col) as u32));
            }
        }
        starts.push(found.len() as u32);
        Passages { starts, cells: found }
    }

    #[inline]
    fn from(&self, cell: usize) -> &[u32] {
        &self.cells[self.starts[cell] as usize..self.starts[cell + 1] as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maze::{BLOCK, Terrain};

    #[test]
    fn landmarks_are_reused_until_the_maze_changes() {
        let mut kept = Vec::new();
        let mut maze = Maze::new(UnitShape::Square, 9, 9, OPEN);
        let first = Landmarks::kept_or_made(&mut kept, &maze).unwrap();
        assert!(Arc::ptr_eq(&first, &Landmarks::kept_or_made(&mut kept, &maze).unwrap()));
        assert_eq!(kept.len(), 1);

        // A wall, a terrain or another shape each make new ones.
        maze.data[4][4] = BLOCK;
        let walled = Landmarks::kept_or_made(&mut kept, &maze).unwrap();
        assert!(!Arc::ptr_eq(&first, &walled));
        maze.set_terrain(2, 2, Terrain::Mud);
        let muddy = Landmarks::kept_or_made(&mut kept, &maze).unwrap();
        assert!(!Arc::ptr_eq(&walled, &muddy));
        maze.unit_shape = UnitShape::Hexagon;
        assert!(!Arc::ptr_eq(&muddy, &Landmarks::kept_or_made(&mut kept, &maze).unwrap()));

        // Back to an earlier maze: found again, and moved to the newest place.
        maze.unit_shape = UnitShape::Square;
        assert!(Arc::ptr_eq(&muddy, &Landmarks::kept_or_made(&mut kept, &maze).unwrap()));
        assert!(Arc::ptr_eq(kept.last().unwrap(), &muddy));

        // Only the newest few are kept.
        for col in 0..KEPT {
            maze.data[0][col] = BLOCK;
            Landmarks::kept_or_made(&mut kept, &maze).unwrap();
        }
        assert_eq!(kept.len(), KEPT);
        assert!(!kept.iter().any(|landmarks| Arc::ptr_eq(landmarks, &first)));
    }

    #[test]
    fn each_landmark_measures_every_reached_cell_once_nearest_first() {
        let mut maze = Maze::new(UnitShape::Square, 40, 40, OPEN);
        maze.data[20][5] = BLOCK;
        let landmarks = Landmarks::make(&maze, maze.data.iter().flatten().copied().collect(), vec![1; 1600]).unwrap();
        assert!(landmarks.count() > 1);
        for k in 0..landmarks.count() {
            let home = landmarks.cell_of(k);
            assert_eq!(landmarks.from[k][home], 0);
            let waves = landmarks.waves(k, 30);
            assert!(!waves.is_empty() && waves.len() <= 30 && waves.iter().all(|wave| !wave.is_empty()));
            let mut cells: Vec<usize> = waves.iter().flatten().copied().collect();
            assert_eq!(cells.len(), 1600 - 2, "every open cell but the landmark itself");
            assert!(!cells.contains(&home));
            let farthest = |wave: &Vec<usize>| wave.iter().map(|&cell| landmarks.from[k][cell]).max().unwrap();
            let nearest = |wave: &Vec<usize>| wave.iter().map(|&cell| landmarks.from[k][cell]).min().unwrap();
            assert!(waves.windows(2).all(|pair| farthest(&pair[0]) < nearest(&pair[1])));
            cells.sort_unstable();
            cells.dedup();
            assert_eq!(cells.len(), 1600 - 2);
        }
    }
}
