//! Walks that follow a wall or mark the passages they take.

use super::wall_follower_step;
use crate::maze::OPEN;
use crate::maze::helper::validate;
use crate::maze::node::Node;
use crate::maze::steps::{Emitter, streamed, traced};
use crate::maze::structure::Maze;
use crate::maze::types::{Trace, Tracer};
use std::collections::{HashMap, HashSet};

/// Trémaux's method: walk on, marking where you have been, and step back when there is nothing
/// new to try. Unlike following a wall, it copes with loops.
pub fn tremaux(maze: &Maze, source: Node, destination: Node, tracer: &mut Option<Tracer>) -> Vec<Node> {
    traced(tracer, async |steps| tremaux_impl(maze, source, destination, steps).await)
}

pub fn tremaux_stream(maze: &Maze, source: Node, destination: Node, emit: &mut dyn FnMut(Trace)) -> Vec<Node> {
    streamed(emit, async |steps| tremaux_impl(maze, source, destination, steps).await)
}

/// Every step is one move of the walker, including the moves back.
pub(crate) async fn tremaux_impl(maze: &Maze, source: Node, destination: Node, steps: &Emitter) -> Vec<Node> {
    validate(maze, source, destination);

    let cols = maze.cols();
    let mut marked = vec![false; maze.rows() * cols];
    marked[source.row * cols + source.col] = true;
    let mut path = vec![source];

    while let Some(&current) = path.last() {
        wall_follower_step(&path, steps).await;
        if current == destination {
            break;
        }
        let fresh = current
            .neighbours_open_iter(maze, &maze.unit_shape)
            .find(|next| !marked[next.row * cols + next.col]);
        match fresh {
            Some(next) => {
                marked[next.row * cols + next.col] = true;
                path.push(next);
            }
            None => {
                path.pop();
            }
        }
    }

    path
}

pub fn wall_follower(maze: &Maze, source: Node, destination: Node, tracer: &mut Option<Tracer>) -> Vec<Node> {
    traced(tracer, async |steps| wall_follower_impl(maze, source, destination, Hand::Right, steps).await)
}

pub fn wall_follower_stream(maze: &Maze, source: Node, destination: Node, emit: &mut dyn FnMut(Trace)) -> Vec<Node> {
    streamed(emit, async |steps| wall_follower_impl(maze, source, destination, Hand::Right, steps).await)
}

pub fn left_wall_follower(maze: &Maze, source: Node, destination: Node, tracer: &mut Option<Tracer>) -> Vec<Node> {
    traced(tracer, async |steps| wall_follower_impl(maze, source, destination, Hand::Left, steps).await)
}

pub fn left_wall_follower_stream(
    maze: &Maze,
    source: Node,
    destination: Node,
    emit: &mut dyn FnMut(Trace),
) -> Vec<Node> {
    streamed(emit, async |steps| wall_follower_impl(maze, source, destination, Hand::Left, steps).await)
}

/// Which wall a follower keeps to.
#[derive(Clone, Copy)]
pub(crate) enum Hand {
    Right,
    Left,
}

/// Wall follower using each cell's neighbour order as its rotation. It always
/// finishes on loop-free mazes; with loops it can circle forever around an island, in which
/// case it gives up (empty path) when a (cell, heading) state repeats.
#[allow(clippy::too_many_arguments)]
pub(crate) async fn wall_follower_impl(
    maze: &Maze,
    source: Node,
    destination: Node,
    hand: Hand,
    steps: &Emitter,
) -> Vec<Node> {
    validate(maze, source, destination);

    let mut state_seen: HashSet<(Node, Option<Node>)> = HashSet::new();
    let mut path = vec![source];
    let mut position: HashMap<Node, usize> = HashMap::from([(source, 0)]);
    let mut current = source;
    let mut back: Option<Node> = None;

    wall_follower_step(&path, steps).await;
    while current != destination {
        if !state_seen.insert((current, back)) {
            return Vec::new();
        }
        let ring: Vec<Node> = current.neighbours_iter(&maze.unit_shape).collect();
        let start = back.and_then(|b| ring.iter().position(|n| *n == b)).unwrap_or(0);
        let next = (1..=ring.len())
            .map(|step| match hand {
                Hand::Right => ring[(start + ring.len() - step % ring.len()) % ring.len()],
                Hand::Left => ring[(start + step) % ring.len()],
            })
            .find(|node| maze[*node] == OPEN);
        let Some(next) = next else {
            return Vec::new();
        };

        match position.get(&next).copied() {
            Some(at) => {
                path.drain(at + 1..).for_each(|node| {
                    position.remove(&node);
                });
            }
            None => {
                position.insert(next, path.len());
                path.push(next);
            }
        }
        back = Some(current);
        current = next;
        wall_follower_step(&path, steps).await;
    }
    path
}
