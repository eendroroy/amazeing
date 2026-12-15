//! Play: someone walks the maze from the start to the goal, one cell at a time. Clock-free; the
//! front end keeps the time.

use crate::geometry::cell_layout;
use crate::maze::{Maze, Node, OPEN};
use std::collections::VecDeque;
use std::f32::consts::{PI, TAU};

/// What one hint costs, in moves, in the score.
pub(crate) const HINT_COST: usize = 5;

/// How far, in radians, a step may turn from the direction asked for.
const REACH: f32 = 80.0 * PI / 180.0;

#[derive(Debug, Clone)]
pub(crate) struct Play {
    cols: usize,
    goal: Node,
    /// Every cell stood on, in order, the start first; the last is where the player is.
    trail: Vec<Node>,
    /// Cells stood on at least once.
    visited: Vec<bool>,
    /// Steps taken, back-tracking included.
    pub(crate) moves: usize,
    pub(crate) hints: usize,
    /// Steps in a shortest route from the start.
    pub(crate) optimal: usize,
    /// The middle of every cell, in layout units with y growing downward.
    centres: Vec<(f32, f32)>,
}

impl Play {
    /// A game from `start` to `goal`; refused if either is closed or the goal cannot be reached.
    pub(crate) fn new(maze: &Maze, start: Node, goal: Node) -> Result<Self, String> {
        if maze[start] != OPEN || maze[goal] != OPEN {
            return Err("The start and the goal must be open cells.".to_owned());
        }
        if start == goal {
            return Err("The goal must differ from the start.".to_owned());
        }
        let optimal = distances(maze, goal)[start.row * maze.cols() + start.col]
            .ok_or("The goal cannot be reached from the start.")?;
        let (_, polygons) = cell_layout(maze.unit_shape, maze.rows(), maze.cols(), 1.0);
        let centres = polygons
            .iter()
            .map(|corners| {
                let sum = corners.iter().fold((0.0, 0.0), |sum, p| (sum.0 + p.0, sum.1 + p.1));
                let count = corners.len().max(1) as f32;
                (sum.0 / count, sum.1 / count)
            })
            .collect();
        let mut visited = vec![false; maze.rows() * maze.cols()];
        visited[start.row * maze.cols() + start.col] = true;
        Ok(Self {
            cols: maze.cols(),
            goal,
            trail: vec![start],
            visited,
            moves: 0,
            hints: 0,
            optimal,
            centres,
        })
    }

    fn index(&self, node: Node) -> usize {
        node.row * self.cols + node.col
    }

    pub(crate) fn position(&self) -> Node {
        *self.trail.last().expect("the trail starts at the start")
    }

    pub(crate) fn goal(&self) -> Node {
        self.goal
    }

    pub(crate) fn won(&self) -> bool {
        self.position() == self.goal
    }

    /// Cells stood on at least once.
    pub(crate) fn visited(&self) -> impl Iterator<Item = Node> + '_ {
        let mut seen = vec![false; self.visited.len()];
        self.trail
            .iter()
            .copied()
            .filter(move |&node| !std::mem::replace(&mut seen[node.row * self.cols + node.col], true))
    }

    /// Steps to `next` if it is an open neighbour of where the player stands. Nothing moves once won.
    pub(crate) fn step_to(&mut self, maze: &Maze, next: Node) -> bool {
        if self.won() || !self.position().neighbours_open_iter(maze, &maze.unit_shape).any(|n| n == next) {
            return false;
        }
        self.trail.push(next);
        let index = self.index(next);
        self.visited[index] = true;
        self.moves += 1;
        true
    }

    /// Steps to the open neighbour that lies nearest the direction `angle` (radians; 0 right,
    /// a quarter turn down), if one lies within 80 degrees of it.
    pub(crate) fn step_toward(&mut self, maze: &Maze, angle: f32) -> bool {
        let here = self.centres[self.index(self.position())];
        let best = self
            .position()
            .neighbours_open_iter(maze, &maze.unit_shape)
            .map(|next| {
                let there = self.centres[self.index(next)];
                let heading = (there.1 - here.1).atan2(there.0 - here.0);
                let off = (heading - angle).rem_euclid(TAU);
                (next, off.min(TAU - off))
            })
            .filter(|&(_, off)| off <= REACH)
            .min_by(|a, b| a.1.total_cmp(&b.1));
        best.is_some_and(|(next, _)| self.step_to(maze, next))
    }

    /// The next cell of a shortest route from where the player stands; counts as a hint.
    pub(crate) fn hint(&mut self, maze: &Maze) -> Option<Node> {
        if self.won() {
            return None;
        }
        let distance = distances(maze, self.goal);
        let here = distance[self.index(self.position())]?;
        let next = self
            .position()
            .neighbours_open_iter(maze, &maze.unit_shape)
            .find(|&next| distance[self.index(next)] == Some(here - 1))?;
        self.hints += 1;
        Some(next)
    }

    /// How close the walk came to a shortest route, from 0 to 1: hints count as extra moves.
    pub(crate) fn score(&self) -> f64 {
        let spent = self.moves + HINT_COST * self.hints;
        if spent == 0 {
            0.0
        } else {
            (self.optimal as f64 / spent as f64).min(1.0)
        }
    }

    /// Cells the player may see in fog: those stood on and their open neighbours, and the goal.
    pub(crate) fn in_sight(&self, maze: &Maze) -> Vec<bool> {
        let mut sight = vec![false; self.visited.len()];
        for node in self.visited() {
            sight[self.index(node)] = true;
            for next in node.neighbours_open_iter(maze, &maze.unit_shape) {
                sight[self.index(next)] = true;
            }
        }
        sight[self.index(self.goal)] = true;
        sight
    }
}

