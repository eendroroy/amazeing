//! Averages over many seeded mazes, to compare generators and solvers.

use crate::engine::blank::{blank_maze, middle_cell};
use crate::engine::dispatch::{GenerateOptions, SolveOptions, generate_maze};
use crate::engine::procedure::{GeneratorKind, SolverKind};
use crate::engine::stats::{maze_stats, ratio, solve_report};
use crate::maze::node::WeightDirection;
use crate::maze::{Maze, Node, NodeFactory, NodeHeuFn, OPEN, UnitShape};

pub(crate) struct CompareOptions {
    pub(crate) shape: UnitShape,
    pub(crate) rows: usize,
    pub(crate) cols: usize,
    pub(crate) generators: Vec<GeneratorKind>,
    /// Solvers to try on every maze; none for a table of mazes only.
    pub(crate) solvers: Vec<SolverKind>,
    pub(crate) seeds: u32,
    pub(crate) first_seed: u32,
    pub(crate) heuristic: NodeHeuFn,
}

/// Column names and rows of text.
#[derive(Debug, PartialEq)]
pub(crate) struct Table {
    pub(crate) header: Vec<&'static str>,
    pub(crate) rows: Vec<Vec<String>>,
}

impl Table {
    pub(crate) fn to_csv(&self) -> String {
        let header = std::iter::once(self.header.join(","));
        let lines = header.chain(self.rows.iter().map(|row| row.join(",")));
        lines.map(|line| line + "\n").collect()
    }

    pub(crate) fn to_text(&self) -> String {
        let widths: Vec<usize> = (0..self.header.len())
            .map(|i| {
                let cells = self.rows.iter().map(|row| row[i].len());
                cells.chain([self.header[i].len()]).max().unwrap_or(0)
            })
            .collect();
        let line = |cells: Vec<&str>| {
            let padded: Vec<String> = cells
                .iter()
                .zip(&widths)
                .map(|(cell, &width)| format!("{cell:<width$}"))
                .collect();
            padded.join("  ").trim_end().to_owned() + "\n"
        };
        let mut text = line(self.header.clone());
        for row in &self.rows {
            text.push_str(&line(row.iter().map(String::as_str).collect()));
        }
        text
    }
}

/// The first and last open cells, row by row.
fn ends(maze: &Maze) -> Option<(Node, Node)> {
    let factory = NodeFactory::new(maze.rows(), maze.cols());
    let mut open = (0..maze.rows() * maze.cols())
        .filter_map(|i| factory.at(i / maze.cols(), i % maze.cols()))
        .filter(|&node| maze[node] == OPEN);
    let first = open.next()?;
    Some((first, open.next_back().unwrap_or(first)))
}

fn build(options: &CompareOptions, generator: GeneratorKind, seed: u32) -> Result<Maze, String> {
    let mut maze = blank_maze(options.shape, options.rows, options.cols, 1.0);
    if let Some(reason) = generator.refusal(&maze, 1) {
        return Err(format!("{generator} {reason}"));
    }
    let source = middle_cell(&maze).ok_or("the grid is too small to hold a maze")?;
    let destination = ends(&{
        let mut all = maze.clone();
        all.data
            .iter_mut()
            .flatten()
            .filter(|cell| **cell == 0)
            .for_each(|cell| *cell = OPEN);
        all
    })
    .map(|(_, last)| last);
    let settings = GenerateOptions {
        generator,
        heuristic: options.heuristic,
        jumble_factor: 2,
        weight_direction: WeightDirection::Backward,
        max_extra_cycles: 0,
        braid: 0,
        sparse: 0,
        terrain: 0,
        mix: 50,
        seed,
        routes: Default::default(),
    };
    generate_maze(&mut maze, &[source], destination, &settings);
    Ok(maze)
}

