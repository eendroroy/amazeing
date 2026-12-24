use crate::animation::{GifEffects, Style, solve_gif};
use crate::app::common::{exit_with, load_maze, load_scheme, misplaced_sheet_option, resolve_node, sheet_layout};
use crate::cli::{AmazeingArgs, ColorScheme, ExportArgs, SolveCoordinate};
use crate::engine::SolverKind;
use crate::engine::{SolveOptions, solve_maze};
use crate::file::{write_atomically, write_bytes};
use crate::maze::heuristics::Heuristic;
use crate::maze::{Maze, Node};
use crate::micromouse;
use crate::raster::Painter;
use crate::sheet::{Entry, sheets};
use crate::svg::{Look, cell_colors, to_svg};
use std::fs;
use std::path::Path;

pub(super) fn run(global: &AmazeingArgs, args: &ExportArgs) {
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
        && let Some(option) = misplaced_sheet_option(&args.sheet)
    {
        exit_with(&format!("{option} lays out a printable sheet; give a .pdf --output"));
    }
    if format == Format::Map {
        return save_map(args, &maze);
    }
    if format == Format::Pdf && args.walls_only {
        exit_with("--walls-only is available for SVG, PNG and GIF exports");
    }
    if format == Format::Gif {
        return save_gif(args, &maze, &scheme, (start, end));
    }
    let path = match start.zip(end) {
        Some(ends) => route(&maze, ends),
        None => vec![],
    };
    let written = match format {
        Format::Pdf => save_pdf(args, maze, start.zip(end), path),
        Format::Png => save_png(args, &maze, &scheme, &path),
        _ => save_svg(args, &maze, &scheme, &path),
    };
    if let Err(error) = written {
        exit_with(&format!("could not write '{}': {error}", args.output.display()));
    }
}

/// The shortest route between the ends; there must be one.
fn route(maze: &Maze, (start, end): (Node, Node)) -> Vec<Node> {
    let path = solve_maze(maze, start, end, &options(SolverKind::Bfs));
    if path.last() != Some(&end) {
        exit_with("there is no path from --start to --goal");
    }
    path
}

fn save_gif(args: &ExportArgs, maze: &Maze, scheme: &ColorScheme, ends: (Option<Node>, Option<Node>)) {
    let (Some(start), Some(end)) = ends else {
        exit_with("a GIF animates a solve; give --start and --goal");
    };
    let style = Style {
        scheme,
        zoom: ZOOM,
        perimeter: false,
        seam_marks: !args.no_seam_marks,
        thin_walls: args.thin_walls,
        walls_only: args.walls_only,
        wall_width: args.wall_width,
        frames: FRAMES,
        effects: GifEffects::from_names(&args.effects, args.strength, scheme),
    };
    route(maze, (start, end));
    solve_gif(&args.output, maze, start, end, &options(SolverKind::Bfs), &style)
        .unwrap_or_else(|error| exit_with(&error.to_string()));
}

/// Writes a micromouse map, which holds the walls and nothing of how they look.
fn save_map(args: &ExportArgs, maze: &Maze) {
    if args.ends.start.is_some() {
        exit_with("a .txt micromouse map holds no route; leave out --start and --goal");
    }
    if args.thin_walls || args.walls_only || args.no_seam_marks {
        exit_with("--thin-walls, --walls-only and --no-seam-marks are for pictures, not .txt micromouse maps");
    }
    let Some(map) = micromouse::map_text(maze) else {
        exit_with("a .txt micromouse map holds only flat square mazes laid out in rooms, such as those eller makes");
    };
    if let Err(error) = write_bytes(&args.output, map.as_bytes()) {
        exit_with(&format!("could not write '{}': {error}", args.output.display()));
    }
}

fn save_pdf(args: &ExportArgs, maze: Maze, ends: Option<(Node, Node)>, route: Vec<Node>) -> std::io::Result<()> {
    if args.sheet.solution && route.is_empty() {
        exit_with("--solution draws the route; give --start and --goal");
    }
    let name = args
        .maze
        .file_stem()
        .map_or_else(String::new, |stem| stem.to_string_lossy().into_owned());
    let entry = Entry {
        caption: format!("{name}: {} {}x{}", maze.unit_shape, maze.rows(), maze.cols()),
        ends,
        route,
        code: None,
        maze,
    };
    let bytes = sheets(&[entry], sheet_layout(&args.sheet));
    write_atomically(&args.output, |temporary| fs::write(temporary, &bytes))
}

fn save_png(args: &ExportArgs, maze: &Maze, scheme: &ColorScheme, path: &[Node]) -> std::io::Result<()> {
    let mut painter = Painter::new(maze.unit_shape, maze.rows(), maze.cols(), ZOOM)
        .unwrap_or_else(|error| exit_with(&error.to_string()))
        .with_stairs(maze);
    if !args.no_seam_marks {
        painter = painter.with_seam_stubs(maze);
    }
    let painter = if args.walls_only {
        painter.with_walls_only(maze, args.wall_width)
    } else if args.thin_walls {
        painter.with_thin_walls(maze, scheme.color_block, args.wall_width)
    } else {
        painter.with_bridges(maze, scheme.color_block)
    };
    let picture = painter.draw(&cell_colors(maze, scheme, path, &vec![]), scheme.color_bg, None);
    write_atomically(&args.output, |temporary| {
        picture
            .save_with_format(temporary, image::ImageFormat::Png)
            .map_err(std::io::Error::other)
    })
}

fn save_svg(args: &ExportArgs, maze: &Maze, scheme: &ColorScheme, path: &[Node]) -> std::io::Result<()> {
    let look = Look {
        zoom: ZOOM,
        perimeter: false,
        seam_marks: !args.no_seam_marks,
        thin_walls: args.thin_walls,
        walls_only: args.walls_only,
        wall_width: args.wall_width,
    };
    let svg = to_svg(maze, scheme, look, path, &vec![]);
    write_atomically(&args.output, |temporary| fs::write(temporary, &svg))
}

/// Pictures are drawn at this size, and a GIF has at most this many frames.
const ZOOM: f32 = 1.0;
const FRAMES: usize = 200;

fn options(solver: SolverKind) -> SolveOptions {
    SolveOptions {
        solver,
        heuristic: Heuristic::Auto,
        ..Default::default()
    }
}

/// An output file whose extension names no format; in English, as the command line is.
#[derive(Debug, Clone, PartialEq)]
struct UnknownFormat(String);

impl std::fmt::Display for UnknownFormat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "cannot export '.{}' files; use .svg, .png, .gif, .pdf or .txt", self.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Format {
    Svg,
    Png,
    Gif,
    Pdf,
    /// A micromouse map, in text.
    Map,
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
            Some(micromouse::EXTENSION) => Ok(Self::Map),
            Some(other) => Err(UnknownFormat(other.to_owned())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_extension_picks_the_format() {
        for (name, format) in [
            ("a.svg", Format::Svg),
            ("a", Format::Svg),
            ("a.PNG", Format::Png),
            ("a.gif", Format::Gif),
            ("a.txt", Format::Map),
        ] {
            assert_eq!(Format::of(Path::new(name)), Ok(format), "{name}");
        }
        assert_eq!(Format::of(Path::new("a.jpg")), Err(UnknownFormat("jpg".to_owned())));
    }
}
