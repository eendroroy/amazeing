//! `amazeing theme-preview`: a preview of a theme as SVG, for `docs/reference/themes.md`.
//!
//! Each preview is a mock, not a screenshot: the sample maze `small-square-loops-31x31` solved, part
//! way through a search, as a heatmap and with a snake on its way to food, with every colour key of the theme named below. Keys a scheme
//! leaves out show their default.

use super::common::exit_with;
use crate::cli::{ColorScheme, ThemePreviewArgs};
use crate::file::parse_maze;
use crate::maze::random::Random;
use crate::maze::{Maze, OPEN, Terrain};
use std::collections::{HashMap, HashSet, VecDeque};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// The sample maze every preview draws, built in so the command works anywhere.
const MAZE: &str = include_str!("../../assets/maze/small-square-loops-31x31.maze");
/// Where previews go unless told otherwise.
const OUT: &str = "docs/assets/themes";

/// How much of mud's or water's own colour shows through a run's mark on it, as the app draws it.
const GROUND_SHOWS: f32 = 90.0 / 255.0;

/// Distance from one cell centre to the next, and a cell's width, in pixels.
const PITCH: f32 = 14.0;
const CELL: f32 = 12.0;
/// The radius of a cell's corners. It leaves a side of half a pitch between them, which [`panel_svg`] counts in.
const ROUND: f32 = 2.5;
const PAD: f32 = 18.0;
const GAP: f32 = 28.0;
const FONT: &str = r#"font-family="Helvetica, Arial, sans-serif""#;

type Cell = (usize, usize);
/// A panel: its title, each cell's colour row by row, and shapes drawn over the cells.
struct Panel {
    title: &'static str,
    cells: Vec<Vec<u32>>,
    overlay: String,
}

/// Writes the preview of `FILE`, or of every built-in theme, and prints each path written.
pub(super) fn run(args: &ThemePreviewArgs) {
    let maze = parse_maze(MAZE).unwrap_or_else(|error| exit_with(&error.to_string()));
    let run = Run::new(&maze);
    let previews: Vec<(String, ColorScheme, PathBuf)> = if let Some(file) = &args.file {
        let scheme = ColorScheme::load(file).unwrap_or_else(|error| exit_with(&error.to_string()));
        // The theme's name key, or the file's name when it sets none.
        let name = Some(scheme.name_key())
            .filter(|key| !key.is_empty())
            .unwrap_or("theme")
            .to_owned();
        let out = match (&args.output, args.here) {
            (_, true) => PathBuf::from(format!("{name}.svg")),
            (Some(path), false) => path.clone(),
            (None, false) => Path::new(OUT).join(format!("{name}.svg")),
        };
        vec![(name, scheme, out)]
    } else {
        let folder = match (&args.output, args.here) {
            (_, true) => PathBuf::from("."),
            (Some(path), false) => path.clone(),
            (None, false) => PathBuf::from(OUT),
        };
        crate::gui::themes::all()
            .iter()
            .map(|(_, scheme)| {
                let name = scheme.name_key().to_owned();
                let out = folder.join(format!("{name}.svg"));
                (name, scheme.clone(), out)
            })
            .collect()
    };
    for (name, scheme, out) in previews {
        if let Some(folder) = out.parent().filter(|folder| !folder.as_os_str().is_empty()) {
            std::fs::create_dir_all(folder)
                .unwrap_or_else(|error| exit_with(&format!("could not make folder '{}': {error}", folder.display())));
        }
        std::fs::write(&out, draw(&name, &scheme, &maze, &run))
            .unwrap_or_else(|error| exit_with(&format!("could not write '{}': {error}", out.display())));
        println!("{}", out.display());
    }
}

