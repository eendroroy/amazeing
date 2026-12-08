//! Numbers that describe a maze and how a solver went about it.

use crate::engine::dispatch::{SolveOptions, solve_maze, solve_maze_heads};
use crate::geometry::cell_layout;
use crate::maze::heuristics::Heuristic;
use crate::maze::heuristics::dijkstra_heuristic;
use crate::maze::{Maze, Node, NodeFactory, OPEN, solver};
use std::collections::HashSet;
use std::f32::consts::{PI, TAU};
use std::time::Duration;
use web_time::Instant;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct MazeStats {
    pub(crate) open: usize,
    /// Open cells with one open neighbour.
    pub(crate) dead_ends: usize,
    /// Open cells with three or more open neighbours.
    pub(crate) junctions: usize,
    /// Independent loops: links between open neighbours beyond what a tree would need.
    pub(crate) loops: usize,
    /// Open cells with two open neighbours, and the runs they form.
    pub(crate) corridor_cells: usize,
    pub(crate) corridors: usize,
}

impl MazeStats {
    /// Average cells in a run of two-neighbour cells; zero without one.
    pub(crate) fn corridor_length(&self) -> f64 {
        ratio(self.corridor_cells, self.corridors)
    }
}

pub(crate) fn ratio(part: usize, whole: usize) -> f64 {
    if whole == 0 { 0.0 } else { part as f64 / whole as f64 }
}

/// How a route runs through its maze.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct RouteStats {
    pub(crate) cells: usize,
    /// Changes of direction of more than 30 degrees.
    pub(crate) turns: usize,
    /// Open neighbours of route cells that are not on the route.
    pub(crate) branches: usize,
}

pub(crate) fn route_stats(maze: &Maze, route: &[Node]) -> RouteStats {
    let (_, polygons) = cell_layout(maze.unit_shape, maze.rows(), maze.cols(), 1.0);
    let centre = |node: Node| {
        let corners = &polygons[node.row * maze.cols() + node.col];
        let sum = corners.iter().fold((0.0, 0.0), |sum, p| (sum.0 + p.0, sum.1 + p.1));
        (sum.0 / corners.len() as f32, sum.1 / corners.len() as f32)
    };
    let heading = |a: Node, b: Node| {
        let (a, b) = (centre(a), centre(b));
        (b.1 - a.1).atan2(b.0 - a.0)
    };
    let turns = route
        .windows(3)
        .filter(|w| {
            let change = (heading(w[1], w[2]) - heading(w[0], w[1])).abs();
            change.min(TAU - change) > PI / 6.0 + 0.01
        })
        .count();
    let on_route: HashSet<Node> = route.iter().copied().collect();
    let branches = route
        .iter()
        .flat_map(|node| node.neighbours_open_iter(maze, &maze.unit_shape))
        .filter(|next| !on_route.contains(next))
        .count();
    RouteStats {
        cells: route.len(),
        turns,
        branches,
    }
}

pub(crate) fn maze_stats(maze: &Maze) -> MazeStats {
    let factory = NodeFactory::new(maze.rows(), maze.cols());
    let open: Vec<Node> = (0..maze.rows())
        .flat_map(|row| (0..maze.cols()).map(move |col| (row, col)))
        .filter_map(|(row, col)| factory.at(row, col))
        .filter(|&node| maze[node] == OPEN)
        .collect();
    let degree = |node: Node| node.neighbours_open_iter(maze, &maze.unit_shape).count();
    let mut stats = MazeStats {
        open: open.len(),
        ..Default::default()
    };
    let mut links = 0;
    for &node in &open {
        let degree = degree(node);
        links += degree;
        match degree {
            1 => stats.dead_ends += 1,
            2 => stats.corridor_cells += 1,
            3.. => stats.junctions += 1,
            _ => {}
        }
    }
    let areas = count_groups(maze, &open, |_| true);
    stats.loops = (links / 2 + areas).saturating_sub(open.len());
    stats.corridors = count_groups(maze, &open, |node| degree(node) == 2);
    stats
}

