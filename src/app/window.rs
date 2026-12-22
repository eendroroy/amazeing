use crate::app::common::{exit_with, load_scheme, resolve_node};
use crate::cli::{AmazeingArgs, ArgHeuristic, BuildArgs, SolveArgs, SolveCoordinate};
use crate::file::load_maze_from_file;
use crate::gui::{self, BuildLaunch, Launch, MAX_COMPARED, Options, SolveLaunch};
use crate::maze::Maze;
use std::path::{Path, PathBuf};

/// A maze with the path it came from, if the window opens on one.
type Shown = Option<(PathBuf, Maze)>;

/// What the window opens on, or why it cannot.
type Prepared = Result<(Shown, Launch), LaunchError>;

/// Why the window cannot open as asked. Command-line mistakes name the flag, in English as clap's own do.
#[derive(Debug, Clone, PartialEq)]
enum LaunchError {
    /// The maze file does not read.
    Maze(crate::file::FileError),
    /// `--start` or `--goal` is outside the grid asked for.
    Outside {
        flag: &'static str,
        at: (usize, usize),
        size: (usize, usize),
    },
    /// `--start` or `--goal` is not an open cell of the maze; clap's words say why.
    End(String),
    /// The goal is the start.
    SameEnds,
    /// More solvers than a race has lanes.
    TooManySolvers,
    /// More heuristics than solvers.
    ExtraHeuristics,
    /// A solver named twice, with the same heuristic where it takes one.
    SolverTwice { solver: String, heuristic: bool },
}

impl std::fmt::Display for LaunchError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Maze(error) => error.fmt(f),
            Self::Outside { flag, at, size } => {
                write!(f, "{flag} {},{} is outside the {}x{} grid", at.0, at.1, size.0, size.1)
            }
            Self::End(error) => f.write_str(error),
            Self::SameEnds => f.write_str("--goal must differ from --start"),
            Self::TooManySolvers => write!(f, "at most {MAX_COMPARED} solvers can be compared"),
            Self::ExtraHeuristics => f.write_str("--heuristic names more heuristics than --solver names solvers"),
            Self::SolverTwice { solver, heuristic } => {
                let with = if *heuristic { " with the same heuristic" } else { "" };
                write!(f, "--solver names {solver} twice{with}")
            }
        }
    }
}

/// The ends of a route, as zero-based rows and columns.
type Ends = ((usize, usize), (usize, usize));

/// The app, on the maze file given, if any.
pub(super) fn open(global: &AmazeingArgs) {
    start(global, prepare_open(global));
}

pub(super) fn build(global: &AmazeingArgs, args: &BuildArgs) {
    start(global, prepare_build(args));
}

pub(super) fn solve(global: &AmazeingArgs, args: SolveArgs) {
    start(global, prepare_solve(args));
}

fn prepare_open(global: &AmazeingArgs) -> Prepared {
    let maze = global.maze.as_deref().map(load).transpose()?;
    Ok((maze, Launch::Open))
}

