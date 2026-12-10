//! Draws a preview of every built-in theme for `docs/themes.md`.
//!
//! Each preview is a mock, not a screenshot: the sample maze `small-square-loops-31x31` solved, part
//! way through a search and as a heatmap, with every colour key of the theme named below. Keys a theme
//! leaves out show their default.
//!
//! Run from the repository root, for every theme or only those named:
//!
//! ```sh
//! cargo run --example theme_previews [NAME ...]
//! ```

use amazeing::maze::random::Random;
use amazeing::maze::{Maze, OPEN, Terrain, UnitShape};
use std::collections::{HashMap, HashSet, VecDeque};
use std::fmt::Write as _;
use std::path::Path;

const SCHEMES: &str = "assets/scheme";
const MAZE: &str = "assets/maze/included/small-square-loops-31x31.maze";
const OUT: &str = "docs/images/themes";

/// Every colour key, in the order the legend shows them. Each built-in theme sets all of them.
const KEYS: [&str; 14] = [
    "bg",
    "block",
    "open",
    "perimeter",
    "path",
    "source",
    "destination",
    "traversed",
    "visiting",
    "visiting_peak",
    "mud",
    "water",
    "heat_low",
    "heat_high",
];

/// How much of mud's or water's own colour shows through a run's mark on it, as the app draws it.
const GROUND_SHOWS: f32 = 90.0 / 255.0;

/// Distance from one cell centre to the next, and a cell's width, in pixels.
const PITCH: f32 = 14.0;
const CELL: f32 = 12.0;
const PAD: f32 = 18.0;
const GAP: f32 = 28.0;
const FONT: &str = r#"font-family="Helvetica, Arial, sans-serif""#;

type Cell = (usize, usize);

fn main() {
    let mut names: Vec<String> = std::env::args().skip(1).collect();
    if names.is_empty() {
        names = std::fs::read_dir(SCHEMES)
            .expect("run from the repository root")
            .filter_map(|entry| entry.ok()?.path().file_stem()?.to_str().map(str::to_owned))
            .collect();
        names.sort();
    }
    let maze = read_maze(Path::new(MAZE));
    let run = Run::new(&maze);
    std::fs::create_dir_all(OUT).expect("the output folder can be made");
    for name in names {
        let text = std::fs::read_to_string(Path::new(SCHEMES).join(format!("{name}.toml")))
            .unwrap_or_else(|error| panic!("no theme {name}: {error}"));
        let colours = read_scheme(&text);
        let out = Path::new(OUT).join(format!("{name}.svg"));
        std::fs::write(&out, draw(&name, &colours, &maze, &run)).expect("the preview can be written");
        println!("{}", out.display());
    }
}

/// A `.maze` file: the shape's name, then one row of cell values per line, with `2` for mud and `3`
/// for water.
fn read_maze(path: &Path) -> Maze {
    let text = std::fs::read_to_string(path).expect("the sample maze is there");
    let rows: Vec<Vec<i8>> = text
        .lines()
        .skip(1)
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            line.split_whitespace()
                .map(|value| value.parse().expect("a cell value"))
                .collect()
        })
        .collect();
    let data = rows
        .iter()
        .map(|row| row.iter().map(|&value| value.min(OPEN)).collect())
        .collect();
    let mut maze = Maze::from(UnitShape::Square, data);
    for (r, row) in rows.iter().enumerate() {
        for (c, &value) in row.iter().enumerate() {
            match value {
                2 => maze.set_terrain(r, c, Terrain::Mud),
                3 => maze.set_terrain(r, c, Terrain::Water),
                _ => {}
            }
        }
    }
    maze
}

/// The theme's colours by key without the `color_` prefix.
fn read_scheme(text: &str) -> HashMap<&'static str, u32> {
    let table: toml::Table = toml::from_str(text).expect("a valid scheme file");
    KEYS.iter()
        .map(|&key| {
            let value = table.get(&format!("color_{key}")).and_then(toml::Value::as_integer);
            (key, value.unwrap_or_else(|| panic!("the scheme has no color_{key}")) as u32)
        })
        .collect()
}

