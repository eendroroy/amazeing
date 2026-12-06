//! Walking a maze by hand.

use crate::engine::dispatch::{DEFAULT_WEIGHT, SolveOptions, solve_maze};
use crate::engine::procedure::SolverKind;
use crate::maze::heuristics::{dijkstra_heuristic, manhattan_heuristic};
use crate::maze::{Maze, Node, NodeFactory, OPEN, Random};
use std::collections::VecDeque;

pub(crate) struct Play {
    pub(crate) position: Node,
    pub(crate) destination: Node,
    pub(crate) moves: usize,
    /// What the cells entered so far cost to cross.
    pub(crate) cost: u32,
    /// Keys still to be collected before the destination counts.
    pub(crate) keys: Vec<Node>,
    pub(crate) chaser: Option<Chaser>,
    /// How often the chaser has reached the walker.
    pub(crate) caught: usize,
}

/// An enemy that follows the walker. Catching costs the walker time but never ends the walk, so
/// that every maze can be finished.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Chaser {
    pub(crate) position: Node,
    /// Where it starts, and returns to after a catch.
    lair: Node,
    solver: SolverKind,
    /// Moves of the walker before it stirs again.
    rest: usize,
}

/// Moves the walker gets before the chaser stirs.
const REST: usize = 10;
/// The solvers a chaser or a rival may use; each finds a route wherever the maze has no loops.
pub(crate) const FOLLOWERS: [SolverKind; 5] = [
    SolverKind::Bfs,
    SolverKind::Dfs,
    SolverKind::AStar,
    SolverKind::GreedyBestFirst,
    SolverKind::WallFollower,
];

/// The route `solver` takes from `from` to `to`; empty when it finds none.
fn route(maze: &Maze, solver: SolverKind, from: Node, to: Node) -> Vec<Node> {
    let options = SolveOptions {
        solver,
        // The cheapest route for a-star; greedy needs a sense of direction.
        heuristic: if solver == SolverKind::AStar {
            dijkstra_heuristic
        } else {
            manhattan_heuristic
        },
        weight: DEFAULT_WEIGHT,
        all_paths: false,
        max_paths: 0,
        heatmap: None,
    };
    solve_maze(maze, from, to, &options)
}

/// A way from `start` past every key to `goal`, always heading for the nearest key left.
pub(crate) fn tour(maze: &Maze, solver: SolverKind, start: Node, keys: &[Node], goal: Node) -> Option<Vec<Node>> {
    let (mut way, mut at, mut left) = (vec![start], start, keys.to_vec());
    while !left.is_empty() {
        let (index, leg) = left
            .iter()
            .map(|&key| route(maze, solver, at, key))
            .enumerate()
            .filter(|(_, leg)| !leg.is_empty())
            .min_by_key(|(_, leg)| leg.len())?;
        at = left.remove(index);
        way.extend_from_slice(&leg[1..]);
        // Keys passed on the way are already collected.
        left.retain(|key| !leg.contains(key));
    }
    let leg = route(maze, solver, at, goal);
    way.extend_from_slice(leg.get(1..)?);
    Some(way)
}

/// Up to `count` cells for keys, reachable from `start`, dead ends first.
pub(crate) fn place_keys(maze: &Maze, start: Node, goal: Node, count: usize, seed: u32) -> Vec<Node> {
    let mut seen = vec![false; maze.rows() * maze.cols()];
    let (mut ends, mut others): (Vec<Node>, Vec<Node>) = reachable(maze, start, &mut seen)
        .into_iter()
        .filter(|&node| node != start && node != goal)
        .partition(|node| node.neighbours_open_iter(maze, &maze.unit_shape).count() == 1);
    let mut random = Random::new(seed);
    random.shuffle(&mut ends);
    random.shuffle(&mut others);
    ends.into_iter().chain(others).take(count).collect()
}

/// A chaser lying in wait in the farther half of what `start` can reach.
pub(crate) fn place_chaser(maze: &Maze, solver: SolverKind, start: Node, goal: Node, seed: u32) -> Option<Chaser> {
    let mut seen = vec![false; maze.rows() * maze.cols()];
    // Cells are listed nearest first.
    let mut cells = reachable(maze, start, &mut seen);
    let mut far = cells.split_off((cells.len() / 2).max(1));
    far.retain(|&node| node != goal);
    Random::new(seed).shuffle(&mut far);
    far.first().map(|&lair| Chaser {
        position: lair,
        lair,
        solver,
        rest: REST,
    })
}

impl Play {
    pub(crate) fn new(source: Node, destination: Node) -> Self {
        Self {
            position: source,
            destination,
            moves: 0,
            cost: 0,
            keys: vec![],
            chaser: None,
            caught: 0,
        }
    }

    pub(crate) fn is_won(&self) -> bool {
        self.position == self.destination && self.keys.is_empty()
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
        let left = std::mem::replace(&mut self.position, to);
        self.keys.retain(|&key| key != to);
        self.chase(maze);
        Some(left)
    }

