use crate::app::common::{exit_with, note, quiet};
use crate::app::sheet::{Entry, Layout, sheets};
use crate::cli::GenerateArgs;
use crate::engine::{
    DEFAULT_WEIGHT, GenerateOptions, SolveOptions, SolverKind, TRIES, farthest_from, generate_maze, middle_cell, seek,
    solve_maze, stacked_blank,
};
use crate::file::{dump_maze_to_file, write_atomically};
use crate::gui::maze_code::printed;
use crate::maze::Random;
use crate::maze::heuristics::Heuristic;
use crate::maze::node::WeightDirection;
use crate::maze::{Maze, Node};

pub(super) fn run(args: GenerateArgs) {
    let pdf = args
        .output
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("pdf"));
    if !pdf {
        if args.count > 1 {
            exit_with("--count makes a printable sheet; give a .pdf --output");
        }
        if let Some(option) = Layout::misplaced(&args.sheet) {
            exit_with(&format!("{option} lays out a printable sheet; give a .pdf --output"));
        }
    }
    let seed = args.seed.unwrap_or_else(Random::fresh_seed);
    let floors = usize::from(args.floors);
    if let Some(refusal) = crate::maze::floors::refusal(args.shape, args.wrap, floors) {
        exit_with(&format!("--floors {floors}: {refusal}"));
    }
    let outline = crate::cli::outline_of(args.outline, &args.text);
    let blank = match &outline {
        Some(_) if args.wrap != crate::maze::Wrap::None || floors > 1 => {
            exit_with("--outline and --text cut a flat grid of one floor; leave out --wrap and --floors")
        }
        Some(outline) => {
            let (rows, cols) = (args.rows as usize, args.cols as usize);
            let (blank, dropped) = crate::engine::outline::outlined_blank(args.shape, rows, cols, outline)
                .unwrap_or_else(|refusal| exit_with(&format!("the outline: {refusal}")));
            if dropped > 0 {
                note(&format!("note: left out {dropped} unconnected part(s) of the outline"));
            }
            blank
        }
        None => stacked_blank(args.shape, args.rows as usize, args.cols as usize, args.wrap, floors, 1.0)
            .unwrap_or_else(|refusal| exit_with(&format!("--wrap {}: {refusal}", args.wrap))),
    };
    let Some(source) = middle_cell(&blank) else {
        exit_with("the grid is too small to hold a maze");
    };
    if args.generator.needs_destination() {
        exit_with(&format!("--generator {} needs a goal; use `amazeing build`", args.generator));
    }
    if let Some(reason) = args.generator.refusal(&blank, 1) {
        exit_with(&format!("--generator {} {reason}", args.generator));
    }
    if args.weave > 0
        && let Some(reason) = crate::maze::weave::refusal(&blank)
    {
        exit_with(&format!("--weave: {reason}"));
    }
    if pdf {
        sheet(&args, &blank, source, seed);
        return;
    }
    let mut maze = blank;
    let options = GenerateOptions {
        generator: args.generator,
        heuristic: Heuristic::Dijkstra,
        jumble_factor: 2,
        weight_direction: WeightDirection::Backward,
        max_extra_cycles: 0,
        braid: 0,
        sparse: 0,
        weave: args.weave,
        stairs: args.stairs,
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
                note(&format!("note: no {level} maze in {TRIES} seeds; kept the closest"));
            }
            rated = Some(sought.difficulty);
            GenerateOptions { seed: sought.seed, ..options }
        }
        None => options,
    };
    for text in generate_maze(&mut maze, &[source], None, &options).notes {
        note(&text);
    }
    if let Err(error) = dump_maze_to_file(&args.output, &maze) {
        exit_with(&format!("could not write '{}': {error}", args.output.display()));
    }
    if !quiet() {
        println!("seed {}", options.seed);
        if let Some(difficulty) = rated {
            println!("difficulty {difficulty}");
        }
    }
}

/// Makes `--count` mazes, one seed each from `seed` on, as the window makes the maze code printed
/// under each, and writes them as a printable sheet.
fn sheet(args: &GenerateArgs, blank: &Maze, source: Node, seed: u32) {
    let size = (args.rows as usize, args.cols as usize);
    let start = (source.row, source.col);
    let outline = crate::cli::outline_of(args.outline, &args.text);
    let made = |seed: u32| {
        let (shape, generator) = (args.shape, args.generator);
        printed(shape, size, generator, seed, args.wrap, args.weave, outline.clone(), start)
    };
    let mut entries = vec![];
    for number in 0..args.count {
        let mut seed = seed.wrapping_add(number);
        if let Some(level) = args.difficulty {
            let (_, options) = made(seed);
            if let Some(sought) = seek(blank, &[source], None, &options, level, TRIES) {
                if !sought.hit {
                    note(&format!("note: seed {seed}: no {level} maze in {TRIES} seeds; kept the closest"));
                }
                seed = sought.seed;
            }
        }
        let (code, options) = made(seed);
        let mut maze = blank.clone();
        let outcome = generate_maze(&mut maze, &[source], None, &options);
        outcome.notes.iter().for_each(|text| note(&format!("seed {seed}: {text}")));
        let goal = outcome.goal.or_else(|| farthest_from(&maze, source));
        let route = goal
            .map(|goal| solve_maze(&maze, source, goal, &route_options()))
            .unwrap_or_default();
        if !quiet() {
            println!("seed {seed}");
        }
        entries.push(Entry {
            caption: format!("{} {}x{} {}, seed {seed}", args.shape, args.rows, args.cols, args.generator),
            ends: goal.map(|goal| (source, goal)),
            route,
            code: Some(code),
            maze,
        });
    }
    let bytes = sheets(&entries, Layout::of(&args.sheet));
    if let Err(error) = write_atomically(&args.output, |temporary| std::fs::write(temporary, &bytes)) {
        exit_with(&format!("could not write '{}': {error}", args.output.display()));
    }
}

fn route_options() -> SolveOptions {
    SolveOptions {
        solver: SolverKind::Bfs,
        heuristic: Heuristic::Dijkstra,
        weight: DEFAULT_WEIGHT,
        all_paths: false,
        max_paths: 0,
        heatmap: None,
        show_landmarks: false,
    }
}
