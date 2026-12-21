//! The order in which a run reaches cells, for drawing it after the fact.

use crate::engine::dispatch::{SolveOptions, solve_maze, solving};
use crate::maze::{Maze, Node};
use std::collections::HashSet;

/// The cell each step of a watched run reaches, and its route (empty when there is none). Steps that
/// change nothing but the ends are left out, as a watched run does not count them, so runs given the
/// same number of entries finish on the same step of a race.
pub(crate) fn step_heads(
    maze: &Maze,
    source: Node,
    destination: Node,
    options: &SolveOptions,
) -> (Vec<Node>, Vec<Node>) {
    let mut steps = vec![];
    let end = |node: &Node| *node == source || *node == destination;
    solving(maze, source, destination, options).each(&mut |step| {
        let shown = step.shown.iter().map(|(node, _)| node);
        if step.removed.iter().chain(shown).any(|node| !end(node)) {
            steps.push(step.head);
        }
    });
    let mut route = solve_maze(maze, source, destination, options);
    if route.last() != Some(&destination) {
        route.clear();
    }
    (steps, route)
}

/// Cells in the order the solver first reached them, and its route (empty when there is none).
pub(crate) fn visit_order(
    maze: &Maze,
    source: Node,
    destination: Node,
    options: &SolveOptions,
) -> (Vec<Node>, Vec<Node>) {
    let (mut seen, mut order) = (HashSet::new(), vec![]);
    solving(maze, source, destination, options).heads(&mut |node| {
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