/// Every colour key without the `color_` prefix, in the order the legend shows them.
fn colours(scheme: &ColorScheme) -> [(&'static str, u32); 18] {
    [
        ("bg", scheme.color_bg),
        ("block", scheme.color_block),
        ("open", scheme.color_open),
        ("perimeter", scheme.color_perimeter),
        ("path", scheme.color_path),
        ("source", scheme.color_source),
        ("destination", scheme.color_destination),
        ("traversed", scheme.color_traversed),
        ("visiting", scheme.color_visiting),
        ("visiting_peak", scheme.color_visiting_peak),
        ("mud", scheme.color_mud),
        ("water", scheme.color_water),
        ("heat_low", scheme.color_heat_low),
        ("heat_high", scheme.color_heat_high),
        ("snake_head", scheme.color_snake_head),
        ("snake_body", scheme.color_snake_body),
        ("snake_tail", scheme.color_snake_tail),
        ("food", scheme.color_food),
    ]
}

/// A breadth-first search from the first open cell: the order cells are reached, how far each is,
/// the route to the last open cell, and terrain scattered over it.
struct Run {
    start: Cell,
    goal: Cell,
    order: Vec<Cell>,
    distance: HashMap<Cell, usize>,
    route: HashSet<Cell>,
    /// The route in order, start to goal.
    walk: Vec<Cell>,
    terrain: HashMap<Cell, Terrain>,
}

impl Run {
    fn new(maze: &Maze) -> Self {
        let open: Vec<Cell> = (0..maze.rows())
            .flat_map(|r| (0..maze.cols()).map(move |c| (r, c)))
            .filter(|&(r, c)| maze.data[r][c] == OPEN)
            .collect();
        let (start, goal) = (open[0], open[open.len() - 1]);
        let mut order = vec![start];
        let mut parent = HashMap::from([(start, start)]);
        let mut distance = HashMap::from([(start, 0)]);
        let mut queue = VecDeque::from([start]);
        while let Some(cell) = queue.pop_front() {
            for next in neighbours(maze, cell) {
                if let std::collections::hash_map::Entry::Vacant(entry) = parent.entry(next) {
                    entry.insert(cell);
                    distance.insert(next, distance[&cell] + 1);
                    order.push(next);
                    queue.push_back(next);
                }
            }
        }
        let mut walk = vec![goal];
        let mut cell = goal;
        while cell != start {
            cell = parent[&cell];
            walk.push(cell);
        }
        walk.reverse();
        let route: HashSet<Cell> = walk.iter().copied().collect();
        // The same terrain for every theme: the maze's own, and more scattered over it, the route too.
        let mut random = Random::new(7);
        let mut terrain = HashMap::new();
        for &cell in &open {
            let own = maze.terrain(cell.0, cell.1);
            let roll = random.below(100);
            let kind = match own {
                Terrain::Plain if roll < 7 => Terrain::Mud,
                Terrain::Plain if roll < 13 => Terrain::Water,
                Terrain::Plain => continue,
                kind => kind,
            };
            terrain.insert(cell, kind);
        }
        Self {
            start,
            goal,
            order,
            distance,
            route,
            walk,
            terrain,
        }
    }
}

fn neighbours(maze: &Maze, (r, c): Cell) -> impl Iterator<Item = Cell> + '_ {
    [(1, 0), (0, 1), (-1, 0), (0, -1)].into_iter().filter_map(move |(dr, dc)| {
        let (nr, nc) = (r.checked_add_signed(dr)?, c.checked_add_signed(dc)?);
        (nr < maze.rows() && nc < maze.cols() && maze.data[nr][nc] == OPEN).then_some((nr, nc))
    })
}

/// A colour `amount` of the way from `low` to `high`.
fn mix(low: u32, high: u32, amount: f32) -> u32 {
    (0..3).rev().fold(0, |colour, channel| {
        let [a, b] = [low, high].map(|value| ((value >> (channel * 8)) & 0xff) as f32);
        (colour << 8) | (a + (b - a) * amount).round() as u32
    })
}

fn hex(colour: u32) -> String {
    format!("#{colour:06x}")
}

