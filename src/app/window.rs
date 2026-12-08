use crate::app::common::{exit_with, load_scheme, resolve_node};
use crate::cli::{AmazeingArgs, ArgHeuristic, BuildArgs, PlayArgs, SolveArgs, SolveCoordinate};
use crate::file::load_maze_from_file;
use crate::gui::{self, BuildLaunch, Launch, MAX_COMPARED, Options, PlayLaunch, SolveLaunch};
use crate::maze::Maze;
use std::path::{Path, PathBuf};

/// A maze with the path it came from, if the window opens on one.
type Shown = Option<(PathBuf, Maze)>;

/// What the window opens on, or why it cannot.
type Prepared = Result<(Shown, Launch), String>;

/// The ends of a route, as zero-based rows and columns.
type Ends = ((usize, usize), (usize, usize));

/// The app, on the maze file given, if any.
pub(super) fn open(global: &AmazeingArgs) {
    start(global, prepare_open(global));
}

pub(super) fn build(global: &AmazeingArgs, args: BuildArgs) {
    start(global, prepare_build(args));
}

pub(super) fn solve(global: &AmazeingArgs, args: SolveArgs) {
    start(global, prepare_solve(args));
}

pub(super) fn play(global: &AmazeingArgs, args: PlayArgs) {
    start(global, prepare_play(args));
}

fn prepare_open(global: &AmazeingArgs) -> Prepared {
    let maze = global.maze.as_deref().map(load).transpose()?;
    Ok((maze, Launch::Open))
}