    /// The chaser's turn, after the walker's.
    fn chase(&mut self, maze: &Maze) {
        let won = self.is_won();
        let Some(chaser) = &mut self.chaser else { return };
        if won {
            return;
        }
        // Walking into it is as bad as being walked into.
        let mut caught = chaser.position == self.position;
        if !caught && chaser.rest > 0 {
            chaser.rest -= 1;
        } else if !caught
            // It misses every third move, so that it can be outrun.
            && !self.moves.is_multiple_of(3)
            && let Some(&next) = route(maze, chaser.solver, chaser.position, self.position).get(1)
        {
            chaser.position = next;
            caught = next == self.position;
        }
        if caught {
            self.caught += 1;
            (chaser.position, chaser.rest) = (chaser.lair, REST);
        }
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

/// The open cell the most steps from `from`, if `from` is open and reaches another.
pub(crate) fn farthest_from(maze: &Maze, from: Node) -> Option<Node> {
    if maze[from] != OPEN {
        return None;
    }
    let mut seen = vec![false; maze.rows() * maze.cols()];
    reachable(maze, from, &mut seen).last().copied().filter(|&goal| goal != from)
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

    /// A corridor with one dead end below its third cell.
    fn corridor() -> (Maze, impl Fn(usize, usize) -> Node) {
        let mut maze = Maze::new(UnitShape::Square, 2, 20, BLOCK);
        let f = NodeFactory::new(2, 20);
        let at = move |r, c| f.at(r, c).unwrap();
        maze.data[0] = vec![OPEN; 20];
        maze[at(1, 2)] = OPEN;
        (maze, at)
    }

    #[test]
    fn the_destination_waits_for_the_keys() {
        let (maze, at) = corridor();
        let keys = place_keys(&maze, at(0, 0), at(0, 3), 1, 7);
        assert!(keys == [at(1, 2)] || keys == [at(0, 19)], "dead ends come first: {keys:?}");
        let mut play = Play::new(at(0, 0), at(0, 3));
        play.keys = vec![at(1, 2)];
        for next in [at(0, 1), at(0, 2), at(0, 3)] {
            play.step(&maze, next);
        }
        assert!(!play.is_won(), "locked");
        for next in [at(0, 2), at(1, 2), at(0, 2), at(0, 3)] {
            play.step(&maze, next);
        }
        assert!(play.is_won() && play.keys.is_empty());
    }

    #[test]
    fn a_chaser_catches_one_who_stays_near_and_goes_home() {
        let (maze, at) = corridor();
        let mut play = Play::new(at(0, 1), at(0, 19));
        play.chaser = Some(Chaser {
            position: at(0, 12),
            lair: at(0, 12),
            solver: SolverKind::Bfs,
            rest: REST,
        });
        let mut moves = 0;
        while play.caught == 0 {
            play.step(&maze, at(0, if moves % 2 == 0 { 0 } else { 1 }));
            moves += 1;
            if moves <= REST {
                assert_eq!(play.chaser.unwrap().position, at(0, 12), "resting");
            }
            assert!(moves < 60, "never caught");
        }
        assert_eq!(play.chaser.unwrap().position, at(0, 12), "home again");
        assert!(play.step(&maze, at(0, 2)).is_some() || play.step(&maze, at(0, 1)).is_some(), "the walk goes on");
    }

    #[test]
    fn keys_and_a_chaser_never_stop_a_walk_from_finishing() {
        use crate::engine::dispatch::{GenerateOptions, generate_maze};
        use crate::engine::{GeneratorKind, blank_maze, middle_cell};
        for (seed, shape) in [(1, UnitShape::Square), (2, UnitShape::Hexagon), (3, UnitShape::Triangle)] {
            let mut maze = blank_maze(shape, 21, 21, 1.0);
            let source = middle_cell(&maze).unwrap();
            let options = GenerateOptions {
                generator: GeneratorKind::Dfs,
                heuristic: manhattan_heuristic,
                jumble_factor: 0,
                weight_direction: crate::maze::node::WeightDirection::Forward,
                max_extra_cycles: 0,
                braid: 0,
                sparse: 0,
                terrain: 0,
                mix: 50,
                seed,
                routes: Default::default(),
            };
            generate_maze(&mut maze, &[source], None, &options);
            let (start, goal) = farthest_pair(&maze).unwrap();
            let keys = place_keys(&maze, start, goal, 3, seed);
            assert_eq!(keys.len(), 3);
            assert_eq!(keys, place_keys(&maze, start, goal, 3, seed));
            for solver in FOLLOWERS {
                let chaser = place_chaser(&maze, solver, start, goal, seed).unwrap();
                assert_eq!(chaser.position, place_chaser(&maze, solver, start, goal, seed).unwrap().position);
                let mut play = Play::new(start, goal);
                (play.keys, play.chaser) = (keys.clone(), Some(chaser));
                for &next in &tour(&maze, SolverKind::Bfs, start, &keys, goal).unwrap()[1..] {
                    play.step(&maze, next);
                }
                assert!(play.is_won(), "{shape} {solver}");
            }
        }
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