/// A breadth-first search from the first open cell: the order cells are reached, how far each is,
/// the route to the last open cell, and terrain scattered over it.
struct Run {
    start: Cell,
    goal: Cell,
    order: Vec<Cell>,
    distance: HashMap<Cell, usize>,
    route: HashSet<Cell>,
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
        let mut route = HashSet::from([goal]);
        let mut cell = goal;
        while cell != start {
            cell = parent[&cell];
            route.insert(cell);
        }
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

/// A colour's relative luminance, as WCAG defines it.
fn luminance(colour: u32) -> f32 {
    let linear = |channel: u32| {
        let value = ((colour >> channel) & 0xff) as f32 / 255.0;
        if value <= 0.04045 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(16) + 0.7152 * linear(8) + 0.0722 * linear(0)
}

fn hex(colour: u32) -> String {
    format!("#{colour:06x}")
}

fn draw(name: &str, colours: &HashMap<&str, u32>, maze: &Maze, run: &Run) -> String {
    let colour = |key: &str| colours[key];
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
    let panels: [(&str, &dyn Fn(Cell) -> u32); 3] =
        [("Solved", &solved), ("Searching", &searching), ("Heatmap", &heatmap)];

    let side = cols as f32 * PITCH;
    let panel_top = PAD + 66.0;
    let width = PAD * 2.0 + side * 3.0 + GAP * 2.0;
    let legend_top = panel_top + rows as f32 * PITCH + 30.0;
    let height = legend_top + 2.0 * 62.0 + PAD - 10.0;
    // Text toward white on a dark background and toward black on a light one, as the app's panels go.
    let ink = if luminance(colour("bg")) >= 0.4 { 0x000000 } else { 0xffffff };
    let label = hex(mix(colour("bg"), ink, 0.85));
    let muted = hex(mix(colour("bg"), ink, 0.6));

    let mut svg = String::new();
    let _ = write!(
        svg,
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}">"#
    );
    // One cell, drawn once and placed everywhere, in cell units so the places stay short.
    let (size, round) = (CELL / PITCH, 2.5 / PITCH);
    let _ = write!(svg, r#"<defs><rect id="c" width="{size}" height="{size}" rx="{round}"/></defs>"#);
    let _ = write!(svg, r#"<rect width="100%" height="100%" fill="{}"/>"#, hex(colour("bg")));
    text(&mut svg, PAD, PAD + 20.0, name, 22, &label, "start", "bold");
    for (index, (title, paint)) in panels.iter().enumerate() {
        let left = PAD + index as f32 * (side + GAP);
        text(&mut svg, left, PAD + 52.0, title, 15, &muted, "start", "bold");
        let _ = write!(
            svg,
            r#"<rect x="{}" y="{}" width="{}" height="{}" rx="5" fill="none" stroke="{}" stroke-width="2"/>"#,
            left - 3.0,
            panel_top - 3.0,
            side + 4.0,
            rows as f32 * PITCH + 4.0,
            hex(colour("perimeter")),
        );
        // Cells of a colour share a group, so each colour is written once.
        let mut groups: Vec<(u32, Vec<Cell>)> = Vec::new();
        for r in 0..rows {
            for c in 0..cols {
                let fill = paint((r, c));
                match groups.iter_mut().find(|(existing, _)| *existing == fill) {
                    Some((_, cells)) => cells.push((r, c)),
                    None => groups.push((fill, vec![(r, c)])),
                }
            }
        }
        let _ = write!(svg, r#"<g transform="translate({left} {panel_top}) scale({PITCH})">"#);
        for (fill, cells) in groups {
            let _ = write!(svg, r#"<g fill="{}">"#, hex(fill));
            for (r, c) in cells {
                let _ = write!(svg, r##"<use href="#c" x="{c}" y="{r}"/>"##);
            }
            svg.push_str("</g>");
        }
        svg.push_str("</g>");
    }
    let swatch = (width - PAD * 2.0 - 6.0 * 10.0) / 7.0;
    for (index, key) in KEYS.iter().enumerate() {
        let (row, column) = (index / 7, index % 7);
        let x = PAD + column as f32 * (swatch + 10.0);
        let y = legend_top + row as f32 * 62.0;
        let _ = write!(
            svg,
            r#"<rect x="{x}" y="{y}" width="{swatch}" height="28" rx="4" fill="{}" stroke="{muted}" stroke-width="1"/>"#,
            hex(colour(key)),
        );
        text(&mut svg, x, y + 46.0, &format!("color_{key}"), 12, &label, "start", "normal");
        text(&mut svg, x + swatch, y + 46.0, &hex(colour(key)), 12, &muted, "end", "normal");
    }
    svg.push_str("</svg>\n");
    svg
}

#[allow(clippy::too_many_arguments)]
fn text(svg: &mut String, x: f32, y: f32, value: &str, size: u32, fill: &str, anchor: &str, weight: &str) {
    let _ = write!(
        svg,
        r#"<text x="{x}" y="{y}" {FONT} font-size="{size}" font-weight="{weight}" fill="{fill}" text-anchor="{anchor}">{value}</text>"#
    );
}
