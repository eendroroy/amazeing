use crate::app::common::exit_with;
use crate::cli::GenerateArgs;
use crate::engine::{GenerateOptions, TRIES, generate_maze, middle_cell, seek, wrapped_blank};
use crate::file::dump_maze_to_file;
use crate::maze::Random;
use crate::maze::heuristics::Heuristic;
use crate::maze::node::WeightDirection;

pub(super) fn run(args: GenerateArgs) {
    let seed = args.seed.unwrap_or_else(Random::fresh_seed);
    let mut maze = wrapped_blank(args.shape, args.rows as usize, args.cols as usize, args.wrap, 1.0)
        .unwrap_or_else(|refusal| exit_with(&format!("--wrap {}: {refusal}", args.wrap)));
    let Some(source) = middle_cell(&maze) else {
        exit_with("the grid is too small to hold a maze");
    };
    if args.generator.needs_destination() {
        exit_with(&format!("--generator {} needs a goal; use `amazeing build`", args.generator));
    }
    if let Some(reason) = args.generator.refusal(&maze, 1) {
        exit_with(&format!("--generator {} {reason}", args.generator));
    }
    if args.weave > 0
        && let Some(reason) = crate::maze::weave::refusal(&maze)
    {
        exit_with(&format!("--weave: {reason}"));
    }
    let options = GenerateOptions {
        generator: args.generator,
        heuristic: Heuristic::Dijkstra,
        jumble_factor: 2,
        weight_direction: WeightDirection::Backward,
        max_extra_cycles: 0,
        braid: 0,
        sparse: 0,
        weave: args.weave,
        terrain: 0,
        mix: 50,
        seed,
        routes: Default::default(),
    };
    let mut rated = None;
    let options = match args.difficulty {
        Some(level) => {
            let Some(sought) = seek(&maze, &[source], None, &options, level, TRIES) else {
                exit_with("the maze has no goal to rate");
            };
            if !sought.hit {
                eprintln!("note: no {level} maze in {TRIES} seeds; kept the closest");
            }
            rated = Some(sought.difficulty);
            GenerateOptions { seed: sought.seed, ..options }
        }
        None => options,
    };
    for note in generate_maze(&mut maze, &[source], None, &options).notes {
        eprintln!("{note}");
    }
    if let Err(error) = dump_maze_to_file(&args.output, &maze) {
        exit_with(&format!("could not write '{}': {error}", args.output.display()));
    }
    println!("seed {}", options.seed);
    if let Some(difficulty) = rated {
        println!("difficulty {difficulty}");
    }
}
