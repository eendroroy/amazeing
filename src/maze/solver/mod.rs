//! Solvers, by family: graph searches, searches led by a heuristic, walks along the walls,
//! fillers that rule cells out, and swarms of walkers.

use super::helper::{emit_indexed_step, reconstruct_indexed_path, validate};
use super::heuristics::Estimate;
use super::heuristics::SCALE as HEURISTIC_SCALE;
use super::structure::Maze;
use super::{Pop, Push};
use crate::maze::node::Node;
use crate::maze::steps::Emitter;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};

#[allow(clippy::too_many_arguments)]
pub(crate) async fn traverse_impl(
    maze: &Maze,
    source: Node,
    destination: Node,
    push: Push,
    pop: Pop,
    steps: &Emitter,
) -> Vec<Node> {
    validate(maze, source, destination);

    let cols = maze.cols();
    let capacity = maze.rows() * cols;
    let mut storage = VecDeque::with_capacity(capacity);
    let mut visited = vec![false; capacity];
    let mut parent = vec![None; capacity];

    visited[source.row * cols + source.col] = true;
    push(&mut storage, source);

    while let Some(current) = pop(&mut storage) {
        emit_indexed_step(current, &parent, cols, steps).await;

        if current == destination {
            return reconstruct_indexed_path(destination, &parent, cols);
        }

        for next in current.neighbours_open_iter(maze, &maze.unit_shape) {
            let next_index = next.row * cols + next.col;
            if !std::mem::replace(&mut visited[next_index], true) {
                parent[next_index] = Some(current);
                push(&mut storage, next);
            }
        }
    }

    Vec::new()
}

#[allow(clippy::too_many_arguments)]
pub(crate) async fn weighted_traverse_impl(
    maze: &Maze,
    source: Node,
    destination: Node,
    heu: &Estimate,
    weight: f32,
    steps: &Emitter,
) -> Vec<Node> {
    validate(maze, source, destination);

    let capacity = maze.rows() * maze.cols();
    // How strongly the heuristic counts against the cost so far.
    let estimate = |node: Node| (heu.of(node, destination) as f32 * weight) as u32;

    // Lowest estimate first; among equal estimates the cell furthest along, which on open ground walks straight to
    // the goal instead of widening a front of equally good cells.
    let mut storage: BinaryHeap<Reverse<(u32, Reverse<u32>, Node)>> = BinaryHeap::with_capacity(capacity);
    let mut distance = vec![u32::MAX; capacity];
    let mut parent = vec![None; capacity];

    distance[source.row * maze.cols() + source.col] = 0;
    storage.push(Reverse((estimate(source), Reverse(0), source)));

    while let Some(Reverse((_, Reverse(cost), current))) = storage.pop() {
        let current_index = current.row * maze.cols() + current.col;
        if cost != distance[current_index] {
            continue;
        }

        emit_indexed_step(current, &parent, maze.cols(), steps).await;

        if current == destination {
            return reconstruct_indexed_path(destination, &parent, maze.cols());
        }

        for next in current.neighbours_open_iter(maze, &maze.unit_shape) {
            let next_index = next.row * maze.cols() + next.col;
            let next_cost = cost.saturating_add(HEURISTIC_SCALE.saturating_mul(maze.cost(next)));
            if next_cost < distance[next_index] {
                distance[next_index] = next_cost;
                parent[next_index] = Some(current);
                storage.push(Reverse((next_cost.saturating_add(estimate(next)), Reverse(next_cost), next)));
            }
        }
    }

    Vec::new()
}

/// Shows the walk so far, first cell to the one just reached, and waits.
pub(crate) async fn wall_follower_step(path: &[Node], steps: &Emitter) {
    steps.emit_route(path).await;
}

/// Writes a solver's one public form around its `_impl`: its inputs, ready to run plain, traced or streamed.
///
/// - `forms!(name, name_impl)` for a solver that takes only the maze and its ends.
/// - `forms!(name, name_impl, heuristic)` for one that also takes a heuristic.
/// - `forms!(name, (arg: Type, ..) => some_impl(value, ..))` for anything else: the form takes the listed
///   arguments, and the values are passed to the `_impl` after the ends.
///
/// Doc comments written before the name go on the form.
macro_rules! forms {
    (
        $(#[$meta:meta])*
        $name:ident, ($($arg:ident: $type:ty),*) => $implementation:ident($($pass:expr),*)
    ) => {
        $(#[$meta])*
        pub fn $name(
            maze: &Maze,
            source: Node,
            destination: Node,
            $($arg: $type,)*
        ) -> Algorithm<impl AsyncFnOnce(&Emitter) -> Vec<Node>> {
            Algorithm::one(async move |steps: &Emitter| {
                $implementation(maze, source, destination, $($pass,)* steps).await
            })
        }
    };
    ($(#[$meta:meta])* $name:ident, $implementation:ident) => {
        forms!($(#[$meta])* $name, () => $implementation());
    };
    ($(#[$meta:meta])* $name:ident, $implementation:ident, heuristic) => {
        forms!($(#[$meta])* $name, (heu: NodeHeuFn) => $implementation(&heu.into()));
    };
}

#[cfg(test)]
mod tests;

mod filling;
mod graph;
mod heuristic;
mod swarm;
mod wall;

pub use filling::*;
pub use graph::*;
pub use heuristic::*;
pub use swarm::*;
pub use wall::*;
