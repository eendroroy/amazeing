//! Numbers that describe a maze and how a solver went about it.

use crate::engine::dispatch::{SolveOptions, solve_maze, solve_maze_stream};
use crate::maze::helper::frontier_only;
use crate::maze::heuristics::dijkstra_heuristic;
use crate::maze::{Maze, Node, NodeFactory, OPEN, Trace, solver};
use std::collections::HashSet;
use std::time::Duration;
use web_time::Instant;

/// The cell a trace step has just reached: the one with the highest rank.
pub(crate) fn frontier(step: &Trace) -> Option<Node> {
    step.iter().max_by_key(|(_, rank)| **rank).map(|(node, _)| *node)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct MazeStats {
    pub(crate) open: usize,
    /// Open cells with one open neighbour.
    pub(crate) dead_ends: usize,
    /// Open cells with three or more open neighbours.
    pub(crate) junctions: usize,
}

pub(crate) fn maze_stats(maze: &Maze) -> MazeStats {
    let factory = NodeFactory::new(maze.rows(), maze.cols());
    let mut stats = MazeStats::default();
    for row in 0..maze.rows() {
        for col in 0..maze.cols() {
            let Some(node) = factory.at(row, col).filter(|&node| maze[node] == OPEN) else {
                continue;
            };
            stats.open += 1;
            match node.neighbours_open_iter(maze, &maze.unit_shape).count() {
                1 => stats.dead_ends += 1,
                3.. => stats.junctions += 1,
                _ => {}
            }
        }
    }
    stats
}

/// A solver's route and the work it took.
#[derive(Debug, Clone)]
pub(crate) struct SolveReport {
    /// Source to destination; empty when the solver found no route.
    pub(crate) path: Vec<Node>,
    /// Distinct cells the solver reached, or filled in for dead-end filling.
    pub(crate) visited: usize,
    /// Cells in a shortest route; zero when there is none.
    pub(crate) shortest: usize,
    /// Route cost and cheapest cost, for mazes with terrain.
    pub(crate) cost: Option<(u32, u32)>,
    /// Time for one run without recording steps.
    pub(crate) elapsed: Duration,
}

/// The cost of entering every cell of a route after its first.
fn route_cost(maze: &Maze, path: &[Node]) -> u32 {
    path.iter().skip(1).map(|&node| maze.cost(node)).sum()
}

/// Solves from `source` to `destination`, which must be open cells.
pub(crate) fn solve_report(maze: &Maze, source: Node, destination: Node, options: &SolveOptions) -> SolveReport {
    let started = Instant::now();
    let mut path = solve_maze(maze, source, destination, options);
    let elapsed = started.elapsed();
    if path.first() != Some(&source) || path.last() != Some(&destination) {
        path.clear();
    }
    let mut seen = HashSet::new();
    frontier_only(|| {
        solve_maze_stream(maze, source, destination, options, &mut |step| seen.extend(frontier(&step)));
    });
    let cost = maze.has_terrain().then(|| {
        let cheapest = solver::a_star(maze, source, destination, dijkstra_heuristic, &mut None);
        (route_cost(maze, &path), route_cost(maze, &cheapest))
    });
    SolveReport {
        cost,
        path,
        visited: seen.len(),
        shortest: solver::bfs(maze, source, destination, &mut None).len(),
        elapsed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::DEFAULT_WEIGHT;
    use crate::engine::SolverKind;
    use crate::maze::heuristics::manhattan_heuristic;
    use crate::maze::{BLOCK, Terrain, UnitShape};
    use clap::ValueEnum;

    fn options(solver: SolverKind) -> SolveOptions {
        SolveOptions {
            solver,
            heuristic: manhattan_heuristic,
            weight: DEFAULT_WEIGHT,
            all_paths: false,
            max_paths: 0,
            heatmap: None,
        }
    }

    /// A plus-shaped corridor: one junction and four dead ends.
    fn plus() -> Maze {
        let (o, b) = (OPEN, BLOCK);
        Maze::from(UnitShape::Square, vec![vec![b, o, b], vec![o, o, o], vec![b, o, b]])
    }

    #[test]
    fn counts_cells_dead_ends_and_junctions() {
        assert_eq!(
            maze_stats(&plus()),
            MazeStats {
                open: 5,
                dead_ends: 4,
                junctions: 1
            }
        );
        assert_eq!(maze_stats(&Maze::new(UnitShape::Square, 2, 2, BLOCK)), MazeStats::default());
    }

    #[test]
    fn a_star_goes_round_costly_ground_and_others_do_not() {
        let mut maze = Maze::new(UnitShape::Square, 3, 5, OPEN);
        let factory = NodeFactory::new(3, 5);
        let at = |r, c| factory.at(r, c).unwrap();
        for col in 1..4 {
            maze.set_terrain(0, col, Terrain::Water);
        }
        let run = |solver| {
            let options = SolveOptions {
                heuristic: dijkstra_heuristic,
                ..options(solver)
            };
            solve_report(&maze, at(0, 0), at(0, 4), &options)
        };
        let straight = run(SolverKind::Bfs);
        assert_eq!((straight.path.len(), straight.cost), (5, Some((31, 6))));
        let cheap = run(SolverKind::AStar);
        assert_eq!((cheap.path.len(), cheap.cost), (7, Some((6, 6))));
        assert_eq!(solve_report(&plus(), at(0, 1), at(1, 1), &options(SolverKind::Bfs)).cost, None);
    }

    #[test]
    fn every_solver_reports_its_route_and_work() {
        let mut maze = Maze::new(UnitShape::Square, 1, 8, OPEN);
        let factory = NodeFactory::new(1, 8);
        let (source, destination) = (factory.at(0, 0).unwrap(), factory.at(0, 5).unwrap());
        for &solver in SolverKind::value_variants() {
            let report = solve_report(&maze, source, destination, &options(solver));
            assert_eq!((report.path.len(), report.shortest), (6, 6), "{solver}");
            assert!((1..=8).contains(&report.visited), "{solver}: {}", report.visited);
        }
        assert_eq!(solve_report(&maze, source, destination, &options(SolverKind::Bfs)).visited, 6);

        maze[factory.at(0, 3).unwrap()] = BLOCK;
        for &solver in SolverKind::value_variants() {
            let report = solve_report(&maze, source, destination, &options(solver));
            assert!(report.path.is_empty() && report.shortest == 0, "{solver}");
        }
    }
}
