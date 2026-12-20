//! `amazeing shape-preview`: a preview of a cell shape as SVG, for `docs/shapes.md`.
//!
//! Each preview is a 10 by 10 maze in the shape, made by depth-first search from a fixed seed, with the
//! route between its two farthest ends drawn in, in the chosen theme (`--colors`), else the default one.

use super::common::{exit_with, load_scheme};
use crate::cli::{AmazeingArgs, ColorScheme, ShapePreviewArgs};
use crate::engine::{
    DEFAULT_WEIGHT, GenerateOptions, GeneratorKind, SolveOptions, SolverKind, farthest_from, generate_maze,
    middle_cell, solve_maze, stacked_blank,
};
use crate::file::write_atomically;
use crate::maze::heuristics::Heuristic;
use crate::maze::node::WeightDirection;
use crate::maze::{UnitShape, Wrap};
use crate::svg::{Look, to_svg};
use std::path::{Path, PathBuf};

/// Where previews go unless told otherwise.
const OUT: &str = "docs/shapes";
/// Rows and columns of every preview, and the seed that makes it, so the pictures repeat.
const SIDE: usize = 10;
const SEED: u32 = 7;

/// Writes the preview of `SHAPE`, or of every shape, and prints each path written.
pub(super) fn run(global: &AmazeingArgs, args: ShapePreviewArgs) {
    let scheme = load_scheme(global.colors.as_deref()).unwrap_or_default();
    let previews: Vec<(UnitShape, PathBuf)> = match args.shape {
        Some(shape) => {
            let name = format!("{}.svg", shape.as_str());
            let out = match (&args.output, args.here) {
                (_, true) => PathBuf::from(name),
                (Some(path), false) => path.clone(),
                (None, false) => Path::new(OUT).join(name),
            };
            vec![(shape, out)]
        }
        None => {
            let folder = match (&args.output, args.here) {
                (_, true) => PathBuf::from("."),
                (Some(path), false) => path.clone(),
                (None, false) => PathBuf::from(OUT),
            };
            UnitShape::ALL
                .iter()
                .map(|&shape| (shape, folder.join(format!("{}.svg", shape.as_str()))))
                .collect()
        }
    };
    for (shape, out) in previews {
        if let Some(folder) = out.parent().filter(|folder| !folder.as_os_str().is_empty()) {
            std::fs::create_dir_all(folder)
                .unwrap_or_else(|error| exit_with(&format!("could not make folder '{}': {error}", folder.display())));
        }
        let svg = draw(shape, &scheme);
        write_atomically(&out, |temporary| std::fs::write(temporary, &svg))
            .unwrap_or_else(|error| exit_with(&format!("could not write '{}': {error}", out.display())));
        println!("{}", out.display());
    }
}

/// The preview of `shape`: its maze, with the route between its farthest ends.
fn draw(shape: UnitShape, scheme: &ColorScheme) -> String {
    let mut maze = stacked_blank(shape, SIDE, SIDE, Wrap::None, 1, 1.0)
        .unwrap_or_else(|refusal| exit_with(&format!("{shape}: {refusal}")));
    let Some(source) = middle_cell(&maze) else {
        exit_with(&format!("{shape}: the grid is too small to hold a maze"));
    };
    let options = GenerateOptions {
        generator: GeneratorKind::Dfs,
        heuristic: Heuristic::Dijkstra,
        jumble_factor: 2,
        weight_direction: WeightDirection::Backward,
        max_extra_cycles: 0,
        braid: 0,
        sparse: 0,
        weave: 0,
        stairs: 1,
        terrain: 0,
        mix: 50,
        seed: SEED,
        routes: Default::default(),
    };
    generate_maze(&mut maze, &[source], None, &options);
    let route = farthest_from(&maze, source)
        .and_then(|start| farthest_from(&maze, start).map(|goal| (start, goal)))
        .map(|(start, goal)| solve_maze(&maze, start, goal, &solve_options()))
        .unwrap_or_default();
    let look = Look {
        zoom: 1.0,
        perimeter: false,
        seam_marks: false,
        thin_walls: false,
        walls_only: false,
        wall_width: 3.0,
    };
    to_svg(&maze, scheme, look, &route, &vec![])
}

fn solve_options() -> SolveOptions {
    SolveOptions {
        solver: SolverKind::Bfs,
        heuristic: Heuristic::Auto,
        weight: DEFAULT_WEIGHT,
        all_paths: false,
        max_paths: 0,
        heatmap: None,
        show_landmarks: false,
    }
}
