use crate::app::common::{exit_with, misplaced_sheet_option, note, quiet, sheet_layout};
use crate::cli::{GenerateArgs, GridArgs};
use crate::engine::{GenerateOptions, TRIES, generate_maze, middle_cell, seek, stacked_blank};
use crate::file::{dump_maze_to_file, write_atomically};
use crate::gui::maze_code::printed;
use crate::maze::Random;
use crate::maze::heuristics::Heuristic;
use crate::maze::node::WeightDirection;
use crate::maze::{Maze, Node};
use crate::sheet::{Set, sheets};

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

pub(crate) fn run(args: &GenerateArgs) {
    let pdf = args
        .output
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("pdf"));
    if !pdf {
        if args.count > 1 {
            exit_with("--count makes a printable sheet; give a .pdf --output");
        }
        if let Some(option) = misplaced_sheet_option(&args.sheet) {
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
    let (shape, generator) = (args.grid.shape, args.generator);
    let (wrap, weave, symmetry) = (args.grid.wrap, args.grid.weave, args.grid.symmetry);
    let set = Set {
        blank: blank.clone(),
        size,
        starts: vec![source],
        goal: None,
        level: args.difficulty,
        recipe: Box::new(move |seed| {
            let (code, options) = printed(shape, size, generator, seed, wrap, weave, outline.clone(), symmetry, start);
            (Some(code), options)
        }),
    };
    let mut entries = vec![];
    for number in 0..args.count {
        let first = seed.wrapping_add(number);
        let made = set.make(first);
        if let Some(level) = args.difficulty.filter(|_| made.missed) {
            note(&format!("note: seed {first}: no {level} maze in {TRIES} seeds; kept the closest"));
        }
        let seed = made.seed;
        made.notes.iter().for_each(|text| note(&format!("seed {seed}: {text}")));
        if !quiet() {
            println!("seed {seed}");
        }
        entries.push(made.entry);
    }
    let bytes = sheets(&entries, sheet_layout(&args.sheet));
    if let Err(error) = write_atomically(&args.output, |temporary| std::fs::write(temporary, &bytes)) {
        exit_with(&format!("could not write '{}': {error}", args.output.display()));
    }
}