fn prepare_build(args: BuildArgs) -> Prepared {
    let (rows, cols) = (args.rows.map(|n| n as usize), args.cols.map(|n| n as usize));
    let ends = args.start.zip(args.goal);
    if let (Some((start, goal)), Some(rows), Some(cols)) = (ends, rows, cols) {
        for (flag, at) in [("--start", start), ("--goal", goal)] {
            if at.row >= rows || at.col >= cols {
                return Err(format!("{flag} {},{} is outside the {rows}x{cols} grid", at.row, at.col));
            }
        }
        if (start.row, start.col) == (goal.row, goal.col) {
            return Err("--goal must differ from --start".to_owned());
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
    Ok((None, Launch::Build(launch)))
}

fn prepare_solve(args: SolveArgs) -> Prepared {
    let maze = load(&args.maze)?;
    let ends = ends(&maze.1, args.ends.start, args.ends.goal)?;
    if args.solver.len() > MAX_COMPARED {
        return Err(format!("at most {MAX_COMPARED} solvers can be compared"));
    }
    if args.heuristic.len() > args.solver.len() {
        return Err("--heuristic names more heuristics than --solver names solvers".to_owned());
    }
    // Each solver takes the heuristic in its place; the last one given repeats.
    let heuristics: Vec<ArgHeuristic> = (0..args.solver.len())
        .map(|index| {
            args.heuristic
                .get(index)
                .or(args.heuristic.last())
                .cloned()
                .unwrap_or(ArgHeuristic::Auto)
        })
        .collect();
    for (index, solver) in args.solver.iter().enumerate() {
        // A solver may come twice only with different heuristics.
        let same = |earlier: usize| {
            args.solver[earlier] == *solver && (!solver.row().heuristic || heuristics[earlier] == heuristics[index])
        };
        if (0..index).any(same) {
            let with = if solver.row().heuristic { " with the same heuristic" } else { "" };
            return Err(format!("--solver names {solver} twice{with}"));
        }
    }
    let launch = SolveLaunch {
        ends,
        solvers: args.solver,
        heuristics,
        watch: args.watch,
        stats: args.stats,
    };
    Ok((Some(maze), Launch::Solve(launch)))
}

fn prepare_play(args: PlayArgs) -> Prepared {
    let maze = args.maze.as_deref().map(load).transpose()?;
    if let Some(code) = &args.code
        && let Some(error) = gui::code_error(code)
    {
        return Err(error);
    }
    let ends = match &maze {
        Some((_, maze)) => ends(maze, args.ends.start, args.ends.goal)?,
        None => None,
    };
    let launch = PlayLaunch {
        code: args.code,
        ends,
        keys: args.keys.map(|n| n as usize),
        chaser: args.chaser,
        rival: args.rival,
        fog: args.fog.map(|n| n as usize),
    };
    Ok((maze, Launch::Play(launch)))
}

fn cell(at: SolveCoordinate) -> (usize, usize) {
    (at.row, at.col)
}

fn load(path: &Path) -> Result<(PathBuf, Maze), String> {
    Ok((path.to_owned(), load_maze_from_file(path)?))
}

/// The ends of a route, checked against the maze.
fn ends(maze: &Maze, start: Option<SolveCoordinate>, goal: Option<SolveCoordinate>) -> Result<Option<Ends>, String> {
    let (Some(start), Some(goal)) = (start, goal) else {
        return Ok(None);
    };
    for (flag, at) in [("--start", start), ("--goal", goal)] {
        resolve_node(maze, Some(at), flag)
            .map_err(|error| error.to_string().trim_start_matches("error: ").trim().to_owned())?;
    }
    if (start.row, start.col) == (goal.row, goal.col) {
        return Err("--goal must differ from --start".to_owned());
    }
    Ok(Some((cell(start), cell(goal))))
}

/// Opens the window, or says why not and exits.
fn start(global: &AmazeingArgs, prepared: Prepared) {
    let (maze, launch) = prepared.unwrap_or_else(|message| exit_with(&message));
    let options = Options {
        maze,
        scheme: load_scheme(global.colors.as_deref()),
        launch,
    };
    if let Err(error) = gui::run(options) {
        exit_with(&format!("could not open the window: {error}"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::{AmazeingArgs, ArgCommand};
    use clap::Parser;

    fn command(line: &str) -> ArgCommand {
        let args = AmazeingArgs::try_parse_from(line.split_whitespace()).unwrap();
        args.command.expect("a command")
    }

    fn fixture(name: &str) -> String {
        format!("{}/assets/maze/included/{name}", env!("CARGO_MANIFEST_DIR"))
    }

    const SQUARE: &str = "demo-square-ring-5x5.maze";

    #[test]
    fn build_checks_its_cells_before_the_window() {
        let ArgCommand::Build(ok) = command("amazeing build --rows 5 --cols 5 --start 0,0 --goal 4,4 --seed 3") else {
            panic!("a build");
        };
        let (maze, launch) = prepare_build(ok).unwrap();
        assert!(maze.is_none() && matches!(launch, Launch::Build(_)));
        for (line, wanted) in [
            ("amazeing build --rows 5 --cols 5 --start 0,0 --goal 5,5", "--goal 5,5 is outside"),
            ("amazeing build --rows 5 --cols 5 --start 9,0 --goal 4,4", "--start 9,0 is outside"),
            ("amazeing build --rows 5 --cols 5 --start 1,1 --goal 1,1", "must differ"),
        ] {
            let ArgCommand::Build(args) = command(line) else { panic!("a build") };
            assert!(prepare_build(args).unwrap_err().contains(wanted), "{line}");
        }
    }

    #[test]
    fn solve_checks_the_file_the_cells_and_the_solvers() {
        let file = fixture(SQUARE);
        let ArgCommand::Solve(ok) =
            command(&format!("amazeing solve {file} --start 0,0 --goal 4,4 --solver a-star,bfs"))
        else {
            panic!("a solve");
        };
        let (maze, launch) = prepare_solve(ok).unwrap();
        assert!(maze.is_some());
        let Launch::Solve(solve) = launch else { panic!("a solve") };
        assert_eq!(solve.solvers.len(), 2);
        assert!(solve.ends.is_some());

        for (line, wanted) in [
            ("amazeing solve /no/such.maze".to_owned(), "no/such.maze"),
            (format!("amazeing solve {file} --start 0,0 --goal 9,9"), "--goal 9,9"),
            (format!("amazeing solve {file} --start 0,0 --goal 0,0"), "must differ"),
            (format!("amazeing solve {file} --start 0,0 --goal 4,4 --solver bfs,bfs"), "twice"),
            (format!("amazeing solve {file} --solver bfs,dfs,a-star,prim-not,lee"), ""),
        ] {
            let Ok(ArgCommand::Solve(args)) =
                AmazeingArgs::try_parse_from(line.split_whitespace()).map(|a| a.command.unwrap())
            else {
                continue;
            };
            assert!(prepare_solve(args).unwrap_err().contains(wanted), "{line}");
        }
        let many = "bfs,dfs,a-star,lee,swarm,dijkstra,tremaux,chain,pledge,flood-fill";
        let ArgCommand::Solve(args) = command(&format!("amazeing solve {file} --start 0,0 --goal 4,4 --solver {many}"))
        else {
            panic!("a solve");
        };
        assert!(prepare_solve(args).unwrap_err().contains("at most"));

        let solve = |options: &str| {
            let ArgCommand::Solve(args) = command(&format!("amazeing solve {file} --start 0,0 --goal 4,4 {options}"))
            else {
                panic!("a solve");
            };
            prepare_solve(args).map(|(_, launch)| match launch {
                Launch::Solve(solve) => solve.heuristics,
                _ => panic!("a solve"),
            })
        };
        use ArgHeuristic::*;
        assert_eq!(solve("--solver a-star,bfs").unwrap(), [Auto, Auto]);
        assert_eq!(solve("--solver a-star,a-star --heuristic dijkstra,landmarks").unwrap(), [Dijkstra, Landmarks]);
        assert_eq!(solve("--solver a-star,ida-star,bfs --heuristic hex").unwrap(), [Hex, Hex, Hex]);
        assert!(solve("--solver a-star,a-star --heuristic hex").unwrap_err().contains("twice"));
        assert!(
            solve("--solver a-star --heuristic hex,auto")
                .unwrap_err()
                .contains("more heuristics")
        );
        // By place: bfs takes the first and ignores it, so a-star and ida-star get landmarks.
        let by_place = solve("--solver bfs,a-star,ida-star --heuristic hex,landmarks").unwrap();
        assert_eq!(by_place, [Hex, Landmarks, Landmarks]);
        let twice = solve("--solver bfs,a-star,a-star --heuristic dijkstra,landmarks").unwrap_err();
        assert!(twice.contains("same heuristic"), "{twice}");
        let plain = solve("--solver bfs,bfs").unwrap_err();
        assert!(plain.contains("twice") && !plain.contains("heuristic"), "{plain}");
    }

    #[test]
    fn play_takes_a_file_or_a_code_and_open_takes_a_file() {
        let file = fixture(SQUARE);
        let ArgCommand::Play(args) = command(&format!("amazeing play {file} --start 0,0 --goal 4,4 --keys 2 --fog 3"))
        else {
            panic!("a play");
        };
        let (maze, launch) = prepare_play(args).unwrap();
        assert!(maze.is_some());
        let Launch::Play(play) = launch else { panic!("a play") };
        assert_eq!((play.keys, play.fog), (Some(2), Some(3)));

        let ArgCommand::Play(args) = command("amazeing play --code zzz") else {
            panic!("a play")
        };
        assert!(prepare_play(args).is_err());
        let ArgCommand::Play(args) = command(&format!("amazeing play {file} --start 0,0 --goal 0,0")) else {
            panic!("a play");
        };
        assert!(prepare_play(args).unwrap_err().contains("must differ"));

        let args = AmazeingArgs::try_parse_from(["amazeing", &file]).unwrap();
        let (maze, launch) = prepare_open(&args).unwrap();
        assert!(maze.is_some() && matches!(launch, Launch::Open));
        let args = AmazeingArgs::try_parse_from(["amazeing"]).unwrap();
        assert!(prepare_open(&args).unwrap().0.is_none());
        let args = AmazeingArgs::try_parse_from(["amazeing", "/no/such.maze"]).unwrap();
        assert!(prepare_open(&args).is_err());
    }
}
