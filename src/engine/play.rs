//! Play: someone walks the maze from the start to the goal, one cell at a time. Clock-free; the
//! front end keeps the time.

use super::reach::distances;
use crate::geometry::centres::Centres;
use crate::maze::{Maze, Node, OPEN};
use std::f32::consts::{PI, TAU};

/// What one hint costs, in moves, in the score.
pub(crate) const HINT_COST: usize = 5;

/// How far, in radians, a step may turn from the direction asked for.
const REACH: f32 = 80.0 * PI / 180.0;

/// What the player asks for, played by [`Play::play`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Move {
    /// To this cell, if it is an open neighbour.
    To(Node),
    /// To the open neighbour nearest this direction (radians; 0 right, a quarter turn down), if one lies within 80
    /// degrees of it.
    Toward(f32),
    /// Up or down the stair the player stands on.
    Climb,
}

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
    centres: Centres,
}

impl Play {
    /// A game from `start` to `goal`; refused if either is closed or the goal cannot be reached.
    pub(crate) fn new(maze: &Maze, start: Node, goal: Node) -> Result<Self, super::PlayError> {
        let (start, goal) = (maze.own(start), maze.own(goal));
        if maze[start] != OPEN || maze[goal] != OPEN {
            return Err(super::PlayError::EndsNotOpen);
        }
        if start == goal {
            return Err(super::PlayError::SameEnds);
        }
        let optimal =
            distances(maze, goal)[start.row * maze.cols() + start.col].ok_or(super::PlayError::Unreachable)?;
        let centres = Centres::of(maze);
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

    /// The cell `step` would take the player to, without moving them: none if it goes nowhere. Nothing moves
    /// once won.
    pub(super) fn target(&self, maze: &Maze, step: Move) -> Option<Node> {
        if self.won() {
            return None;
        }
        let here = self.position();
        match step {
            Move::To(next) => here
                .neighbours_open_iter(maze, &maze.unit_shape)
                .any(|n| n == next)
                .then_some(next),
            Move::Toward(angle) => {
                // A stair has no heading on the page; it is taken on its own key.
                let stair = maze.stair_from(here);
                here.neighbours_open_iter(maze, &maze.unit_shape)
                    .filter(|&next| Some(next) != stair)
                    .map(|next| {
                        let heading = self.centres.heading(here, next);
                        let off = (heading - angle).rem_euclid(TAU);
                        (next, off.min(TAU - off))
                    })
                    .filter(|&(_, off)| off <= REACH)
                    .min_by(|a, b| a.1.total_cmp(&b.1))
                    .map(|(next, _)| next)
            }
            Move::Climb => maze.stair_from(here),
        }
    }

    /// Plays `step`: true if the player moved.
    pub(crate) fn play(&mut self, maze: &Maze, step: Move) -> bool {
        let Some(next) = self.target(maze, step) else {
            return false;
        };
        self.trail.push(next);
        let index = self.index(next);
        self.visited[index] = true;
        self.moves += 1;
        true
    }

    /// Whether the player has stood on `node`.
    pub(crate) fn been_to(&self, node: Node) -> bool {
        self.visited[self.index(node)]
    }

    /// Steps in a shortest route from where the player stands.
    pub(crate) fn left(&self, maze: &Maze) -> Option<usize> {
        distances(maze, self.goal)[self.index(self.position())]
    }

    /// The cells that stay open while the maze changes: the player's, the goal and the start.
    pub(crate) fn kept(&self) -> [Node; 3] {
        [self.position(), self.goal, self.trail[0]]
    }

    /// The cell halfway along a shortest route from where the player stands.
    pub(crate) fn halfway(&self, maze: &Maze) -> Node {
        let distance = distances(maze, self.goal);
        let far = |node: Node| distance[self.index(node)];
        let mut here = self.position();
        for _ in 0..far(here).unwrap_or(0) / 2 {
            let closer = |&next: &Node| far(next) < far(here) && far(next).is_some();
            let next = here.neighbours_open_iter(maze, &maze.unit_shape).find(closer);
            here = next.unwrap_or(here);
        }
        here
    }

    /// The next cell of a shortest route from where the player stands, without counting a hint.
    pub(crate) fn next_on_route(&self, maze: &Maze) -> Option<Node> {
        if self.won() {
            return None;
        }
        let distance = distances(maze, self.goal);
        let here = distance[self.index(self.position())]?;
        self.position()
            .neighbours_open_iter(maze, &maze.unit_shape)
            .find(|&next| distance[self.index(next)] == Some(here - 1))
    }

    /// [`Self::next_on_route`], counted as a hint.
    pub(crate) fn hint(&mut self, maze: &Maze) -> Option<Node> {
        let next = self.next_on_route(maze)?;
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{Changing, GenerateOptions, blank_maze, generate_maze, start_cell};
    use crate::maze::living::Change;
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
        assert!(!play.play(&maze, Move::Toward(DOWN)), "a wall below");
        assert!(!play.play(&maze, Move::Toward(UP)), "the edge above");
        assert!(play.play(&maze, Move::Toward(RIGHT)));
        assert!(play.play(&maze, Move::Toward(LEFT)), "back is a move too");
        for angle in [RIGHT, RIGHT, DOWN, DOWN] {
            assert!(play.play(&maze, Move::Toward(angle)));
        }
        assert!(play.won());
        assert_eq!(play.moves, 6);
        assert!(!play.play(&maze, Move::Toward(UP)), "nothing moves once won");
        assert!((play.score() - 4.0 / 6.0).abs() < 1e-9);
        assert_eq!(play.visited().count(), 5);
    }

    #[test]
    fn a_hint_shows_the_next_cell_from_where_the_player_stands_and_costs() {
        let maze = ell();
        let f = NodeFactory::new(3, 3);
        let mut play = Play::new(&maze, f.at(0, 1).unwrap(), f.at(2, 2).unwrap()).unwrap();
        assert!(play.play(&maze, Move::To(f.at(0, 0).unwrap())));
        assert_eq!(play.hint(&maze), f.at(0, 1));
        assert_eq!(play.hints, 1);
        assert!(!play.play(&maze, Move::To(f.at(1, 1).unwrap())), "a closed cell");
        assert!(!play.play(&maze, Move::To(f.at(0, 2).unwrap())), "not a neighbour");
        for (row, col) in [(0, 1), (0, 2), (1, 2), (2, 2)] {
            assert!(play.play(&maze, Move::To(f.at(row, col).unwrap())));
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
        assert_eq!(Play::new(&maze, start, f.at(1, 1).unwrap()).err(), Some(super::super::PlayError::EndsNotOpen));
        assert_eq!(Play::new(&maze, start, start).err(), Some(super::super::PlayError::SameEnds));
        maze[f.at(1, 2).unwrap()] = BLOCK;
        assert_eq!(Play::new(&maze, start, goal).err(), Some(super::super::PlayError::Unreachable));
    }

    #[test]
    fn every_shape_can_be_walked_to_the_goal_by_hints_and_by_arrows() {
        for shape in UnitShape::ALL.into_iter().chain([UnitShape::Voronoi(5)]) {
            let mut maze = blank_maze(shape, 8, 9, 1.0);
            let start = start_cell(&maze).unwrap();
            let options = GenerateOptions {
                generator: crate::engine::GeneratorKind::Dfs,
                seed: 3,
                ..Default::default()
            };
            generate_maze(&mut maze, &[start], None, &options);
            let goal = crate::engine::farthest_from(&maze, start).unwrap();
            let mut play = Play::new(&maze, start, goal).unwrap();
            while let Some(next) = play.hint(&maze) {
                assert!(play.play(&maze, Move::To(next)), "{shape}");
            }
            assert!(play.won(), "{shape}");
            assert_eq!(play.moves, play.optimal, "{shape}");

            // Some arrow or diagonal moves from the start; a click reaches any neighbour.
            let play = Play::new(&maze, start, goal).unwrap();
            let directions = (0..8).map(|i| i as f32 * PI / 4.0);
            let mut stepped = 0;
            for angle in directions {
                let mut probe = play.clone();
                stepped += usize::from(probe.play(&maze, Move::Toward(angle)));
            }
            assert!(stepped > 0, "{shape}: some arrow moves from the start");
        }
    }

    /// A maze on rooms with a game from one corner to the other.
    fn on_rooms(seed: u32) -> (Maze, Play) {
        let mut maze = Maze::new(UnitShape::Square, 15, 15, BLOCK);
        let at = |row, col| NodeFactory::new(15, 15).at(row, col).unwrap();
        let options = GenerateOptions {
            generator: crate::engine::GeneratorKind::Wilson,
            seed,
            ..Default::default()
        };
        generate_maze(&mut maze, &[at(0, 0)], None, &options);
        let play = Play::new(&maze, at(0, 0), at(14, 14)).unwrap();
        (maze, play)
    }

    fn make(maze: &mut Maze, changes: &[Change]) {
        for change in changes {
            assert_eq!((maze[change.opened], maze[change.closed]), (BLOCK, OPEN));
            (maze[change.opened], maze[change.closed]) = (OPEN, BLOCK);
        }
    }

    #[test]
    fn hints_lead_to_the_goal_while_the_maze_changes_and_a_seed_repeats_it() {
        let walk = |seed: u32| {
            let (mut maze, mut play) = on_rooms(seed);
            let mut changing = Changing::of(&maze, play.halfway(&maze), seed).unwrap();
            for _ in 0..5_000 {
                make(&mut maze, &changing.pass(&play.kept(), 0.25, 5.0));
                assert_eq!((maze[play.position()], maze[play.goal()]), (OPEN, OPEN));
                assert!(play.left(&maze).is_some(), "the goal can always be reached");
                let Some(next) = play.next_on_route(&maze) else { break };
                assert!(play.play(&maze, Move::To(next)));
            }
            assert!(play.won() && changing.changed, "seed {seed}");
            (maze.data, play.moves)
        };
        for seed in 1..=20 {
            assert_eq!(walk(seed), walk(seed));
        }
    }

    #[test]
    fn a_player_who_waits_in_a_passage_keeps_it_open() {
        let (mut maze, mut play) = on_rooms(3);
        let next = play.next_on_route(&maze).unwrap();
        assert!(play.play(&maze, Move::To(next)), "one step from a room is a passage");
        assert_eq!((next.row + next.col) % 2, 1);
        let mut changing = Changing::of(&maze, play.halfway(&maze), 1).unwrap();
        for _ in 0..1_000 {
            make(&mut maze, &changing.pass(&play.kept(), 1.0, 10.0));
            assert_eq!(maze[next], OPEN);
        }
    }

    #[test]
    fn changes_keep_to_the_rate_and_drop_what_a_long_wait_leaves() {
        let (maze, play) = on_rooms(3);
        let mut changing = Changing::of(&maze, play.halfway(&maze), 1).unwrap();
        let made: usize = (0..100).map(|_| changing.pass(&play.kept(), 0.1, 5.0).len()).sum();
        assert!((49..=50).contains(&made), "{made}");
        assert_eq!(changing.pass(&play.kept(), 3_600.0, 30.0).len(), 30);
        assert!(changing.pass(&play.kept(), -5.0, 30.0).is_empty(), "a clock set back changes nothing");
    }
}