/// Connected groups among the cells of `open` that `wanted` accepts.
fn count_groups(maze: &Maze, open: &[Node], wanted: impl Fn(Node) -> bool) -> usize {
    let mut seen = HashSet::new();
    let mut groups = 0;
    for &first in open {
        if !wanted(first) || !seen.insert(first) {
            continue;
        }
        groups += 1;
        let mut pending = vec![first];
        while let Some(node) = pending.pop() {
            for next in node.neighbours_open_iter(maze, &maze.unit_shape) {
                if wanted(next) && seen.insert(next) {
                    pending.push(next);
                }
            }
        }
    }
    groups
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
    /// Measures of that shortest route, whatever the solver found.
    pub(crate) solution: RouteStats,
    /// The same measures of the route the solver found.
    pub(crate) route: RouteStats,
    /// Route cost and cheapest cost, for mazes with terrain.
    pub(crate) cost: Option<(u32, u32)>,
    /// Time for one run without recording steps, preparing the heuristic included.
    pub(crate) elapsed: Duration,
    /// Time to make `landmarks` ready for the maze, part of `elapsed`. Other heuristics take next to nothing, or
    /// are kept between solves.
    pub(crate) prepared: Option<Duration>,
}

/// The cost of entering every cell of a route after its first.
fn route_cost(maze: &Maze, path: &[Node]) -> u32 {
    path.iter().skip(1).map(|&node| maze.cost(node)).sum()
}

/// Solves from `source` to `destination`, which must be open cells.
pub(crate) fn solve_report(maze: &Maze, source: Node, destination: Node, options: &SolveOptions) -> SolveReport {
    let landmarks = options.solver.row().heuristic && options.heuristic == Heuristic::Landmarks;
    let prepared = landmarks.then(|| {
        let started = Instant::now();
        std::hint::black_box(options.heuristic.estimate(maze));
        started.elapsed()
    });
    let started = Instant::now();
    let mut path = solve_maze(maze, source, destination, options);
    let elapsed = started.elapsed();
    if path.first() != Some(&source) || path.last() != Some(&destination) {
        path.clear();
    }
    let mut seen = HashSet::new();
    solve_maze_heads(maze, source, destination, options, &mut |node| {
        seen.insert(node);
    });
    let cost = maze.has_terrain().then(|| {
        let cheapest = solver::a_star(maze, source, destination, dijkstra_heuristic, &mut None);
        (route_cost(maze, &path), route_cost(maze, &cheapest))
    });
    let shortest = solver::bfs(maze, source, destination, &mut None);
    SolveReport {
        cost,
        route: route_stats(maze, &path),
        path,
        visited: seen.len(),
        shortest: shortest.len(),
        solution: route_stats(maze, &shortest),
        elapsed,
        prepared,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::DEFAULT_WEIGHT;
    use crate::engine::SolverKind;
    use crate::maze::{BLOCK, Terrain, UnitShape};
    use clap::ValueEnum;

    fn options(solver: SolverKind) -> SolveOptions {
        SolveOptions {
            solver,
            heuristic: crate::maze::heuristics::Heuristic::Manhattan,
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
                junctions: 1,
                ..Default::default()
            }
        );
        assert_eq!(maze_stats(&Maze::new(UnitShape::Square, 2, 2, BLOCK)), MazeStats::default());
    }

    #[test]
    fn measures_loops_corridors_and_routes() {
        // A ring with a two-cell tail.
        let (o, b) = (OPEN, BLOCK);
        let maze = Maze::from(UnitShape::Square, vec![vec![o, o, o, b, b], vec![o, b, o, b, b], vec![o, o, o, o, o]]);
        let stats = maze_stats(&maze);
        assert_eq!((stats.open, stats.loops, stats.junctions, stats.dead_ends), (10, 1, 1, 1));
        assert_eq!((stats.corridor_cells, stats.corridors), (8, 2));
        assert_eq!(stats.corridor_length(), 4.0);

        let factory = NodeFactory::new(3, 5);
        let at = |r, c| factory.at(r, c).unwrap();
        let route = [at(0, 0), at(0, 1), at(0, 2), at(1, 2), at(2, 2), at(2, 3), at(2, 4)];
        assert_eq!(
            route_stats(&maze, &route),
            RouteStats {
                cells: 7,
                turns: 2,
                branches: 2
            }
        );
        assert_eq!(route_stats(&maze, &[]), RouteStats::default());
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
                heuristic: crate::maze::heuristics::Heuristic::Dijkstra,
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
