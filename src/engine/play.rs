//! Walking a maze by hand.

use crate::maze::{Maze, Node, NodeFactory, OPEN};
use std::collections::VecDeque;

pub(crate) struct Play {
    pub(crate) position: Node,
    pub(crate) destination: Node,
    pub(crate) moves: usize,
    /// What the cells entered so far cost to cross.
    pub(crate) cost: u32,
}

impl Play {
    pub(crate) fn new(source: Node, destination: Node) -> Self {
        Self {
            position: source,
            destination,
            moves: 0,
            cost: 0,
        }
    }

    pub(crate) fn is_won(&self) -> bool {
        self.position == self.destination
    }

    /// Steps onto `to` if it is an open neighbour and the destination is not yet reached.
    /// Returns the cell left behind.
    pub(crate) fn step(&mut self, maze: &Maze, to: Node) -> Option<Node> {
        let adjacent = self.position.neighbours_open_iter(maze, &maze.unit_shape).any(|n| n == to);
        if self.is_won() || !adjacent || maze[to] != OPEN {
            return None;
        }
        self.moves += 1;
        self.cost += maze.terrain(to.row, to.col).cost();
        Some(std::mem::replace(&mut self.position, to))
    }
}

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

/// Two cells far apart in the largest connected part of the maze, if it has two cells.
pub(crate) fn farthest_pair(maze: &Maze) -> Option<(Node, Node)> {
    let factory = NodeFactory::new(maze.rows(), maze.cols());
    let mut seen = vec![false; maze.rows() * maze.cols()];
    let mut largest: Vec<Node> = vec![];
    for row in 0..maze.rows() {
        for col in 0..maze.cols() {
            if maze.data[row][col] == OPEN && !seen[row * maze.cols() + col] {
                let part = reachable(maze, factory.at(row, col)?, &mut seen);
                if part.len() > largest.len() {
                    largest = part;
                }
            }
        }
    }
    if largest.len() < 2 {
        return None;
    }
    // The farthest cell from any cell, then the farthest from that one.
    let start = *largest.last()?;
    seen.fill(false);
    let goal = *reachable(maze, start, &mut seen).last()?;
    Some((start, goal))
}

/// Which cells are within `radius` steps of `centre`, walls or not, row by row.
pub(crate) fn visible(maze: &Maze, centre: Node, radius: usize) -> Vec<bool> {
    let mut seen = vec![false; maze.rows() * maze.cols()];
    seen[centre.row * maze.cols() + centre.col] = true;
    let mut edge = vec![centre];
    for _ in 0..radius {
        let mut next = vec![];
        for node in edge {
            for beside in node.neighbours_iter(&maze.unit_shape) {
                let at = beside.row * maze.cols() + beside.col;
                if beside.row < maze.rows() && beside.col < maze.cols() && !std::mem::replace(&mut seen[at], true) {
                    next.push(beside);
                }
            }
        }
        edge = next;
    }
    seen
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maze::{BLOCK, NodeFactory, UnitShape};

    #[test]
    fn only_open_neighbours_can_be_entered_until_the_end() {
        let mut maze = Maze::new(UnitShape::Square, 2, 3, OPEN);
        let f = NodeFactory::new(2, 3);
        let at = |r, c| f.at(r, c).unwrap();
        maze[at(1, 0)] = BLOCK;
        let mut play = Play::new(at(0, 0), at(0, 2));
        assert_eq!(play.step(&maze, at(1, 0)), None, "blocked");
        assert_eq!(play.step(&maze, at(0, 2)), None, "not adjacent");
        assert_eq!(play.step(&maze, at(0, 1)), Some(at(0, 0)));
        assert!(!play.is_won());
        assert_eq!(play.step(&maze, at(0, 2)), Some(at(0, 1)));
        assert!(play.is_won());
        assert_eq!(play.step(&maze, at(0, 1)), None, "finished");
        assert_eq!((play.moves, play.cost), (2, 2));
    }

    #[test]
    fn terrain_adds_to_the_cost() {
        let mut maze = Maze::new(UnitShape::Square, 1, 3, OPEN);
        maze.set_terrain(0, 1, crate::maze::Terrain::Water);
        let f = NodeFactory::new(1, 3);
        let mut play = Play::new(f.at(0, 0).unwrap(), f.at(0, 2).unwrap());
        play.step(&maze, f.at(0, 1).unwrap());
        play.step(&maze, f.at(0, 2).unwrap());
        assert_eq!((play.moves, play.cost), (2, 11));
    }

    #[test]
    fn the_farthest_pair_is_the_ends_of_the_largest_part() {
        let mut maze = Maze::new(UnitShape::Square, 1, 7, OPEN);
        maze[NodeFactory::new(1, 7).at(0, 2).unwrap()] = BLOCK;
        let (start, goal) = farthest_pair(&maze).unwrap();
        let mut ends = [start.col, goal.col];
        ends.sort_unstable();
        assert_eq!(ends, [3, 6]);
        assert_eq!(farthest_pair(&Maze::new(UnitShape::Square, 3, 3, BLOCK)), None);
        assert_eq!(farthest_pair(&Maze::new(UnitShape::Square, 1, 1, OPEN)), None);
    }

    #[test]
    fn fog_shows_cells_within_the_radius() {
        let maze = Maze::new(UnitShape::Square, 5, 5, BLOCK);
        let centre = NodeFactory::new(5, 5).at(2, 2).unwrap();
        let count = |radius| visible(&maze, centre, radius).iter().filter(|&&seen| seen).count();
        assert_eq!((count(0), count(1), count(2), count(9)), (1, 5, 13, 25));
    }
}