fn draw(name: &str, scheme: &ColorScheme, maze: &Maze, run: &Run) -> String {
    let colours = colours(scheme);
    let colour = |key: &str| colours.iter().find(|(name, _)| *name == key).map_or(0, |(_, value)| *value);
    let panels = panels(maze, run, &colour);
    let (rows, cols) = (maze.rows(), maze.cols());
    let side = cols as f32 * PITCH;
    let panel_top = PAD + 66.0;
    let width = PAD * 2.0 + side * panels.len() as f32 + GAP * (panels.len() - 1) as f32;
    let legend_top = panel_top + rows as f32 * PITCH + 30.0;
    // Seven swatches a row, as many rows as there are colours.
    let legend_rows = colours.len().div_ceil(7) as f32;
    let height = legend_top + legend_rows * 62.0 + PAD - 10.0;
    // Text toward white on a dark background and toward black on a light one, as the app's panels go.
    let ink = if crate::cli::luminance(colour("bg")) >= 0.4 {
        0x000000
    } else {
        0xffffff
    };
    let label = hex(mix(colour("bg"), ink, 0.85));
    let muted = hex(mix(colour("bg"), ink, 0.6));

    let mut svg = String::new();
    let _ = write!(
        svg,
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}">"#
    );
    let _ = write!(svg, r#"<rect width="100%" height="100%" fill="{}"/>"#, hex(colour("bg")));
    text(&mut svg, PAD, PAD + 20.0, name, 22, &label, "start", "bold");
    for (index, panel) in panels.iter().enumerate() {
        let left = PAD + index as f32 * (side + GAP);
        panel_svg(&mut svg, panel, (left, panel_top), colour("perimeter"), &muted);
    }
    legend_svg(&mut svg, &colours, (width, legend_top), (&label, &muted));
    svg.push_str("</svg>\n");
    svg
}

/// The four panels: a solved route, a search part way, a heatmap of distance, and a snake on its way to food.
fn panels(maze: &Maze, run: &Run, colour: &dyn Fn(&str) -> u32) -> [Panel; 4] {
    let (rows, cols) = (maze.rows(), maze.cols());
    // A search stopped part way: the cells it has finished, those waiting, and the newest of those.
    let (done, waiting) = (run.order.len() * 45 / 100, run.order.len() * 52 / 100);
    let traversed: HashSet<Cell> = run.order[..done].iter().copied().collect();
    let frontier: HashSet<Cell> = run.order[done..waiting].iter().copied().collect();
    let newest: HashSet<Cell> = run.order[waiting - 5..waiting].iter().copied().collect();
    let far = run.distance.values().copied().max().unwrap_or(1) as f32;

    let base = |cell: Cell| -> u32 {
        if maze.data[cell.0][cell.1] != OPEN {
            colour("block")
        } else if cell == run.start {
            colour("source")
        } else if cell == run.goal {
            colour("destination")
        } else {
            match run.terrain.get(&cell) {
                Some(Terrain::Mud) => colour("mud"),
                Some(Terrain::Water) => colour("water"),
                _ => colour("open"),
            }
        }
    };
    let ends_or_walls = |cell: Cell| cell == run.start || cell == run.goal || maze.data[cell.0][cell.1] != OPEN;
    // A run's mark on mud or water lets the ground show through, as in the app.
    let on_ground = |cell: Cell, mark: u32| match run.terrain.get(&cell) {
        Some(Terrain::Mud) => mix(mark, colour("mud"), GROUND_SHOWS),
        Some(Terrain::Water) => mix(mark, colour("water"), GROUND_SHOWS),
        _ => mark,
    };
    let solved = |cell: Cell| {
        if run.route.contains(&cell) && !ends_or_walls(cell) {
            on_ground(cell, colour("path"))
        } else {
            base(cell)
        }
    };
    let searching = |cell: Cell| match () {
        _ if ends_or_walls(cell) => base(cell),
        _ if newest.contains(&cell) => on_ground(cell, colour("visiting_peak")),
        _ if frontier.contains(&cell) => on_ground(cell, colour("visiting")),
        _ if traversed.contains(&cell) => on_ground(cell, colour("traversed")),
        _ => base(cell),
    };
    let heatmap = |cell: Cell| {
        if ends_or_walls(cell) {
            base(cell)
        } else {
            let level = run.distance.get(&cell).copied().unwrap_or(0) as f32 / far;
            on_ground(cell, mix(colour("heat_low"), colour("heat_high"), level))
        }
    };
    // A snake part way along the route, drawn as the app draws it moving: one rounded body along the cell centres,
    // thinning and fading from the body's colour to the tail's, a bigger head with eyes, the way on to the food it
    // heads for in the path's colour, and round food with a shine, two pieces out of reach faded into the passages.
    // The cells under the snake and the food show their ground.
    let (body, food, leg, stranded) = snake_on(run);
    let snake = |cell: Cell| {
        if leg.contains(&cell) && !ends_or_walls(cell) {
            on_ground(cell, colour("path"))
        } else {
            base(cell)
        }
    };
    let overlay = snake_shapes(&body, food, &stranded, colour);
    let grid = |paint: &dyn Fn(Cell) -> u32| (0..rows).map(|r| (0..cols).map(|c| paint((r, c))).collect()).collect();
    let panel = |title, cells, overlay| Panel { title, cells, overlay };
    [
        panel("Solved", grid(&solved), String::new()),
        panel("Searching", grid(&searching), String::new()),
        panel("Heatmap", grid(&heatmap), String::new()),
        panel("Snake", grid(&snake), overlay),
    ]
}

