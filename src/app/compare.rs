use crate::app::common::exit_with;
use crate::cli::CompareArgs;
use crate::engine::{CompareOptions, GeneratorKind, blank_maze, compare};
use clap::ValueEnum;

pub(super) fn run(args: CompareArgs) {
    let (rows, cols) = (args.rows as usize, args.cols as usize);
    let mut generators = args.generator;
    if generators.is_empty() {
        let blank = blank_maze(args.shape, rows, cols, 1.0);
        let suits = |generator: &GeneratorKind| generator.refusal(&blank, 1).is_none();
        generators = GeneratorKind::value_variants().iter().copied().filter(suits).collect();
    }
    let options = CompareOptions {
        shape: args.shape,
        rows,
        cols,
        generators,
        solvers: args.solver,
        seeds: args.seeds,
        first_seed: args.first_seed,
        heuristic: args.heuristic.heuristic(),
    };
    let table = compare(&options).unwrap_or_else(|error| exit_with(&error));
    print!("{}", if args.csv { table.to_csv() } else { table.to_text() });
}
