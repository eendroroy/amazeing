//! Searches that treat the maze as a graph and take no heuristic.

use super::{traverse, traverse_emit, traverse_impl, wall_follower_step};
use crate::maze::helper::{emit_indexed_step, reconstruct_indexed_path, validate};
use crate::maze::node::Node;
use crate::maze::steps::{Emitter, streamed, traced};
use crate::maze::structure::Maze;
use crate::maze::types::{Trace, Tracer};
use crate::maze::walkers::STEP_LIMIT;
use std::collections::VecDeque;

pub fn bfs(maze: &Maze, source: Node, destination: Node, tracer: &mut Option<Tracer>) -> Vec<Node> {
    let push = |s: &mut VecDeque<Node>, n: Node| s.push_back(n);
    let pop = |s: &mut VecDeque<Node>| s.pop_front();
    traverse(maze, source, destination, push, pop, tracer)
}

pub fn bfs_stream(maze: &Maze, source: Node, destination: Node, emit: &mut dyn FnMut(Trace)) -> Vec<Node> {
    let push = |s: &mut VecDeque<Node>, n: Node| s.push_back(n);
    let pop = |s: &mut VecDeque<Node>| s.pop_front();
    traverse_emit(maze, source, destination, push, pop, emit)
}

pub(crate) async fn bfs_impl(maze: &Maze, source: Node, destination: Node, steps: &Emitter) -> Vec<Node> {
    let push = |s: &mut VecDeque<Node>, n: Node| s.push_back(n);
    let pop = |s: &mut VecDeque<Node>| s.pop_front();
    traverse_impl(maze, source, destination, push, pop, steps).await
}

pub fn dfs(maze: &Maze, source: Node, destination: Node, tracer: &mut Option<Tracer>) -> Vec<Node> {
    let push = |s: &mut VecDeque<Node>, n: Node| s.push_back(n);
    let pop = |s: &mut VecDeque<Node>| s.pop_back();

    traverse(maze, source, destination, push, pop, tracer)
}

pub fn dfs_stream(maze: &Maze, source: Node, destination: Node, emit: &mut dyn FnMut(Trace)) -> Vec<Node> {
    let push = |s: &mut VecDeque<Node>, n: Node| s.push_back(n);
    let pop = |s: &mut VecDeque<Node>| s.pop_back();
    traverse_emit(maze, source, destination, push, pop, emit)
}

pub(crate) async fn dfs_impl(maze: &Maze, source: Node, destination: Node, steps: &Emitter) -> Vec<Node> {
    let push = |s: &mut VecDeque<Node>, n: Node| s.push_back(n);
    let pop = |s: &mut VecDeque<Node>| s.pop_back();
    traverse_impl(maze, source, destination, push, pop, steps).await
}

/// Breadth-first search from both ends at once, which finds a shortest route.
pub fn bidirectional_bfs(maze: &Maze, source: Node, destination: Node, tracer: &mut Option<Tracer>) -> Vec<Node> {
    traced(tracer, async |steps| bidirectional_bfs_impl(maze, source, destination, steps).await)
}

pub fn bidirectional_bfs_stream(
    maze: &Maze,
    source: Node,
    destination: Node,
    emit: &mut dyn FnMut(Trace),
) -> Vec<Node> {
    streamed(emit, async |steps| bidirectional_bfs_impl(maze, source, destination, steps).await)
}

/// One of the two searches of [`bidirectional_bfs`].
struct Side {
    parent: Vec<Option<Node>>,
    /// Steps from this side's end; `usize::MAX` where it has not been.
    distance: Vec<usize>,
    /// The cells to expand next, all equally far away.
    layer: Vec<Node>,
}

impl Side {
    fn new(start: Node, cells: usize, cols: usize) -> Self {
        let mut distance = vec![usize::MAX; cells];
        distance[start.row * cols + start.col] = 0;
        Self {
            parent: vec![None; cells],
            distance,
            layer: vec![start],
        }
    }
}

