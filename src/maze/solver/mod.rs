//! Solvers, by family: graph searches, searches led by a heuristic, walks along the walls,
//! fillers that rule cells out, and swarms of walkers.

use super::helper::{emit_indexed_step, reconstruct_indexed_path, validate};
use super::heuristics::SCALE as HEURISTIC_SCALE;
use super::structure::Maze;
use super::{NodeHeuFn, Pop, Push, Trace, Tracer};
use crate::maze::node::{DNodeWeightedForward, Node};
use crate::maze::steps::{Emitter, streamed, traced};
use std::collections::{BinaryHeap, VecDeque};

fn traverse(
    maze: &Maze,
    source: Node,
    destination: Node,
    push: Push,
    pop: Pop,
    tracer: &mut Option<Tracer>,
) -> Vec<Node> {
    traced(tracer, async |steps| traverse_impl(maze, source, destination, push, pop, steps).await)
}

fn traverse_emit(
    maze: &Maze,
    source: Node,
    destination: Node,
    push: Push,
    pop: Pop,
    emit: &mut dyn FnMut(Trace),
) -> Vec<Node> {
    streamed(emit, async |steps| traverse_impl(maze, source, destination, push, pop, steps).await)
}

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

fn weighted_traverse(
    maze: &Maze,
    source: Node,
    destination: Node,
    heu: NodeHeuFn,
    weight: f32,
    tracer: &mut Option<Tracer>,
) -> Vec<Node> {
    traced(tracer, async |steps| weighted_traverse_impl(maze, source, destination, heu, weight, steps).await)
}

fn weighted_traverse_emit(
    maze: &Maze,
    source: Node,
    destination: Node,
    heu: NodeHeuFn,
    weight: f32,
    emit: &mut dyn FnMut(Trace),
) -> Vec<Node> {
    streamed(emit, async |steps| weighted_traverse_impl(maze, source, destination, heu, weight, steps).await)
}

#[allow(clippy::too_many_arguments)]
pub(crate) async fn weighted_traverse_impl(
    maze: &Maze,
    source: Node,
    destination: Node,
    heu: NodeHeuFn,
    weight: f32,
    steps: &Emitter,
) -> Vec<Node> {
    validate(maze, source, destination);

    let capacity = maze.rows() * maze.cols();
    // How strongly the heuristic counts against the cost so far.
    let estimate = |node: Node| (heu(node, destination) as f32 * weight) as u32;

    let mut storage: BinaryHeap<DNodeWeightedForward> = BinaryHeap::with_capacity(capacity);
    let mut distance = vec![u32::MAX; capacity];
    let mut parent = vec![None; capacity];

    distance[source.row * maze.cols() + source.col] = 0;
    storage.push(DNodeWeightedForward {
        node: source,
        cost: 0,
        heu_cost: estimate(source),
    });

    while let Some(node) = storage.pop() {
        let (current, cost, _) = (node.node, node.cost, node.heu_cost);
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
                storage.push(DNodeWeightedForward {
                    node: next,
                    cost: next_cost,
                    heu_cost: next_cost.saturating_add(estimate(next)),
                });
            }
        }
    }

    Vec::new()
}

/// Shows the walk so far, first cell to the one just reached, and waits.
pub(crate) async fn wall_follower_step(path: &[Node], steps: &Emitter) {
    steps.emit_route(path).await;
}

macro_rules! forms {
    ($plain:ident, $stream:ident, $implementation:ident) => {
        pub fn $plain(maze: &Maze, source: Node, destination: Node, tracer: &mut Option<Tracer>) -> Vec<Node> {
            traced(tracer, async |steps| $implementation(maze, source, destination, steps).await)
        }

        pub fn $stream(maze: &Maze, source: Node, destination: Node, emit: &mut dyn FnMut(Trace)) -> Vec<Node> {
            streamed(emit, async |steps| $implementation(maze, source, destination, steps).await)
        }
    };
    ($plain:ident, $stream:ident, $implementation:ident, heuristic) => {
        pub fn $plain(
            maze: &Maze,
            source: Node,
            destination: Node,
            heu: NodeHeuFn,
            tracer: &mut Option<Tracer>,
        ) -> Vec<Node> {
            traced(tracer, async |steps| $implementation(maze, source, destination, heu, steps).await)
        }

        pub fn $stream(
            maze: &Maze,
            source: Node,
            destination: Node,
            heu: NodeHeuFn,
            emit: &mut dyn FnMut(Trace),
        ) -> Vec<Node> {
            streamed(emit, async |steps| $implementation(maze, source, destination, heu, steps).await)
        }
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
