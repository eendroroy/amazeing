//! Making the mazes of a set: the same settings, one seed each.

use super::Entry;
use crate::engine::{
    GenerateOptions, Level, SolveOptions, SolverKind, TRIES, farthest_from, generate_maze, seek, solve_maze,
};
use crate::maze::heuristics::Heuristic;
use crate::maze::{Maze, Node, OPEN};

/// The maze code of the maze a seed makes, if it has one, and the options that make it.
pub(crate) type Recipe = Box<dyn Fn(u32) -> (Option<String>, GenerateOptions) + Send>;

/// What the mazes of a set share.
pub(crate) struct Set {
    pub(crate) blank: Maze,
    /// Rows and columns as asked for; some shapes lay out more.
    pub(crate) size: (usize, usize),
    pub(crate) starts: Vec<Node>,
    /// None for the goal each maze picks itself.
    pub(crate) goal: Option<Node>,
    /// The difficulty seeds are tried for; none for any.
    pub(crate) level: Option<Level>,
    pub(crate) recipe: Recipe,
}

/// One maze of a set.
pub(crate) struct Made {
    pub(crate) entry: Entry,
    /// The seed that made it, which a difficulty may have changed.
    pub(crate) seed: u32,
    /// Whether no seed tried gave the difficulty asked for.
    pub(crate) missed: bool,
    /// What could not be done in full.
    pub(crate) notes: Vec<String>,
}

impl Set {
    /// Makes the maze of `seed`, or of one found from it when a difficulty is asked for.
    pub(crate) fn make(&self, mut seed: u32) -> Made {
        let mut missed = false;
        if let Some(level) = self.level {
            let (_, options) = (self.recipe)(seed);
            if let Some(sought) = seek(&self.blank, &self.starts, self.goal, &options, level, TRIES) {
                (seed, missed) = (sought.seed, !sought.hit);
            }
        }
        let (code, options) = (self.recipe)(seed);
        let mut maze = self.blank.clone();
        let outcome = generate_maze(&mut maze, &self.starts, self.goal, &options);
        // An end the maze could not reach stays a wall, as in the window.
        let start = self.starts.iter().copied().find(|&node| maze[node] == OPEN);
        let ends = start.and_then(|start| {
            let goal = outcome.goal.or(self.goal).filter(|&goal| maze[goal] == OPEN);
            Some((start, goal.or_else(|| farthest_from(&maze, start))?))
        });
        let (rows, cols) = self.size;
        let entry = Entry {
            caption: format!("{} {rows}x{cols} {}, seed {seed}", maze.unit_shape, options.generator),
            route: ends.map(|ends| route_between(&maze, ends)).unwrap_or_default(),
            ends,
            code,
            maze,
        };
        Made {
            entry,
            seed,
            missed,
            notes: outcome.notes,
        }
    }
}

/// The shortest route between the ends; empty when there is none.
pub(crate) fn route_between(maze: &Maze, (start, goal): (Node, Node)) -> Vec<Node> {
    let options = SolveOptions {
        solver: SolverKind::Bfs,
        heuristic: Heuristic::Dijkstra,
        ..Default::default()
    };
    solve_maze(maze, start, goal, &options)
}