/// Expands whole layers, always from the side with fewer cells waiting. Every meeting found in
/// a layer is compared, because the first one need not give the shortest route.
pub(crate) async fn bidirectional_bfs_impl(maze: &Maze, source: Node, destination: Node, steps: &Emitter) -> Vec<Node> {
    validate(maze, source, destination);

    let cols = maze.cols();
    let cells = maze.rows() * cols;
    let index = |node: Node| node.row * cols + node.col;
    let mut sides = [Side::new(source, cells, cols), Side::new(destination, cells, cols)];

    if source == destination {
        emit_indexed_step(source, &sides[0].parent, cols, steps).await;
        return vec![source];
    }

    while sides.iter().all(|side| !side.layer.is_empty()) {
        let turn = usize::from(sides[1].layer.len() < sides[0].layer.len());
        let [first, second] = &mut sides;
        let (side, other) = if turn == 0 { (first, second) } else { (second, first) };
        // Length, then the cells either side of the meeting: this side's and the other's.
        let mut meeting: Option<(usize, Node, Node)> = None;
        let mut next_layer = Vec::new();

        for current in std::mem::take(&mut side.layer) {
            emit_indexed_step(current, &side.parent, cols, steps).await;
            let steps = side.distance[index(current)] + 1;
            for next in current.neighbours_open_iter(maze, &maze.unit_shape) {
                let across = other.distance[index(next)];
                if across != usize::MAX && meeting.is_none_or(|(best, ..)| steps + across < best) {
                    meeting = Some((steps + across, current, next));
                }
                if side.distance[index(next)] == usize::MAX {
                    side.distance[index(next)] = steps;
                    side.parent[index(next)] = Some(current);
                    next_layer.push(next);
                }
            }
        }
        side.layer = next_layer;

        if let Some((_, here, there)) = meeting {
            let (forward, backward) = if turn == 0 { (here, there) } else { (there, here) };
            let mut path = reconstruct_indexed_path(forward, &sides[0].parent, cols);
            let mut rest = reconstruct_indexed_path(backward, &sides[1].parent, cols);
            rest.reverse();
            path.append(&mut rest);
            return path;
        }
    }

    Vec::new()
}

forms!(lee, lee_stream, lee_impl);
forms!(iterative_deepening, iterative_deepening_stream, iterative_deepening_impl);
/// Lee's wave method: marks every cell with its distance, one wave at a time, until the wave
/// reaches the destination, then walks back from the destination to a neighbour one step nearer
/// each time. The route is a shortest one in steps.
pub(crate) async fn lee_impl(maze: &Maze, source: Node, destination: Node, steps: &Emitter) -> Vec<Node> {
    validate(maze, source, destination);
    let cols = maze.cols();
    let index = |node: Node| node.row * cols + node.col;
    let mut distance = vec![usize::MAX; maze.rows() * cols];
    let mut parent: Vec<Option<Node>> = vec![None; distance.len()];
    distance[index(source)] = 0;
    let mut wave = vec![source];
    let mut reached = source == destination;
    while !wave.is_empty() && !reached {
        let mut next_wave = Vec::new();
        for current in wave {
            emit_indexed_step(current, &parent, cols, steps).await;
            for next in current.neighbours_open_iter(maze, &maze.unit_shape) {
                if distance[index(next)] == usize::MAX {
                    distance[index(next)] = distance[index(current)] + 1;
                    parent[index(next)] = Some(current);
                    reached |= next == destination;
                    next_wave.push(next);
                }
            }
        }
        wave = next_wave;
    }
    if !reached {
        return Vec::new();
    }
    let mut path = vec![destination];
    let mut current = destination;
    while current != source {
        // Any neighbour one wave nearer will do; the first one is taken.
        current = current
            .neighbours_open_iter(maze, &maze.unit_shape)
            .find(|&node| distance[index(node)] == distance[index(current)] - 1)
            .expect("every marked cell has a neighbour one wave nearer");
        path.push(current);
    }
    path.reverse();
    path
}

/// Iterative deepening: depth-first searches with a rising depth limit, so the first route is a
/// shortest one in steps, using little memory. It gives up after as many steps as `ida-star`.
pub(crate) async fn iterative_deepening_impl(
    maze: &Maze,
    source: Node,
    destination: Node,
    steps: &Emitter,
) -> Vec<Node> {
    validate(maze, source, destination);
    let cols = maze.cols();
    let index = |node: Node| node.row * cols + node.col;
    let mut on_path = vec![false; maze.rows() * cols];
    let mut path: Vec<Node> = Vec::new();
    let mut taken = 0;
    for limit in 0.. {
        let mut cut = false;
        let mut pending = vec![(source, 0usize)];
        while let Some((current, depth)) = pending.pop() {
            for dropped in path.drain(depth..) {
                on_path[index(dropped)] = false;
            }
            path.push(current);
            on_path[index(current)] = true;
            taken += 1;
            if taken > STEP_LIMIT {
                return Vec::new();
            }
            wall_follower_step(&path, steps).await;
            if current == destination {
                return path;
            }
            if depth == limit {
                cut = true;
                continue;
            }
            let first = pending.len();
            pending.extend(
                current
                    .neighbours_open_iter(maze, &maze.unit_shape)
                    .filter(|&next| !on_path[index(next)])
                    .map(|next| (next, depth + 1)),
            );
            pending[first..].reverse();
        }
        for dropped in path.drain(..) {
            on_path[index(dropped)] = false;
        }
        if !cut {
            break;
        }
    }
    Vec::new()
}
