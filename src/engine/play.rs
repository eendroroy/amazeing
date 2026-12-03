//! Walking a maze by hand.

use crate::maze::{Maze, Node, OPEN};

pub(crate) struct Play {
    pub(crate) position: Node,
    pub(crate) destination: Node,
    pub(crate) moves: usize,
}

impl Play {
    pub(crate) fn new(source: Node, destination: Node) -> Self {
        Self {
            position: source,
            destination,
            moves: 0,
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
        Some(std::mem::replace(&mut self.position, to))
    }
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
        assert_eq!(play.moves, 2);
    }
}
