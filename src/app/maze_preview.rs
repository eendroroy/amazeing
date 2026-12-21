//! `amazeing maze-preview`: a preview of a maze as SVG, for `docs/mazes.md`.
//!
//! Each preview is the maze solved by breadth-first search from its first open cell to its last, the
//! start and goal `docs/mazes.md` gives, in the chosen theme (`--colors`), else the default one. Walls are thin
//! lines and cells of one colour are one path, to one decimal place, so the large samples stay small enough for
//! the repository.

use super::common::{exit_with, load_scheme};
use crate::cli::{AmazeingArgs, ColorScheme, MazePreviewArgs};
use crate::engine::{DEFAULT_WEIGHT, SolveOptions, SolverKind, solve_maze};
use crate::file::{load_maze_from_file, parse_maze, write_atomically};
use crate::maze::heuristics::Heuristic;
use crate::maze::{Maze, Node, NodeFactory, OPEN};
use crate::svg::{Look, to_svg};
use std::path::{Path, PathBuf};

/// Where previews go unless told otherwise.
const OUT: &str = "docs/mazes";

/// Writes the preview of `MAZE`, or of every built-in sample, and prints each path written.
pub(super) fn run(global: &AmazeingArgs, args: MazePreviewArgs) {
    let scheme = load_scheme(global.colors.as_deref()).unwrap_or_default();
    let previews: Vec<(Maze, PathBuf)> = match &args.maze {
        Some(path) => {
            let maze = load(path);
            let name = format!("{}.svg", stem(path));
            let out = match (&args.output, args.here) {
                (_, true) => PathBuf::from(name),
                (Some(out), false) => out.clone(),
                (None, false) => Path::new(OUT).join(name),
            };
            vec![(maze, out)]
        }
        None => {
            let folder = match (&args.output, args.here) {
                (_, true) => PathBuf::from("."),
                (Some(path), false) => path.clone(),
                (None, false) => PathBuf::from(OUT),
            };
            crate::samples::names()
                .map(|name| {
                    let path = Path::new(name);
                    (load(path), folder.join(format!("{}.svg", stem(path))))
                })
                .collect()
        }
    };
    for (maze, out) in previews {
        if let Some(folder) = out.parent().filter(|folder| !folder.as_os_str().is_empty()) {
            std::fs::create_dir_all(folder)
                .unwrap_or_else(|error| exit_with(&format!("could not make folder '{}': {error}", folder.display())));
        }
        let svg = draw(&maze, &scheme);
        write_atomically(&out, |temporary| std::fs::write(temporary, &svg))
            .unwrap_or_else(|error| exit_with(&format!("could not write '{}': {error}", out.display())));
        println!("{}", out.display());
    }
}

/// The maze file at `path`, else the built-in sample of that name, with or without `.maze`.
fn load(path: &Path) -> Maze {
    if path.is_file() {
        return load_maze_from_file(path).unwrap_or_else(|error| exit_with(&error.to_string()));
    }
    let sample = crate::samples::text(path).or_else(|| crate::samples::text(&path.with_extension("maze")));
    match sample {
        Some(text) => parse_maze(text).unwrap_or_else(|message| exit_with(&format!("{}: {message}", path.display()))),
        None => exit_with(&format!("no maze file or built-in sample '{}'", path.display())),
    }
}

/// The file name of `path` without `.maze`.
fn stem(path: &Path) -> String {
    path.file_stem()
        .map_or_else(|| "maze".to_owned(), |stem| stem.to_string_lossy().into_owned())
}