/// A snake part way along the walk: its body from the head back, the food it heads for, the way there, and the
/// food out of reach.
fn snake_on(run: &Run) -> (Vec<Cell>, Cell, HashSet<Cell>, Vec<Cell>) {
    let walk = &run.walk;
    let head_at = walk.len() * 55 / 100;
    let body: Vec<Cell> = walk[head_at - walk.len() * 30 / 100..=head_at].iter().rev().copied().collect();
    let food = walk[walk.len() * 80 / 100];
    let leg: HashSet<Cell> = walk[head_at + 1..walk.len() * 80 / 100].iter().copied().collect();
    let stranded: Vec<Cell> = [run.order[run.order.len() * 30 / 100], run.order[run.order.len() * 70 / 100]]
        .into_iter()
        .filter(|cell| !run.route.contains(cell))
        .collect();
    (body, food, leg, stranded)
}

/// One panel at `(left, panel_top)`: its title, a frame, its cells grouped by colour, then its shapes.
fn panel_svg(svg: &mut String, panel: &Panel, (left, panel_top): (f32, f32), perimeter: u32, muted: &str) {
    text(svg, left, PAD + 52.0, panel.title, 15, muted, "start", "bold");
    let _ = write!(
        *svg,
        r#"<rect x="{}" y="{}" width="{}" height="{}" rx="5" fill="none" stroke="{}" stroke-width="2"/>"#,
        left - 3.0,
        panel_top - 3.0,
        panel.cells.first().map_or(0, Vec::len) as f32 * PITCH + 4.0,
        panel.cells.len() as f32 * PITCH + 4.0,
        hex(perimeter),
    );
    // Cells of a colour share a group, so each colour is written once.
    let mut groups: Vec<(u32, Vec<Cell>)> = Vec::new();
    for (r, row) in panel.cells.iter().enumerate() {
        for (c, &fill) in row.iter().enumerate() {
            match groups.iter_mut().find(|(existing, _)| *existing == fill) {
                Some((_, cells)) => cells.push((r, c)),
                None => groups.push((fill, vec![(r, c)])),
            }
        }
    }
    // A cell is the square between its corners, rounded out by its stroke. That square is the unit, so a pitch is two
    // and every place is a whole number, given from the cell before it to stay short.
    let side = CELL - 2.0 * ROUND;
    let _ = write!(
        *svg,
        r#"<g transform="translate({} {}) scale({side})" stroke-width="{:.4}" stroke-linejoin="round">"#,
        left + ROUND,
        panel_top + ROUND,
        2.0 * ROUND / side,
    );
    for (fill, cells) in groups {
        let fill = hex(fill);
        let _ = write!(*svg, r#"<path fill="{fill}" stroke="{fill}" d=""#);
        let (mut row, mut column) = (0, 0);
        for (r, c) in cells {
            let (r, c) = (r as i32 * 2, c as i32 * 2);
            let _ = write!(*svg, "m{} {}h1v1h-1z", c - column, r - row);
            (row, column) = (r, c);
        }
        svg.push_str(r#""/>"#);
    }
    let _ = write!(*svg, r#"</g><g transform="translate({left} {panel_top}) scale({PITCH})">"#);
    svg.push_str(&panel.overlay);
    svg.push_str("</g>");
}

/// A swatch for every colour, seven a row, each with its key and value under it.
fn legend_svg(
    svg: &mut String,
    colours: &[(&str, u32)],
    (width, legend_top): (f32, f32),
    (label, muted): (&str, &str),
) {
    let colour = |key: &str| colours.iter().find(|(name, _)| *name == key).map_or(0, |(_, value)| *value);
    let swatch = (width - PAD * 2.0 - 6.0 * 10.0) / 7.0;
    for (index, (key, _)) in colours.iter().enumerate() {
        let (row, column) = (index / 7, index % 7);
        let x = PAD + column as f32 * (swatch + 10.0);
        let y = legend_top + row as f32 * 62.0;
        let _ = write!(
            *svg,
            r#"<rect x="{x}" y="{y}" width="{swatch}" height="28" rx="4" fill="{}" stroke="{muted}" stroke-width="1"/>"#,
            hex(colour(key)),
        );
        text(svg, x, y + 46.0, &format!("color_{key}"), 12, label, "start", "normal");
        text(svg, x + swatch, y + 46.0, &hex(colour(key)), 12, muted, "end", "normal");
    }
}

/// The snake and its food as shapes over the cells, in cell units: `body` runs head first.
fn snake_shapes(body: &[Cell], food: Cell, stranded: &[Cell], colour: &dyn Fn(&str) -> u32) -> String {
    let middle = CELL / PITCH / 2.0;
    let at = |(r, c): Cell| (c as f32 + middle, r as f32 + middle);
    let last = (body.len() - 1).max(1) as f32;
    // The head its own colour; behind it the body fades from its colour to the tail's, and thins.
    let paint = |part: usize| match part {
        0 => colour("snake_head"),
        _ => mix(colour("snake_body"), colour("snake_tail"), (part as f32 - 1.0) / (last - 1.0).max(1.0)),
    };
    let radius = |part: usize| 0.42 - 0.12 * part as f32 / last;
    let mut svg = String::from(r#"<g class="snake">"#);
    // The food under the snake, round with a shine; out of reach faded most of the way into the passages.
    let pieces = std::iter::once((food, colour("food")))
        .chain(stranded.iter().map(|&cell| (cell, mix(colour("food"), colour("open"), 0.6))));
    for (cell, fill) in pieces {
        let ((x, y), r) = (at(cell), 0.52);
        let _ = write!(svg, r#"<circle cx="{x:.3}" cy="{y:.3}" r="{r}" fill="{}"/>"#, hex(fill));
        let shine = mix(fill, 0xffffff, 0.55);
        let (sx, sy) = (x - 0.35 * r, y - 0.35 * r);
        let _ = write!(svg, r#"<circle cx="{sx:.3}" cy="{sy:.3}" r="{:.3}" fill="{}"/>"#, r * 0.28, hex(shine));
    }
    // Tail first, so the parts nearer the head lie on top: a round joint at each part and a band to the next,
    // its colour turning from one part's to the next's along it, as the app's body does.
    for part in (0..body.len()).rev() {
        let ((x, y), r) = (at(body[part]), radius(part));
        if let Some(&next) = body.get(part + 1) {
            let (nx, ny) = at(next);
            let _ = write!(
                svg,
                r#"<linearGradient id="s{part}" gradientUnits="userSpaceOnUse" x1="{x:.3}" y1="{y:.3}" x2="{nx:.3}" y2="{ny:.3}"><stop stop-color="{}"/><stop offset="1" stop-color="{}"/></linearGradient>"#,
                hex(paint(part)),
                hex(paint(part + 1))
            );
            let _ = write!(
                svg,
                r#"<line x1="{x:.3}" y1="{y:.3}" x2="{nx:.3}" y2="{ny:.3}" stroke="url(#s{part})" stroke-width="{:.3}"/>"#,
                r * 2.0
            );
        }
        let _ = write!(svg, r#"<circle cx="{x:.3}" cy="{y:.3}" r="{r:.3}" fill="{}"/>"#, hex(paint(part)));
    }
    // The head a little bigger, with eyes in the background's colour looking the way it goes.
    let ((x, y), r) = (at(body[0]), 0.48);
    let _ = write!(svg, r#"<circle cx="{x:.3}" cy="{y:.3}" r="{r}" fill="{}"/>"#, hex(colour("snake_head")));
    if let Some(&behind) = body.get(1) {
        let (bx, by) = at(behind);
        let (ax, ay) = (x - bx, y - by);
        let length = ax.hypot(ay).max(f32::EPSILON);
        let (ax, ay) = (ax / length, ay / length);
        let (sx, sy) = (-ay, ax);
        for eye in [-1.0, 1.0] {
            let (ex, ey) = (x + ax * r * 0.35 + sx * eye * r * 0.45, y + ay * r * 0.35 + sy * eye * r * 0.45);
            let _ =
                write!(svg, r#"<circle cx="{ex:.3}" cy="{ey:.3}" r="{:.3}" fill="{}"/>"#, r * 0.18, hex(colour("bg")));
        }
    }
    svg.push_str("</g>");
    svg
}

#[allow(clippy::too_many_arguments)]
fn text(svg: &mut String, x: f32, y: f32, value: &str, size: u32, fill: &str, anchor: &str, weight: &str) {
    let _ = write!(
        svg,
        r#"<text x="{x}" y="{y}" {FONT} font-size="{size}" font-weight="{weight}" fill="{fill}" text-anchor="{anchor}">{value}</text>"#
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The checked-in previews are what the command draws, so they never drift from the themes.
    #[test]
    fn built_in_previews_match_the_checked_in_pictures() {
        let maze = parse_maze(MAZE).unwrap();
        let run = Run::new(&maze);
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join(OUT);
        let mut wanted = Vec::new();
        for (_, scheme) in crate::gui::themes::all() {
            let name = scheme.name_key();
            let drawn = draw(name, scheme, &maze, &run);
            let kept = std::fs::read_to_string(folder.join(format!("{name}.svg"))).unwrap();
            assert!(drawn == kept, "{name}.svg is out of date; run `cargo themes`");
            wanted.push(format!("{name}.svg"));
        }
        let mut found: Vec<String> = std::fs::read_dir(&folder)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .filter(|file| file.ends_with(".svg"))
            .collect();
        wanted.sort();
        found.sort();
        assert_eq!(found, wanted, "stale or missing previews in {OUT}");
    }

    /// A file without a name key is drawn under its own file name.
    #[test]
    fn a_file_without_a_name_is_named_after_itself() {
        let folder = std::env::temp_dir().join(format!("amazeing_preview_{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let file = folder.join("my-scheme.toml");
        let theme =
            std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/theme/fjord.toml")).unwrap();
        let plain: String = theme
            .lines()
            .filter(|line| line.starts_with("color_") || *line == "[colors]")
            .map(|line| format!("{line}\n"))
            .collect();
        std::fs::write(&file, plain).unwrap();
        assert_eq!(ColorScheme::load(&file).unwrap().name_key(), "my-scheme");
        std::fs::write(&file, theme).unwrap();
        assert_eq!(ColorScheme::load(&file).unwrap().name_key(), "fjord");
        std::fs::remove_dir_all(folder).unwrap();
    }
}
