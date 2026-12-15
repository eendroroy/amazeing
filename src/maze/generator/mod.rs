//! Generators, by family: trees grown by a search, random walks, forests of pieces that join,
//! mazes on rooms, and mazes made by dividing the grid.

use super::helper::emit_step;
use super::heuristics::SCALE as HEURISTIC_SCALE;
use super::{BLOCK, Maze, Node, OPEN};
use crate::maze::random::Random;
use crate::maze::steps::Emitter;
use std::collections::HashMap;

fn randomized_priority(random: &mut Random, cost: u32, heuristic: u32, jumble_factor: u32) -> u32 {
    let bound = jumble_factor.saturating_mul(HEURISTIC_SCALE) as usize + 1;
    let noise = random.below(bound) as u32;
    cost.saturating_add(heuristic).saturating_add(noise)
}

/// Whether `node` touches at most one open cell, so opening it joins nothing. The edge of the grid
/// and cells outside the maze are not open cells, so those beside them can be used too.
fn has_room(maze: &Maze, node: Node) -> bool {
    node.neighbours_open_iter(maze, &maze.unit_shape).take(2).count() <= 1
}

fn can_carve(maze: &Maze, node: Node) -> bool {
    maze[node] == BLOCK && has_room(maze, node)
}

/// Opens sealed trees up again. Some tilings (trihexagonal) let a tree close itself off: every
/// blocked cell around it touches two of its cells, so none can open. Such a cell can still open
/// if all but one of the open cells it touches are dead ends that give way to it, and it reaches a
/// cell that touches nothing open yet. Other shapes have such cells too, at the end of a maze that
/// did not seal, so only shapes that seal take swaps, and the rest keep the mazes their seeds gave.
struct Unsealer {
    /// Swaps left; each reaches new room, this only guards against going round forever.
    left: usize,
    /// The cells looked through, none on shapes that do not seal.
    cells: Vec<Node>,
    /// Where the next look starts: the search goes round from the last swap, so that a grid
    /// with many swaps is not read whole for each.
    next: usize,
}

impl Unsealer {
    fn new(maze: &Maze) -> Self {
        let seals = matches!(maze.unit_shape, crate::maze::UnitShape::Trihexagonal);
        let cells = if seals { factory_cells(maze) } else { vec![] };
        Self {
            left: cells.len(),
            cells,
            next: 0,
        }
    }

    /// The next sealed cell, going once round the grid from where the last was found.
    fn sealed(&mut self, maze: &Maze, sources: &[Node]) -> Option<(Node, Node, Vec<Node>)> {
        let count = self.cells.len();
        let (at, found) = (0..count).find_map(|offset| {
            let at = (self.next + offset) % count;
            sealed_cell(maze, sources, self.cells[at]).map(|found| (at, found))
        })?;
        self.next = at;
        Some(found)
    }

    /// Blocks some dead ends and opens the cell they gave way to.
    async fn swap(
        &mut self,
        maze: &mut Maze,
        sources: &[Node],
        parent: &mut HashMap<Node, Node>,
        steps: &Emitter,
    ) -> Option<Swap> {
        if self.left == 0 {
            return None;
        }
        let (cell, kept, leaves) = self.sealed(maze, sources)?;
        self.left -= 1;
        for &leaf in &leaves {
            maze[leaf] = BLOCK;
            parent.remove(&leaf);
        }
        steps.emit_blocked(&leaves).await;
        maze[cell] = OPEN;
        parent.insert(cell, kept);
        emit_step(cell, parent, steps).await;
        let shape = &maze.unit_shape;
        let freed = leaves
            .iter()
            .flat_map(|leaf| leaf.neighbours_block_iter(maze, shape))
            .filter_map(|next| {
                let mut open = next.neighbours_open_iter(maze, shape);
                match (open.next(), open.next()) {
                    (Some(from), None) if from != cell => Some((next, from)),
                    _ => None,
                }
            })
            .collect();
        Some(Swap { cell, leaves, freed })
    }
}

/// What one swap of `Unsealer` changed.
struct Swap {
    /// The cell opened.
    cell: Node,
    /// The dead ends blocked for it.
    leaves: Vec<Node>,
    /// Blocked cells that touch one open cell again now the dead ends are gone, each with that
    /// cell: a generator may have passed them over before.
    freed: Vec<(Node, Node)>,
}