fn prepare_build(args: &BuildArgs) -> Prepared {
    let (rows, cols) = (args.rows.map(|n| n as usize), args.cols.map(|n| n as usize));
    let ends = args.start.zip(args.goal);
    if let (Some((start, goal)), Some(rows), Some(cols)) = (ends, rows, cols) {
        for (flag, at) in [("--start", start), ("--goal", goal)] {
            if at.row >= rows || at.col >= cols {
                return Err(LaunchError::Outside {
                    flag,
                    at: (at.row, at.col),
                    size: (rows, cols),
                });
            }
        }
        if (start.row, start.col) == (goal.row, goal.col) {
            return Err(LaunchError::SameEnds);
        }
    }
    let launch = BuildLaunch {
        shape: args.shape,
        wrap: args.wrap,
        weave: args.weave,
        floors: args.floors,
        stairs: args.stairs,
        outline: crate::cli::outline_of(args.outline, &args.text),
        symmetry: args.symmetry,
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
        return Err(LaunchError::TooManySolvers);
    }
    if args.heuristic.len() > args.solver.len() {
        return Err(LaunchError::ExtraHeuristics);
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
            return Err(LaunchError::SolverTwice {
                solver: solver.to_string(),
                heuristic: solver.row().heuristic,
            });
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

fn cell(at: SolveCoordinate) -> (usize, usize) {
    (at.row, at.col)
}

fn load(path: &Path) -> Result<(PathBuf, Maze), LaunchError> {
    Ok((path.to_owned(), load_maze_from_file(path).map_err(LaunchError::Maze)?))
}

/// The ends of a route, checked against the maze.
fn ends(
    maze: &Maze,
    start: Option<SolveCoordinate>,
    goal: Option<SolveCoordinate>,
) -> Result<Option<Ends>, LaunchError> {
    let (Some(start), Some(goal)) = (start, goal) else {
        return Ok(None);
    };
    for (flag, at) in [("--start", start), ("--goal", goal)] {
        resolve_node(maze, Some(at), flag)
            .map_err(|error| LaunchError::End(error.to_string().trim_start_matches("error: ").trim().to_owned()))?;
    }
    if (start.row, start.col) == (goal.row, goal.col) {
        return Err(LaunchError::SameEnds);
    }
    Ok(Some((cell(start), cell(goal))))
}

/// Opens the window, or says why not and exits.
fn start(global: &AmazeingArgs, prepared: Prepared) {
    let (maze, launch) = prepared.unwrap_or_else(|error| exit_with(&error.to_string()));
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
        format!("{}/assets/maze/{name}", env!("CARGO_MANIFEST_DIR"))
    }

    const SQUARE: &str = "demo-square-ring-5x5.maze";

    #[test]
    fn build_checks_its_cells_before_the_window() {
        let ArgCommand::Build(ok) = command("amazeing build --rows 5 --cols 5 --start 0,0 --goal 4,4 --seed 3") else {
            panic!("a build");
        };
        let (maze, launch) = prepare_build(&ok).unwrap();
        assert!(maze.is_none() && matches!(launch, Launch::Build(_)));
        for (line, wanted) in [
            ("amazeing build --rows 5 --cols 5 --start 0,0 --goal 5,5", "--goal 5,5 is outside"),
            ("amazeing build --rows 5 --cols 5 --start 9,0 --goal 4,4", "--start 9,0 is outside"),
            ("amazeing build --rows 5 --cols 5 --start 1,1 --goal 1,1", "must differ"),
        ] {
            let ArgCommand::Build(args) = command(line) else { panic!("a build") };
            assert!(prepare_build(&args).unwrap_err().to_string().contains(wanted), "{line}");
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
            assert!(prepare_solve(args).unwrap_err().to_string().contains(wanted), "{line}");
        }
        let many = "bfs,dfs,a-star,lee,swarm,dijkstra,tremaux,chain,pledge,flood-fill";
        let ArgCommand::Solve(args) = command(&format!("amazeing solve {file} --start 0,0 --goal 4,4 --solver {many}"))
        else {
            panic!("a solve");
        };
        assert_eq!(prepare_solve(args).err(), Some(LaunchError::TooManySolvers));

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
        assert!(matches!(solve("--solver a-star,a-star --heuristic hex"), Err(LaunchError::SolverTwice { .. })));
        assert_eq!(solve("--solver a-star --heuristic hex,auto").err(), Some(LaunchError::ExtraHeuristics));
        // By place: bfs takes the first and ignores it, so a-star and ida-star get landmarks.
        let by_place = solve("--solver bfs,a-star,ida-star --heuristic hex,landmarks").unwrap();
        assert_eq!(by_place, [Hex, Landmarks, Landmarks]);
        let twice = solve("--solver bfs,a-star,a-star --heuristic dijkstra,landmarks").err();
        assert!(matches!(twice, Some(LaunchError::SolverTwice { heuristic: true, .. })), "{twice:?}");
        let plain = solve("--solver bfs,bfs").err();
        assert!(matches!(plain, Some(LaunchError::SolverTwice { heuristic: false, .. })), "{plain:?}");
    }

    #[test]
    fn open_takes_a_file() {
        let file = fixture(SQUARE);
        let args = AmazeingArgs::try_parse_from(["amazeing", &file]).unwrap();
        let (maze, launch) = prepare_open(&args).unwrap();
        assert!(maze.is_some() && matches!(launch, Launch::Open));
        let args = AmazeingArgs::try_parse_from(["amazeing"]).unwrap();
        assert!(prepare_open(&args).unwrap().0.is_none());
        let args = AmazeingArgs::try_parse_from(["amazeing", "/no/such.maze"]).unwrap();
        assert!(prepare_open(&args).is_err());
    }
}
