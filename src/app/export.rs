use crate::animation::{GifEffects, Style, solve_gif};
use crate::app::common::{exit_with, load_maze, load_scheme, resolve_node};
use crate::app::sheet::{Entry, Layout, sheets};
use crate::cli::SolveCoordinate;
use crate::cli::{AmazeingArgs, ExportArgs};
use crate::engine::DEFAULT_WEIGHT;
use crate::engine::SolverKind;
use crate::engine::{SolveOptions, solve_maze};
use crate::file::write_atomically;
use crate::maze::heuristics::Heuristic;
use crate::raster::Painter;
use crate::svg::{Look, cell_colors, to_svg};
use std::fs;
use std::path::Path;

pub(super) fn run(global: &AmazeingArgs, args: ExportArgs) {
    let (start, goal): (Option<SolveCoordinate>, Option<SolveCoordinate>) = (args.ends.start, args.ends.goal);
    if fs::canonicalize(&args.output).is_ok_and(|output| fs::canonicalize(&args.maze).is_ok_and(|m| m == output)) {
        exit_with("--output must not be the maze file itself");
    }
    let maze = load_maze(&args.maze);
    let scheme = load_scheme(global.colors.as_deref()).unwrap_or_default();
    let start = resolve_node(&maze, start, "--start").unwrap_or_else(|error| error.exit());
    let end = resolve_node(&maze, goal, "--goal").unwrap_or_else(|error| error.exit());
    let format = Format::of(&args.output).unwrap_or_else(|error| exit_with(&error.to_string()));
    if !args.effects.is_empty() && format != Format::Gif {
        exit_with("--effects are drawn into a GIF; give a .gif --output");
    }
    if format != Format::Pdf
        && let Some(option) = Layout::misplaced(&args.sheet)
    {
        exit_with(&format!("{option} lays out a printable sheet; give a .pdf --output"));
    }
    if format == Format::Pdf && args.walls_only {
        exit_with("--walls-only is available for SVG, PNG and GIF exports");
    }
    if format == Format::Gif {
        let (Some(start), Some(end)) = (start, end) else {
            exit_with("a GIF animates a solve; give --start and --goal");
        };
        let style = Style {
            scheme: &scheme,
            zoom: ZOOM,
            perimeter: false,
            seam_marks: !args.no_seam_marks,
            thin_walls: args.thin_walls,
            walls_only: args.walls_only,
            wall_width: args.wall_width,
            frames: FRAMES,
            effects: GifEffects::from_names(&args.effects, args.strength, &scheme),
        };
        if solve_maze(&maze, start, end, &options(SolverKind::Bfs)).last() != Some(&end) {
            exit_with("there is no path from --start to --goal");
        }
        solve_gif(&args.output, &maze, start, end, &options(SolverKind::Bfs), &style)
            .unwrap_or_else(|error| exit_with(&error.to_string()));
        return;
    }
    let path = match (start, end) {
        (Some(start), Some(end)) => {
            let path = solve_maze(&maze, start, end, &options(SolverKind::Bfs));
            if path.last() != Some(&end) {
                exit_with("there is no path from --start to --goal");
            }
            path
        }
        _ => vec![],
    };

    let written = if format == Format::Pdf {
        if args.sheet.solution && path.is_empty() {
            exit_with("--solution draws the route; give --start and --goal");
        }
        let name = args
            .maze
            .file_stem()
            .map_or_else(String::new, |stem| stem.to_string_lossy().into_owned());
        let entry = Entry {
            caption: format!("{name}: {} {}x{}", maze.unit_shape, maze.rows(), maze.cols()),
            ends: start.zip(end),
            route: path,
            code: None,
            maze,
        };
        let bytes = sheets(&[entry], Layout::of(&args.sheet));
        write_atomically(&args.output, |temporary| fs::write(temporary, &bytes))
    } else if format == Format::Png {
        let mut painter = Painter::new(maze.unit_shape, maze.rows(), maze.cols(), ZOOM)
            .unwrap_or_else(|error| exit_with(&error.to_string()));
        painter = painter.with_stairs(&maze);
        if !args.no_seam_marks {
            painter = painter.with_seam_stubs(&maze);
        }
        if args.walls_only {
            painter = painter.with_walls_only(&maze, args.wall_width);
        } else if args.thin_walls {
            painter = painter.with_thin_walls(&maze, scheme.color_block, args.wall_width);
        } else {
            painter = painter.with_bridges(&maze, scheme.color_block);
        }
        let colors = cell_colors(&maze, &scheme, &path, &vec![]);
        let perimeter = false.then_some(scheme.color_perimeter);
        let picture = painter.draw(&colors, scheme.color_bg, perimeter);
        write_atomically(&args.output, |temporary| {
            picture
                .save_with_format(temporary, image::ImageFormat::Png)
                .map_err(std::io::Error::other)
        })
    } else {
        let look = Look {
            zoom: ZOOM,
            perimeter: false,
            seam_marks: !args.no_seam_marks,
            thin_walls: args.thin_walls,
            walls_only: args.walls_only,
            wall_width: args.wall_width,
        };
        let svg = to_svg(&maze, &scheme, look, &path, &vec![]);
        write_atomically(&args.output, |temporary| fs::write(temporary, &svg))
    };
    if let Err(error) = written {
        exit_with(&format!("could not write '{}': {error}", args.output.display()));
    }
}

/// Pictures are drawn at this size, and a GIF has at most this many frames.
const ZOOM: f32 = 1.0;
const FRAMES: usize = 200;

fn options(solver: SolverKind) -> SolveOptions {
    SolveOptions {
        solver,
        heuristic: Heuristic::Auto,
        weight: DEFAULT_WEIGHT,
        all_paths: false,
        max_paths: 0,
        heatmap: None,
        show_landmarks: false,
    }
}

/// An output file whose extension names no format; in English, as the command line is.
#[derive(Debug, Clone, PartialEq)]
struct UnknownFormat(String);

impl std::fmt::Display for UnknownFormat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "cannot export '.{}' files; use .svg, .png, .gif or .pdf", self.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Format {
    Svg,
    Png,
    Gif,
    Pdf,
}

impl Format {
    /// Chosen by the output file's extension; a file without one is SVG, as before.
    fn of(path: &Path) -> Result<Self, UnknownFormat> {
        let extension = path.extension().map(|e| e.to_string_lossy().to_lowercase());
        match extension.as_deref() {
            None | Some("svg") => Ok(Self::Svg),
            Some("png") => Ok(Self::Png),
            Some("gif") => Ok(Self::Gif),
            Some("pdf") => Ok(Self::Pdf),
            Some(other) => Err(UnknownFormat(other.to_owned())),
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
        assert_eq!(Format::of(Path::new("a.jpg")), Err(UnknownFormat("jpg".to_owned())));
    }
}
