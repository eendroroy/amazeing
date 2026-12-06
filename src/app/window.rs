use crate::app::common::{exit_with, load_maze, load_scheme, resolve_node};
use crate::cli::{AmazeingArgs, BuildArgs, PlayArgs, SolveArgs, SolveCoordinate};
use crate::gui::{self, BuildLaunch, Launch, MAX_COMPARED, Options, PlayLaunch, SolveLaunch};
use crate::maze::Maze;
use std::path::{Path, PathBuf};

/// The app, on the maze file given, if any.
pub(super) fn open(global: &AmazeingArgs) {
    let maze = global.maze.as_deref().map(load);
    run(global, maze, Launch::Open);
}

pub(super) fn build(global: &AmazeingArgs, args: BuildArgs) {
    let (rows, cols) = (args.rows.map(|n| n as usize), args.cols.map(|n| n as usize));
    let ends = args.start.zip(args.goal);
    if let (Some((start, goal)), Some(rows), Some(cols)) = (ends, rows, cols) {
        for (flag, at) in [("--start", start), ("--goal", goal)] {
            if at.row >= rows || at.col >= cols {
                exit_with(&format!("{flag} {},{} is outside the {rows}x{cols} grid", at.row, at.col));
            }
        }
        if (start.row, start.col) == (goal.row, goal.col) {
            exit_with("--goal must differ from --start");
        }
    }
    let launch = BuildLaunch {
        shape: args.shape,
        rows,
        cols,
        generator: args.generator,
        seed: args.seed,
        ends: ends.map(|(start, goal)| (cell(start), cell(goal))),
        routes: args.routes,
        watch: args.watch,
    };
    run(global, None, Launch::Build(launch));
}

pub(super) fn solve(global: &AmazeingArgs, args: SolveArgs) {
    let maze = load(&args.maze);
    let ends = ends(&maze.1, args.ends.start, args.ends.goal);
    if args.solver.len() > MAX_COMPARED {
        exit_with(&format!("at most {MAX_COMPARED} solvers can be compared"));
    }
    for (index, solver) in args.solver.iter().enumerate() {
        if args.solver[..index].contains(solver) {
            exit_with(&format!("--solver names {solver} twice"));
        }
    }
    let launch = SolveLaunch {
        ends,
        solvers: args.solver,
        watch: args.watch,
        stats: args.stats,
    };
    run(global, Some(maze), Launch::Solve(launch));
}

pub(super) fn play(global: &AmazeingArgs, args: PlayArgs) {
    let maze = args.maze.as_deref().map(load);
    if let Some(code) = &args.code
        && let Some(error) = gui::code_error(code)
    {
        exit_with(&error);
    }
    let ends = maze.as_ref().and_then(|(_, maze)| ends(maze, args.ends.start, args.ends.goal));
    let launch = PlayLaunch {
        code: args.code,
        ends,
        keys: args.keys.map(|n| n as usize),
        chaser: args.chaser,
        rival: args.rival,
        fog: args.fog.map(|n| n as usize),
    };
    run(global, maze, Launch::Play(launch));
}

fn cell(at: SolveCoordinate) -> (usize, usize) {
    (at.row, at.col)
}

fn load(path: &Path) -> (PathBuf, Maze) {
    (path.to_owned(), load_maze(path))
}

/// The ends of a route, checked against the maze.
fn ends(
    maze: &Maze,
    start: Option<SolveCoordinate>,
    goal: Option<SolveCoordinate>,
) -> Option<((usize, usize), (usize, usize))> {
    let (start, goal) = (start?, goal?);
    for (flag, at) in [("--start", start), ("--goal", goal)] {
        resolve_node(maze, Some(at), flag).unwrap_or_else(|error| error.exit());
    }
    if (start.row, start.col) == (goal.row, goal.col) {
        exit_with("--goal must differ from --start");
    }
    Some((cell(start), cell(goal)))
}

fn run(global: &AmazeingArgs, maze: Option<(PathBuf, Maze)>, launch: Launch) {
    let options = Options {
        maze,
        scheme: load_scheme(global.colors.as_deref()),
        launch,
    };
    if let Err(error) = gui::run(options) {
        exit_with(&format!("could not open the window: {error}"));
    }
}