/// Steps from every open cell to `to`; none for a cell that cannot reach it.
fn distances(maze: &Maze, to: Node) -> Vec<Option<usize>> {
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
    use crate::engine::{GenerateOptions, blank_maze, generate_maze, start_cell};
    use crate::maze::{BLOCK, NodeFactory, UnitShape};
    use std::f32::consts::FRAC_PI_2;

    const RIGHT: f32 = 0.0;
    const DOWN: f32 = FRAC_PI_2;
    const LEFT: f32 = PI;
    const UP: f32 = -FRAC_PI_2;

    /// An L: across the top row, then down the right column.
    fn ell() -> Maze {
        let mut maze = Maze::new(UnitShape::Square, 3, 3, BLOCK);
        let f = NodeFactory::new(3, 3);
        for (row, col) in [(0, 0), (0, 1), (0, 2), (1, 2), (2, 2)] {
            maze[f.at(row, col).unwrap()] = OPEN;
        }
        maze
    }

    #[test]
    fn arrows_walk_the_open_neighbours_and_walls_stop_them() {
        let maze = ell();
        let f = NodeFactory::new(3, 3);
        let mut play = Play::new(&maze, f.at(0, 0).unwrap(), f.at(2, 2).unwrap()).unwrap();
        assert_eq!(play.optimal, 4);
        assert!(!play.step_toward(&maze, DOWN), "a wall below");
        assert!(!play.step_toward(&maze, UP), "the edge above");
        assert!(play.step_toward(&maze, RIGHT));
        assert!(play.step_toward(&maze, LEFT), "back is a move too");
        for angle in [RIGHT, RIGHT, DOWN, DOWN] {
            assert!(play.step_toward(&maze, angle));
        }
        assert!(play.won());
        assert_eq!(play.moves, 6);
        assert!(!play.step_toward(&maze, UP), "nothing moves once won");
        assert!((play.score() - 4.0 / 6.0).abs() < 1e-9);
        assert_eq!(play.visited().count(), 5);
    }

    #[test]
    fn a_hint_shows_the_next_cell_from_where_the_player_stands_and_costs() {
        let maze = ell();
        let f = NodeFactory::new(3, 3);
        let mut play = Play::new(&maze, f.at(0, 1).unwrap(), f.at(2, 2).unwrap()).unwrap();
        assert!(play.step_to(&maze, f.at(0, 0).unwrap()));
        assert_eq!(play.hint(&maze), f.at(0, 1));
        assert_eq!(play.hints, 1);
        assert!(!play.step_to(&maze, f.at(1, 1).unwrap()), "a closed cell");
        assert!(!play.step_to(&maze, f.at(0, 2).unwrap()), "not a neighbour");
        for (row, col) in [(0, 1), (0, 2), (1, 2), (2, 2)] {
            assert!(play.step_to(&maze, f.at(row, col).unwrap()));
        }
        assert_eq!(play.hint(&maze), None);
        // Three steps were needed, five taken, one hint.
        assert!((play.score() - 3.0 / 10.0).abs() < 1e-9);
    }

    #[test]
    fn fog_shows_the_trail_its_neighbours_and_the_goal() {
        let maze = ell();
        let f = NodeFactory::new(3, 3);
        let play = Play::new(&maze, f.at(0, 0).unwrap(), f.at(2, 2).unwrap()).unwrap();
        let sight = play.in_sight(&maze);
        let seen: Vec<_> = (0..9).filter(|&i| sight[i]).collect();
        assert_eq!(seen, [0, 1, 8]);
    }

    #[test]
    fn closed_or_cut_off_ends_are_refused() {
        let mut maze = ell();
        let f = NodeFactory::new(3, 3);
        let (start, goal) = (f.at(0, 0).unwrap(), f.at(2, 2).unwrap());
        assert!(Play::new(&maze, start, f.at(1, 1).unwrap()).is_err());
        assert!(Play::new(&maze, start, start).is_err());
        maze[f.at(1, 2).unwrap()] = BLOCK;
        assert!(Play::new(&maze, start, goal).unwrap_err().contains("cannot be reached"));
    }

    #[test]
    fn every_shape_can_be_walked_to_the_goal_by_hints_and_by_arrows() {
        for shape in UnitShape::ALL.into_iter().chain([UnitShape::Voronoi(5)]) {
            let mut maze = blank_maze(shape, 8, 9, 1.0);
            let start = start_cell(&maze).unwrap();
            let options = GenerateOptions {
                generator: crate::engine::GeneratorKind::Dfs,
                heuristic: crate::maze::heuristics::Heuristic::Manhattan,
                jumble_factor: 0,
                weight_direction: crate::maze::node::WeightDirection::Forward,
                max_extra_cycles: 0,
                braid: 0,
                sparse: 0,
                terrain: 0,
                mix: 50,
                seed: 3,
                routes: Default::default(),
            };
            generate_maze(&mut maze, &[start], None, &options);
            let goal = crate::engine::farthest_from(&maze, start).unwrap();
            let mut play = Play::new(&maze, start, goal).unwrap();
            while let Some(next) = play.hint(&maze) {
                assert!(play.step_to(&maze, next), "{shape}");
            }
            assert!(play.won(), "{shape}");
            assert_eq!(play.moves, play.optimal, "{shape}");

            // Some arrow or diagonal moves from the start; a click reaches any neighbour.
            let play = Play::new(&maze, start, goal).unwrap();
            let directions = (0..8).map(|i| i as f32 * PI / 4.0);
            let mut stepped = 0;
            for angle in directions {
                let mut probe = play.clone();
                stepped += usize::from(probe.step_toward(&maze, angle));
            }
            assert!(stepped > 0, "{shape}: some arrow moves from the start");
        }
    }
}
