//! Tests of `dispatch`: running every generator and solver through the engine.

use super::*;
use crate::maze::fillers;
use crate::maze::steps::Step;
use crate::maze::{BLOCK, NodeFactory, UnitShape};
use clap::ValueEnum;

mod generating;
mod properties;
mod runs;
mod seeds;
mod solving;
mod stacking;
mod symmetry;
mod symmetry_shapes;
mod weaving;
mod wrapping;

fn solve_options(solver: SolverKind) -> SolveOptions {
    SolveOptions { solver, ..Default::default() }
}

fn generate_options(generator: GeneratorKind) -> GenerateOptions {
    GenerateOptions {
        generator,
        ..Default::default()
    }
}

/// A maze for each shape, with loops, some cells open in clusters and ends far apart.
fn looped(shape: UnitShape, seed: u32, size: usize) -> (Maze, Node, Node) {
    let factory = NodeFactory::new(size, size);
    let source = factory.at(size / 2, size / 2).unwrap();
    let mut maze = Maze::new(shape, size, size, BLOCK);
    let options = GenerateOptions {
        seed,
        braid: 60,
        max_extra_cycles: 4,
        ..generate_options(GeneratorKind::Dfs)
    };
    generate_maze(&mut maze, &[source], None, &options);
    let destination = (0..size * size)
        .rev()
        .filter_map(|i| factory.at(i / size, i % size))
        .find(|&node| maze[node] == OPEN)
        .unwrap();
    (maze, source, destination)
}

fn assert_route(maze: &Maze, path: &[Node], source: Node, destination: Node, case: &str) {
    assert_eq!((path.first(), path.last()), (Some(&source), Some(&destination)), "{case}");
    for step in path.windows(2) {
        assert!(step[0].neighbours_open_iter(maze, &maze.unit_shape).any(|n| n == step[1]), "{case}");
    }
    let distinct: std::collections::HashSet<_> = path.iter().collect();
    assert_eq!(distinct.len(), path.len(), "{case}: a cell is repeated");
}
