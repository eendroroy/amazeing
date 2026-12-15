//! How far cells are from one another, step by step.

use crate::maze::{Maze, Node, OPEN};
use std::collections::VecDeque;

/// Open cells reachable from `from`, nearest first.
fn reachable(maze: &Maze, from: Node, seen: &mut [bool]) -> Vec<Node> {
    let index = |node: Node| node.row * maze.cols() + node.col;
    let (mut found, mut queue) = (vec![], VecDeque::from([from]));
    seen[index(from)] = true;
    while let Some(node) = queue.pop_front() {
        found.push(node);
        for next in node.neighbours_open_iter(maze, &maze.unit_shape) {
            if !std::mem::replace(&mut seen[index(next)], true) {
                queue.push_back(next);
            }
        }
    }
    found
}

/// The open cell the most steps from `from`, if `from` is open and reaches another.
pub(crate) fn farthest_from(maze: &Maze, from: Node) -> Option<Node> {
    if maze[from] != OPEN {
        return None;
    }
    let mut seen = vec![false; maze.rows() * maze.cols()];
    reachable(maze, from, &mut seen).last().copied().filter(|&goal| goal != from)
}

/// Steps from every open cell to `to`; none for a cell that cannot reach it.
pub(crate) fn distances(maze: &Maze, to: Node) -> Vec<Option<usize>> {
    let to = maze.own(to);
    let index = |node: Node| node.row * maze.cols() + node.col;
    let mut distance = vec![None; maze.rows() * maze.cols()];
    distance[index(to)] = Some(0);
    let mut queue = VecDeque::from([to]);
    while let Some(node) = queue.pop_front() {
        let here = distance[index(node)].unwrap_or_default();
        for next in node.neighbours_open_iter(maze, &maze.unit_shape) {
            if distance[index(next)].is_none() {
                distance[index(next)] = Some(here + 1);
                queue.push_back(next);
            }
        }
    }
    distance
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maze::{BLOCK, NodeFactory, UnitShape};

    #[test]
    fn the_farthest_cell_is_the_far_end_of_the_corridor() {
        let mut maze = Maze::new(UnitShape::Square, 3, 3, BLOCK);
        let f = NodeFactory::new(3, 3);
        for (row, col) in [(0, 0), (0, 1), (0, 2), (1, 2), (2, 2)] {
            maze.data[row][col] = OPEN;
        }
        assert_eq!(farthest_from(&maze, f.at(0, 0).unwrap()), f.at(2, 2));
        assert_eq!(farthest_from(&maze, f.at(1, 1).unwrap()), None, "a wall reaches nothing");
        let lone = NodeFactory::new(1, 1).at(0, 0).unwrap();
        assert_eq!(farthest_from(&Maze::new(UnitShape::Square, 1, 1, OPEN), lone), None);
    }
}
