use crate::app::common::{exit_with, load_maze, load_scheme, resolve_node};
use crate::cli::{AmazeingArgs, ExportArgs};
use crate::file::write_atomically;
use crate::maze::solver;
use crate::svg::to_svg;
use std::fs;

pub(super) fn run(global: &AmazeingArgs, args: ExportArgs) {
    if fs::canonicalize(&args.output).is_ok_and(|output| fs::canonicalize(&args.maze).is_ok_and(|m| m == output)) {
        exit_with("--output must not be the maze file itself");
    }
    let maze = load_maze(&args.maze);
    let scheme = load_scheme(global.colors.as_deref()).unwrap_or_default();
    let start = resolve_node(&maze, args.start, "--start").unwrap_or_else(|error| error.exit());
    let end = resolve_node(&maze, args.end, "--end").unwrap_or_else(|error| error.exit());
    let path = match (start, end) {
        (Some(start), Some(end)) => {
            let path = solver::bfs(&maze, start, end, &mut None);
            if path.is_empty() {
                exit_with("there is no path from --start to --end");
            }
            path
        }
        _ => vec![],
    };

    let svg = to_svg(&maze, &scheme, args.zoom, global.show_perimeter, &path);
    if let Err(error) = write_atomically(&args.output, |temporary| fs::write(temporary, &svg)) {
        exit_with(&format!("could not write '{}': {error}", args.output.display()));
    }
}
