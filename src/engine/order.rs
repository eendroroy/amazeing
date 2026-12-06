//! The order in which a run reaches cells, for drawing it after the fact.

use crate::engine::dispatch::{SolveOptions, solve_maze, solve_maze_heads};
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
    solve_maze_heads(maze, source, destination, options, &mut |node| {
        if seen.insert(node) {
            order.push(node);
        }
    });
    let mut route = solve_maze(maze, source, destination, options);
    if route.last() != Some(&destination) {
        route.clear();
    }
    (order, route)
}
