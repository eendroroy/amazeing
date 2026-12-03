//! The order in which a run reaches cells, for drawing it after the fact.

use crate::engine::dispatch::{GenerateOptions, SolveOptions, generate_maze_stream, solve_maze, solve_maze_stream};
use crate::engine::stats::frontier;
use crate::maze::helper::frontier_only;
use crate::maze::{Maze, Node};
use std::collections::HashSet;

/// Cells in the order the solver first reached them, and its route (empty when there is none).
pub(crate) fn visit_order(
    maze: &Maze,
    source: Node,
    destination: Node,
    options: &SolveOptions,
) -> (Vec<Node>, Vec<Node>) {
    let (mut seen, mut order) = (HashSet::new(), vec![]);
    frontier_only(|| {
        solve_maze_stream(maze, source, destination, options, &mut |step| {
            order.extend(frontier(&step).filter(|&node| seen.insert(node)));
        });
    });
    let mut route = solve_maze(maze, source, destination, options);
    if route.last() != Some(&destination) {
        route.clear();
    }
    (order, route)
}

/// Generates into `maze`, returning cells in the order they were first carved.
pub(crate) fn generation_order(
    maze: &mut Maze,
    sources: &[Node],
    destination: Option<Node>,
    options: &GenerateOptions,
) -> Vec<Node> {
    let (mut seen, mut order) = (HashSet::new(), vec![]);
    frontier_only(|| {
        generate_maze_stream(maze, sources, destination, options, &mut |step| {
            order.extend(frontier(&step).filter(|&node| seen.insert(node)));
        });
    });
    order
}
