use crate::animation::{Style, solve_gif};
use crate::app::common::{exit_with, load_maze, load_scheme, resolve_node};
use crate::cli::{AmazeingArgs, ExportArgs};
use crate::engine::DEFAULT_WEIGHT;
use crate::engine::SolverKind;
use crate::engine::{SolveOptions, solve_maze};
use crate::file::write_atomically;
use crate::maze::heuristics::dijkstra_heuristic;
use crate::raster::Painter;
use crate::svg::{cell_colors, to_svg};
use std::fs;
use std::path::Path;

pub(super) fn run(global: &AmazeingArgs, args: ExportArgs) {
    if fs::canonicalize(&args.output).is_ok_and(|output| fs::canonicalize(&args.maze).is_ok_and(|m| m == output)) {
        exit_with("--output must not be the maze file itself");
    }
    let maze = load_maze(&args.maze);
    let scheme = load_scheme(global.colors.as_deref()).unwrap_or_default();
    let start = resolve_node(&maze, args.start, "--start").unwrap_or_else(|error| error.exit());
    let end = resolve_node(&maze, args.end, "--end").unwrap_or_else(|error| error.exit());
    let format = Format::of(&args.output).unwrap_or_else(|error| exit_with(&error));
    if format == Format::Gif {
        let (Some(start), Some(end)) = (start, end) else {
            exit_with("a GIF animates a solve; give --start and --end");
        };
        let style = Style {
            scheme: &scheme,
            zoom: args.zoom,
            perimeter: global.show_perimeter,
            frames: args.frames as usize,
        };
        if solve_maze(&maze, start, end, &options(args.solver)).last() != Some(&end) {
            exit_with("there is no path from --start to --end");
        }
        solve_gif(&args.output, &maze, start, end, &options(args.solver), &style)
            .unwrap_or_else(|error| exit_with(&error));
        return;
    }
    let path = match (start, end) {
        (Some(start), Some(end)) => {
            let path = solve_maze(&maze, start, end, &options(args.solver));
            if path.last() != Some(&end) {
                exit_with("there is no path from --start to --end");
            }
            path
        }
        _ => vec![],
    };

    let written = if format == Format::Png {
        let painter = Painter::new(maze.unit_shape, maze.rows(), maze.cols(), args.zoom)
            .unwrap_or_else(|error| exit_with(&error));
        let colors = cell_colors(&maze, &scheme, &path, &vec![]);
        let perimeter = global.show_perimeter.then_some(scheme.color_perimeter);
        let picture = painter.draw(&colors, scheme.color_bg, perimeter);
        write_atomically(&args.output, |temporary| {
            picture
                .save_with_format(temporary, image::ImageFormat::Png)
                .map_err(std::io::Error::other)
        })
    } else {
        let svg = to_svg(&maze, &scheme, args.zoom, global.show_perimeter, &path, &vec![]);
        write_atomically(&args.output, |temporary| fs::write(temporary, &svg))
    };
    if let Err(error) = written {
        exit_with(&format!("could not write '{}': {error}", args.output.display()));
    }
}

fn options(solver: SolverKind) -> SolveOptions {
    SolveOptions {
        solver,
        heuristic: dijkstra_heuristic,
        weight: DEFAULT_WEIGHT,
        all_paths: false,
        max_paths: 0,
        heatmap: None,
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Format {
    Svg,
    Png,
    Gif,
}

impl Format {
    /// Chosen by the output file's extension; a file without one is SVG, as before.
    fn of(path: &Path) -> Result<Self, String> {
        let extension = path.extension().map(|e| e.to_string_lossy().to_lowercase());
        match extension.as_deref() {
            None | Some("svg") => Ok(Self::Svg),
            Some("png") => Ok(Self::Png),
            Some("gif") => Ok(Self::Gif),
            Some(other) => Err(format!("cannot export '.{other}' files; use .svg, .png or .gif")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_extension_picks_the_format() {
        for (name, format) in
            [("a.svg", Format::Svg), ("a", Format::Svg), ("a.PNG", Format::Png), ("a.gif", Format::Gif)]
        {
            assert_eq!(Format::of(Path::new(name)), Ok(format), "{name}");
        }
        assert!(Format::of(Path::new("a.jpg")).is_err());
    }
}