/// One row per generator, or per generator and solver, averaged over the seeds.
pub(crate) fn compare(options: &CompareOptions) -> Result<Table, String> {
    let solving = !options.solvers.is_empty();
    let header = if solving {
        vec!["generator", "solver", "found %", "path/shortest", "visited %"]
    } else {
        vec![
            "generator",
            "open",
            "dead ends %",
            "junctions %",
            "loops",
            "corridor",
            "solution",
            "solution %",
            "turns",
            "branches",
        ]
    };
    let mut rows = vec![];
    let count = f64::from(options.seeds.max(1));
    for &generator in &options.generators {
        let mazes: Vec<Maze> = (0..options.seeds.max(1))
            .map(|i| build(options, generator, options.first_seed.wrapping_add(i)))
            .collect::<Result<_, _>>()?;
        if !solving {
            let mut totals = [0.0; 9];
            for maze in &mazes {
                let stats = maze_stats(maze);
                let solution = ends(maze)
                    .map(|(from, to)| solve_report(maze, from, to, &solve_options(options, SolverKind::Bfs)).solution)
                    .unwrap_or_default();
                let values = [
                    stats.open as f64,
                    100.0 * ratio(stats.dead_ends, stats.open),
                    100.0 * ratio(stats.junctions, stats.open),
                    stats.loops as f64,
                    stats.corridor_length(),
                    solution.cells as f64,
                    100.0 * ratio(solution.cells, stats.open),
                    solution.turns as f64,
                    solution.branches as f64,
                ];
                totals.iter_mut().zip(values).for_each(|(total, value)| *total += value);
            }
            let mut row = vec![generator.to_string()];
            row.extend(totals.iter().map(|total| format!("{:.1}", total / count)));
            rows.push(row);
            continue;
        }
        for &solver in &options.solvers {
            let (mut found, mut length, mut visited) = (0, 0.0, 0.0);
            for maze in &mazes {
                let Some((from, to)) = ends(maze) else { continue };
                let report = solve_report(maze, from, to, &solve_options(options, solver));
                visited += 100.0 * ratio(report.visited, maze_stats(maze).open);
                if !report.path.is_empty() {
                    found += 1;
                    length += ratio(report.path.len(), report.shortest);
                }
            }
            rows.push(vec![
                generator.to_string(),
                solver.to_string(),
                format!("{:.1}", 100.0 * f64::from(found) / count),
                format!("{:.2}", if found == 0 { 0.0 } else { length / f64::from(found) }),
                format!("{:.1}", visited / count),
            ]);
        }
    }
    Ok(Table { header, rows })
}

fn solve_options(options: &CompareOptions, solver: SolverKind) -> SolveOptions {
    SolveOptions {
        solver,
        heuristic: options.heuristic,
        weight: crate::engine::dispatch::DEFAULT_WEIGHT,
        all_paths: false,
        max_paths: 0,
        heatmap: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maze::heuristics::dijkstra_heuristic;

    fn options(solvers: Vec<SolverKind>) -> CompareOptions {
        CompareOptions {
            shape: UnitShape::Square,
            rows: 15,
            cols: 15,
            generators: vec![GeneratorKind::Dfs, GeneratorKind::AStar],
            solvers,
            seeds: 3,
            first_seed: 7,
            heuristic: dijkstra_heuristic,
        }
    }

    #[test]
    fn reports_repeat_for_the_same_seeds() {
        let mazes = compare(&options(vec![])).unwrap();
        assert_eq!(mazes, compare(&options(vec![])).unwrap());
        assert_eq!(mazes.rows.len(), 2);
        assert!(mazes.rows.iter().all(|row| row.len() == mazes.header.len()));
        assert_eq!(mazes.to_csv().lines().count(), 3);
        assert_eq!(mazes.to_text().lines().count(), 3);

        let solvers = compare(&options(vec![SolverKind::Bfs, SolverKind::Dfs])).unwrap();
        assert_eq!(solvers.rows.len(), 4);
        assert_eq!(&solvers.rows[0][..4], ["dfs", "bfs", "100.0", "1.00"]);
    }

    #[test]
    fn a_generator_that_cannot_use_the_shape_is_reported() {
        let mut options = options(vec![]);
        options.shape = UnitShape::Hexagon;
        options.generators = vec![GeneratorKind::Sidewinder];
        assert!(compare(&options).unwrap_err().contains("sidewinder"));
    }
}
