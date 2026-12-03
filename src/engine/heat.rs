//! A value per cell for colouring how a solve went.

use crate::engine::dispatch::{SolveOptions, solve_maze_stream};
use crate::engine::stats::frontier;
use crate::maze::helper::frontier_only;
use crate::maze::{Maze, Node};
use clap::ValueEnum;
use std::collections::{HashSet, VecDeque};

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub(crate) enum HeatKind {
    /// The order in which the solver reached cells.
    Order,
    /// Steps from the source, whatever the solver.
    Distance,
}

/// Cells with a level from 0 (first, or nearest) to 255 (last, or farthest).
pub(crate) type Heat = Vec<(Node, u8)>;

fn scaled(values: Vec<(Node, usize)>) -> Heat {
    let top = values.iter().map(|&(_, value)| value).max().unwrap_or(0).max(1);
    values
        .into_iter()
        .map(|(node, value)| (node, (value * 255 / top) as u8))
        .collect()
}

/// `source` and `destination` must be open cells.
pub(crate) fn heat(maze: &Maze, source: Node, destination: Node, options: &SolveOptions, kind: HeatKind) -> Heat {
    let mut seen = HashSet::new();
    let mut values = vec![];
    match kind {
        HeatKind::Order => frontier_only(|| {
            solve_maze_stream(maze, source, destination, options, &mut |step| {
                if let Some(node) = frontier(&step).filter(|&node| seen.insert(node)) {
                    values.push((node, values.len()));
                }
            });
        }),
        HeatKind::Distance => {
            let mut queue = VecDeque::from([(source, 0)]);
            seen.insert(source);
            while let Some((node, distance)) = queue.pop_front() {
                values.push((node, distance));
                for next in node.neighbours_open_iter(maze, &maze.unit_shape) {
                    if seen.insert(next) {
                        queue.push_back((next, distance + 1));
                    }
                }
            }
        }
    }
    scaled(values)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::SolverKind;
    use crate::maze::heuristics::manhattan_heuristic;
    use crate::maze::{BLOCK, NodeFactory, OPEN, UnitShape};

    #[test]
    fn levels_run_from_the_source_outwards() {
        let mut maze = Maze::new(UnitShape::Square, 1, 5, OPEN);
        let f = NodeFactory::new(1, 5);
        let at = |c| f.at(0, c).unwrap();
        maze[at(4)] = BLOCK;
        let options = SolveOptions {
            solver: SolverKind::Bfs,
            heuristic: manhattan_heuristic,
            all_paths: false,
            max_paths: 0,
            heatmap: None,
        };
        for kind in [HeatKind::Order, HeatKind::Distance] {
            let levels = heat(&maze, at(0), at(3), &options, kind);
            assert_eq!(levels, [(at(0), 0), (at(1), 85), (at(2), 170), (at(3), 255)], "{kind:?}");
        }
        assert_eq!(heat(&maze, at(1), at(1), &options, HeatKind::Order), [(at(1), 0)]);
    }
}