/// The preview of `maze`: the route from its first open cell to its last, where it has one.
fn draw(maze: &Maze, scheme: &ColorScheme) -> String {
    let factory = NodeFactory::new(maze.rows(), maze.cols());
    let open: Vec<Node> = (0..maze.rows() * maze.cols())
        .filter_map(|i| factory.at(i / maze.cols(), i % maze.cols()))
        .filter(|&node| maze[node] == OPEN)
        .collect();
    let route = match (open.first(), open.last()) {
        (Some(&start), Some(&goal)) if start != goal => {
            let route = solve_maze(maze, start, goal, &solve_options());
            if route.last() == Some(&goal) { route } else { vec![] }
        }
        _ => vec![],
    };
    let look = Look {
        zoom: 1.0,
        perimeter: false,
        seam_marks: true,
        thin_walls: true,
        walls_only: false,
        wall_width: 3.0,
    };
    compact(&to_svg(maze, scheme, look, &route, &vec![]))
}

/// `svg` with each run of cells merged into one path per colour, and every number cut to one decimal place.
fn compact(svg: &str) -> String {
    let mut out = String::with_capacity(svg.len() / 2);
    // Fills in the order first seen, each with its cells as path data.
    let mut groups: Vec<(&str, String)> = vec![];
    let flush = |out: &mut String, groups: &mut Vec<(&str, String)>| {
        for (fill, data) in groups.drain(..) {
            out.push_str(&format!("<path fill=\"{fill}\" d=\"{data}\"/>\n"));
        }
    };
    for line in svg.lines() {
        let cell = line
            .strip_prefix("<polygon points=\"")
            .and_then(|rest| rest.strip_suffix("\"/>"))
            .and_then(|rest| rest.split_once("\" fill=\""));
        match cell {
            Some((points, fill)) => {
                let data = match groups.iter_mut().find(|(seen, _)| *seen == fill) {
                    Some((_, data)) => data,
                    None => {
                        groups.push((fill, String::new()));
                        &mut groups.last_mut().expect("just pushed").1
                    }
                };
                data.push('M');
                data.push_str(&one_decimal(points));
                data.push('Z');
            }
            None => {
                flush(&mut out, &mut groups);
                out.push_str(&one_decimal(line));
                out.push('\n');
            }
        }
    }
    flush(&mut out, &mut groups);
    out
}

/// `text` with every decimal fraction cut to its first digit: `12.345` becomes `12.3`.
fn one_decimal(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    let mut after_digit = false;
    while let Some(c) = chars.next() {
        out.push(c);
        if c == '.' && after_digit && chars.peek().is_some_and(char::is_ascii_digit) {
            out.push(chars.next().expect("peeked"));
            while chars.peek().is_some_and(char::is_ascii_digit) {
                chars.next();
            }
            after_digit = false;
            continue;
        }
        after_digit = c.is_ascii_digit();
    }
    out
}

fn solve_options() -> SolveOptions {
    SolveOptions {
        solver: SolverKind::Bfs,
        heuristic: Heuristic::Auto,
        weight: DEFAULT_WEIGHT,
        all_paths: false,
        max_paths: 0,
        heatmap: None,
        show_landmarks: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compact_merges_cells_by_colour_and_cuts_decimals() {
        let svg = "<svg width=\"10\">\n<polygon points=\"1.234,2.5 3.99,4\" fill=\"#aa\"/>\n\
                   <polygon points=\"5,6.789\" fill=\"#bb\"/>\n<polygon points=\"7.01,8\" fill=\"#aa\"/>\n\
                   <path d=\"M1.25,2L3,4\" stroke-width=\"3.00\"/>\n</svg>\n";
        assert_eq!(
            compact(svg),
            "<svg width=\"10\">\n<path fill=\"#aa\" d=\"M1.2,2.5 3.9,4ZM7.0,8Z\"/>\n\
             <path fill=\"#bb\" d=\"M5,6.7Z\"/>\n<path d=\"M1.2,2L3,4\" stroke-width=\"3.0\"/>\n</svg>\n"
        );
    }

    #[test]
    fn one_decimal_leaves_text_without_fractions() {
        assert_eq!(one_decimal("v1.2.3 #7e95ad 10 a.b"), "v1.2.3 #7e95ad 10 a.b");
        assert_eq!(one_decimal("0.999 12.0"), "0.9 12.0");
    }
}
