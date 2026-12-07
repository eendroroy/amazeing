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
/// rest stay blocked. For square and octagon grids.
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
            factory: crate::maze::NodeFactory::new(maze.rows(), maze.cols()),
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

fn factory_cells(rows: usize, cols: usize) -> Vec<Node> {
    let factory = crate::maze::NodeFactory::new(rows, cols);
    (0..rows)
        .flat_map(|row| (0..cols).map(move |col| (row, col)))
        .filter_map(|(row, col)| factory.at(row, col))
        .collect()
}

#[cfg(test)]
mod tests;

mod division;
mod forest;
mod rooms;
mod tree;
mod walk;

pub use division::*;
pub use forest::*;
pub use rooms::*;
pub use tree::*;
pub use walk::*;
