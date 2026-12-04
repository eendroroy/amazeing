use crate::animation::{Style, generation_gif};
use crate::app::common::{exit_with, load_scheme};
use crate::cli::{AmazeingArgs, GenerateArgs, SolveCoordinate};
use crate::engine::{GenerateOptions, apply_mask, blank_maze, generate_maze, load_mask};
use crate::file::dump_maze_to_file;
use crate::maze::{BLOCK, Maze, Node, NodeFactory, Random};

pub(super) fn run(global: &AmazeingArgs, args: GenerateArgs) {
    let seed = args.seed.unwrap_or_else(Random::fresh_seed);
    let scheme = load_scheme(global.colors.as_deref()).unwrap_or_default();
    let style = Style {
        scheme: &scheme,
        zoom: args.zoom,
        perimeter: global.show_perimeter,
        frames: args.frames as usize,
    };
    let maze = build(&args, seed, &style).unwrap_or_else(|error| exit_with(&error));
    if let Err(error) = dump_maze_to_file(&args.output, &maze) {
        exit_with(&format!("could not write '{}': {error}", args.output.display()));
    }
    println!("seed {seed}");
}

/// The blank cell closest to the middle of the grid.
fn middle(maze: &Maze) -> Option<Node> {
    let (row, col) = (maze.rows() / 2, maze.cols() / 2);
    (0..maze.rows())
        .flat_map(|r| (0..maze.cols()).map(move |c| (r, c)))
        .filter(|&(r, c)| maze.data[r][c] == BLOCK)
        .min_by_key(|&(r, c)| r.abs_diff(row).pow(2) + c.abs_diff(col).pow(2))
        .and_then(|(r, c)| NodeFactory::new(maze.rows(), maze.cols()).at(r, c))
}

/// A cell of the blank grid named on the command line.
fn pick(maze: &Maze, at: SolveCoordinate, flag: &str) -> Result<Node, String> {
    NodeFactory::new(maze.rows(), maze.cols())
        .at(at.row, at.col)
        .filter(|&node| maze[node] == BLOCK)
        .ok_or_else(|| {
            let (rows, cols) = (maze.rows(), maze.cols());
            format!("{flag} {},{} is not a cell of the {rows}x{cols} grid", at.row, at.col)
        })
}

fn build(args: &GenerateArgs, seed: u32, style: &Style) -> Result<Maze, String> {
    let mut maze = blank_maze(args.shape, args.rows as usize, args.cols as usize, 1.0);
    if let Some(path) = &args.mask {
        let dropped = apply_mask(&mut maze, &load_mask(path)?)?;
        if dropped > 0 {
            eprintln!("Left out {dropped} part(s) of the mask not connected to the largest one.");
        }
    }
    let mut sources = args
        .source
        .iter()
        .map(|&at| pick(&maze, at, "--source"))
        .collect::<Result<Vec<_>, _>>()?;
    if sources.is_empty() {
        sources.push(middle(&maze).ok_or("the grid is too small to hold a maze")?);
    }
    sources.dedup();
    let destination = args.destination.map(|at| pick(&maze, at, "--destination")).transpose()?;
    if args.generator.needs_destination() && destination.is_none() {
        return Err(format!("--generator {} needs --destination", args.generator));
    }
    if let Some(reason) = args.generator.refusal(&maze, sources.len()) {
        return Err(format!("--generator {} {reason}", args.generator));
    }
    let options = GenerateOptions {
        generator: args.generator,
        heuristic: args.heuristic.heuristic(),
        jumble_factor: args.jumble,
        weight_direction: args.weighting.direction(),
        max_extra_cycles: args.extra_loops,
        braid: args.braid,
        seed,
    };
    if let Some(gif) = &args.gif {
        return generation_gif(gif, &maze, &sources, destination, &options, style);
    }
    generate_maze(&mut maze, &sources, destination, &options);
    Ok(maze)
}
