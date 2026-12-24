use crate::cli::{ColorScheme, Paper, SheetArgs, SolveCoordinate};
use crate::file::load_maze_from_file;
use crate::maze::{Maze, Node, OPEN};
use crate::sheet::Layout;
use std::path::Path;

static QUIET: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Sets whether notes are left out (`--quiet`).
pub(super) fn set_quiet(quiet: bool) {
    QUIET.store(quiet, std::sync::atomic::Ordering::Relaxed);
}

/// Whether `--quiet` was given.
pub(super) fn quiet() -> bool {
    QUIET.load(std::sync::atomic::Ordering::Relaxed)
}

/// Prints a note on standard error, unless `--quiet`.
pub(super) fn note(text: &str) {
    if !quiet() {
        eprintln!("{text}");
    }
}

/// Load a maze, or exit with a readable message when the file is unusable.
pub(super) fn load_maze(path: &Path) -> Maze {
    load_maze_from_file(path).unwrap_or_else(|error| exit_with(&error.to_string()))
}

/// The scheme named with `--colors`, if any.
pub(super) fn load_scheme(path: Option<&Path>) -> Option<ColorScheme> {
    path.map(|path| ColorScheme::load(path).unwrap_or_else(|error| exit_with(&error.to_string())))
}

pub(super) fn exit_with(message: &str) -> ! {
    clap::Error::raw(clap::error::ErrorKind::InvalidValue, format!("{message}\n")).exit()
}

/// How the sheet options lay the mazes out.
pub(super) fn sheet_layout(args: &SheetArgs) -> Layout {
    Layout {
        paper: args.paper,
        across: usize::from(args.per_page.0),
        down: usize::from(args.per_page.1),
        solutions: args.solution,
    }
}

/// Which sheet option was given, for an output that is not a PDF.
pub(super) fn misplaced_sheet_option(args: &SheetArgs) -> Option<&'static str> {
    if args.solution {
        Some("--solution")
    } else if args.per_page != (1, 1) {
        Some("--per-page")
    } else if args.paper != Paper::default() {
        Some("--paper")
    } else {
        None
    }
}

pub(super) fn resolve_node(
    maze: &Maze,
    coordinate: Option<SolveCoordinate>,
    flag: &str,
) -> Result<Option<Node>, clap::Error> {
    let Some(coordinate) = coordinate else {
        return Ok(None);
    };
    let node = maze.factory().at(coordinate.row, coordinate.col).ok_or_else(|| {
        clap::Error::raw(
            clap::error::ErrorKind::ValueValidation,
            format!("{flag} {},{} is outside the {}x{} maze", coordinate.row, coordinate.col, maze.rows(), maze.cols()),
        )
    })?;
    if maze[node] != OPEN {
        return Err(clap::Error::raw(
            clap::error::ErrorKind::ValueValidation,
            format!("{flag} {},{} is not an open cell", coordinate.row, coordinate.col),
        ));
    }
    Ok(Some(node))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maze::NodeFactory;
    use crate::maze::{BLOCK, UnitShape, VOID};

    #[test]
    fn endpoints_must_be_open_and_inside_maze() {
        let mut maze = Maze::new(UnitShape::Square, 2, 3, OPEN);
        let factory = NodeFactory::new(2, 3);
        maze[factory.at(0, 1).unwrap()] = BLOCK;
        maze[factory.at(1, 1).unwrap()] = VOID;
        assert_eq!(resolve_node(&maze, None, "--start").unwrap(), None);
        assert_eq!(resolve_node(&maze, Some(SolveCoordinate { row: 1, col: 2 }), "--start").unwrap(), factory.at(1, 2));
        for coordinate in [
            SolveCoordinate { row: 2, col: 0 },
            SolveCoordinate { row: 0, col: 3 },
            SolveCoordinate { row: 0, col: 1 },
            SolveCoordinate { row: 1, col: 1 },
        ] {
            let error = resolve_node(&maze, Some(coordinate), "--end").unwrap_err().to_string();
            assert!(error.contains("--end"));
        }
    }
}
