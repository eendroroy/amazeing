use crate::app::common::exit_with;
use crate::cli::GenerateArgs;
use crate::engine::{GenerateOptions, blank_maze, generate_maze, middle_cell};
use crate::file::dump_maze_to_file;
use crate::maze::Random;
use crate::maze::heuristics::dijkstra_heuristic;
use crate::maze::node::WeightDirection;

pub(super) fn run(args: GenerateArgs) {
    let seed = args.seed.unwrap_or_else(Random::fresh_seed);
    let mut maze = blank_maze(args.shape, args.rows as usize, args.cols as usize, 1.0);
    let Some(source) = middle_cell(&maze) else {
        exit_with("the grid is too small to hold a maze");
    };
    if args.generator.needs_destination() {
        exit_with(&format!("--generator {} needs a goal; use `amazeing build`", args.generator));
    }
    if let Some(reason) = args.generator.refusal(&maze, 1) {
        exit_with(&format!("--generator {} {reason}", args.generator));
    }
    let options = GenerateOptions {
        generator: args.generator,
        heuristic: dijkstra_heuristic,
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
    for note in generate_maze(&mut maze, &[source], None, &options).notes {
        eprintln!("{note}");
    }
    if let Err(error) = dump_maze_to_file(&args.output, &maze) {
        exit_with(&format!("could not write '{}': {error}", args.output.display()));
    }
    println!("seed {seed}");
}
