use crate::app::common::{exit_with, note, quiet};
use crate::app::sheet::{Entry, Layout, sheets};
use crate::cli::{GenerateArgs, GridArgs};
use crate::engine::{
    GenerateOptions, SolveOptions, SolverKind, TRIES, farthest_from, generate_maze, middle_cell, seek, solve_maze,
    stacked_blank,
};
use crate::file::{dump_maze_to_file, write_atomically};
use crate::gui::maze_code::printed;
use crate::maze::Random;
use crate::maze::heuristics::Heuristic;
use crate::maze::node::WeightDirection;
use crate::maze::{Maze, Node};

impl GridArgs {
    /// The blank grid these flags ask for, or why there is none.
    fn blank(&self) -> Result<Maze, String> {
        let floors = usize::from(self.floors);
        if let Some(refusal) = crate::maze::floors::refusal(self.shape, self.wrap, floors) {
            return Err(format!("--floors {floors}: {refusal}"));
        }
        let (rows, cols) = (self.rows as usize, self.cols as usize);
        match crate::cli::outline_of(self.outline, &self.text) {
            Some(_) if self.wrap != crate::maze::Wrap::None || floors > 1 => {
                Err("--outline and --text cut a flat grid of one floor; leave out --wrap and --floors".to_owned())
            }
            Some(outline) => {
                let (blank, dropped) = crate::engine::outline::outlined_blank(self.shape, rows, cols, &outline)
                    .map_err(|refusal| format!("the outline: {refusal}"))?;
                if dropped > 0 {
                    note(&format!("note: left out {dropped} unconnected part(s) of the outline"));
                }
                Ok(blank)
            }
            None => stacked_blank(self.shape, rows, cols, self.wrap, floors, 1.0)
                .map_err(|refusal| format!("--wrap {}: {refusal}", self.wrap)),
        }
    }
}

pub(super) fn run(args: &GenerateArgs) {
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
    let mut blank = args.grid.blank().unwrap_or_else(|refusal| exit_with(&refusal));
    let symmetry = args.grid.symmetry;
    symmetry.trim(&mut blank);
    let Some(source) = symmetry.start_cell(&blank).or_else(|| middle_cell(&blank)) else {
        exit_with("the grid is too small to hold a maze");
    };
    if args.generator.needs_destination() {
        exit_with(&format!("--generator {} needs a goal; use `amazeing build`", args.generator));
    }
    if let Some(reason) = args.generator.refusal(&blank, 1) {
        exit_with(&format!("--generator {} {reason}", args.generator));
    }
    if args.grid.weave > 0
        && let Some(reason) = crate::maze::weave::refusal(&blank)
    {
        exit_with(&format!("--weave: {reason}"));
    }
    let asked = GenerateOptions {
        generator: args.generator,
        weave: args.grid.weave,
        symmetry,
        ..Default::default()
    };
    if let Some(refusal) = asked.symmetry_refusal(&blank, &[source], None) {
        exit_with(&format!("--symmetry {symmetry}: {refusal}"));
    }
    if pdf {
        sheet(args, &blank, source, seed);
        return;
    }
    let mut maze = blank;
    let options = GenerateOptions {
        heuristic: Heuristic::Dijkstra,
        jumble_factor: 2,
        weight_direction: WeightDirection::Backward,
        stairs: args.grid.stairs,
        seed,
        ..asked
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
    let size = (args.grid.rows as usize, args.grid.cols as usize);
    let start = (source.row, source.col);
    let outline = crate::cli::outline_of(args.grid.outline, &args.grid.text);
    let made = |seed: u32| {
        let (shape, generator) = (args.grid.shape, args.generator);
        let (wrap, weave, symmetry) = (args.grid.wrap, args.grid.weave, args.grid.symmetry);
        printed(shape, size, generator, seed, wrap, weave, outline.clone(), symmetry, start)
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
            caption: format!(
                "{} {}x{} {}, seed {seed}",
                args.grid.shape, args.grid.rows, args.grid.cols, args.generator
            ),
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
        ..Default::default()
    }
}