/// Whether `cell` is blocked, two or more open cells touch it, all dead ends but one, and it is
/// beside a blocked cell that touches nothing open; with the open cell it keeps and the dead ends that give way.
fn sealed_cell(maze: &Maze, sources: &[Node], cell: Node) -> Option<(Node, Node, Vec<Node>)> {
    let shape = &maze.unit_shape;
    if maze[cell] != BLOCK {
        return None;
    }
    let around = cell.neighbours_open(maze, shape);
    if around.len() < 2
        || !cell
            .neighbours_block_iter(maze, shape)
            .any(|next| next.neighbours_open_iter(maze, shape).next().is_none())
    {
        return None;
    }
    let dead_end = |node: Node| {
        let mut open = node.neighbours_open_iter(maze, shape);
        !sources.contains(&node) && matches!((open.next(), open.next()), (Some(only), None) if !around.contains(&only))
    };
    let kept = match around.iter().filter(|&&node| !dead_end(node)).collect::<Vec<_>>()[..] {
        [] => around[0],
        [&one] => one,
        _ => return None,
    };
    let leaves = around.into_iter().filter(|&node| node != kept).collect();
    Some((cell, kept, leaves))
}

/// The usual share of the newest candidate in a growing tree or forest, in percent.
pub const DEFAULT_MIX: u8 = 50;

/// The next candidate: the newest `mix` percent of the time, otherwise any of them. The usual
/// mix tosses a coin, so that seeds from before the setting still give the same maze.
fn take_candidate(candidates: &mut Vec<Node>, random: &mut Random, mix: u8) -> Node {
    let newest = if mix == DEFAULT_MIX {
        random.coin()
    } else {
        random.below(100) < usize::from(mix)
    };
    if newest {
        candidates.pop().expect("there is a candidate")
    } else {
        candidates.swap_remove(random.below(candidates.len()))
    }
}

/// The cells that the room generators (see `GeneratorKind::works_on_rooms`) treat as rooms: every other row and column,
/// lined up with the source. The cells between two rooms are the possible passages, and the
/// rest stay blocked. For square grids.
struct Rooms {
    factory: crate::maze::NodeFactory,
    origin: (usize, usize),
    rows: usize,
    cols: usize,
}

impl Rooms {
    fn new(maze: &Maze, source: Node) -> Self {
        let origin = (source.row % 2, source.col % 2);
        Self {
            factory: maze.factory(),
            origin,
            rows: (maze.rows() - origin.0).div_ceil(2),
            cols: (maze.cols() - origin.1).div_ceil(2),
        }
    }

    /// The cell at a position counted in half rooms: even for rooms, odd for passages.
    fn at(&self, row: usize, col: usize) -> Node {
        self.factory
            .at(self.origin.0 + row, self.origin.1 + col)
            .expect("rooms are inside the grid")
    }

    /// The rooms next to a room, in the order north, east, south, west.
    fn next_to(&self, row: usize, col: usize) -> impl Iterator<Item = (usize, usize)> {
        [
            (row > 0).then(|| (row - 1, col)),
            (col + 1 < self.cols).then(|| (row, col + 1)),
            (row + 1 < self.rows).then(|| (row + 1, col)),
            (col > 0).then(|| (row, col - 1)),
        ]
        .into_iter()
        .flatten()
    }

    /// The passage between two neighbouring rooms.
    fn between(&self, a: (usize, usize), b: (usize, usize)) -> Node {
        self.at(a.0 + b.0, a.1 + b.1)
    }
}

/// A plain and a streaming form around an implementation.
macro_rules! forms {
    ($plain:ident, $stream:ident, $implementation:ident) => {
        pub fn $plain(maze: &mut Maze, random: &mut Random, sources: &[Node], tracer: &mut Option<Tracer>) {
            traced_per_root(tracer, async |steps| $implementation(maze, random, sources, steps).await)
        }

        pub fn $stream(maze: &mut Maze, random: &mut Random, sources: &[Node], emit: &mut dyn FnMut(Trace)) {
            streamed_per_root(emit, async |steps| $implementation(maze, random, sources, steps).await)
        }
    };
}

/// Opens each cell in turn, showing every one.
async fn open_cells(maze: &mut Maze, cells: impl IntoIterator<Item = Node>, steps: &Emitter) {
    let parent = HashMap::new();
    for node in cells {
        if maze[node] != OPEN {
            maze[node] = OPEN;
            emit_step(node, &parent, steps).await;
        }
    }
}

/// Every cell of `maze`, row by row, made by its own factory so steps from them cross joined edges.
fn factory_cells(maze: &Maze) -> Vec<Node> {
    let (factory, rows, cols) = (maze.factory(), maze.rows(), maze.cols());
    (0..rows)
        .flat_map(|row| (0..cols).map(move |col| (row, col)))
        .filter_map(|(row, col)| factory.at(row, col))
        .collect()
}

#[cfg(test)]
mod tests;

mod division;
mod forest;
mod labyrinth;
mod rooms;
mod tree;
mod walk;

pub use division::*;
pub use forest::*;
pub use labyrinth::*;
pub use rooms::*;
pub use tree::*;
pub use walk::*;
