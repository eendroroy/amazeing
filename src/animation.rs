//! Animated GIFs of a solve, drawn without a window.

use crate::cli::ColorScheme;
use crate::engine::{SolveOptions, step_heads, visit_order};
use crate::file::write_bytes;
use crate::maze::{Maze, Node};
use crate::raster::{Painter, rgb};
use crate::svg::cell_colors;
use image::codecs::gif::{GifEncoder, Repeat};
use image::{Delay, Frame, RgbImage, buffer::ConvertBuffer};
use std::io;
use std::path::Path;

/// How a GIF is drawn.
pub(crate) struct Style<'a> {
    pub(crate) scheme: &'a ColorScheme,
    pub(crate) zoom: f32,
    pub(crate) perimeter: bool,
    pub(crate) thin_walls: bool,
    /// How thick thin walls are, in pixels at zoom 1.
    pub(crate) wall_width: f32,
    /// Most frames to write; steps are grouped to fit.
    pub(crate) frames: usize,
}

const FRAME_MS: u32 = 50;
/// The finished picture is held longer.
const LAST_FRAME_MS: u32 = 2000;

/// Writes `count + 1` frames: `draw(i)` for each group and then `draw(count)` held longer.
fn encode(path: &Path, count: usize, mut draw: impl FnMut(usize) -> RgbImage) -> Result<(), String> {
    let mut encoded = || {
        let mut bytes = vec![];
        let mut encoder = GifEncoder::new_with_speed(&mut bytes, 10);
        encoder.set_repeat(Repeat::Infinite).map_err(io::Error::other)?;
        for index in 0..=count {
            let ms = if index == count { LAST_FRAME_MS } else { FRAME_MS };
            let frame = Frame::from_parts(draw(index).convert(), 0, 0, Delay::from_numer_denom_ms(ms, 1));
            encoder.encode_frame(frame).map_err(io::Error::other)?;
        }
        drop(encoder);
        write_bytes(path, &bytes)
    };
    encoded().map_err(|error: io::Error| format!("could not write '{}': {error}", path.display()))
}

/// The cells of group `index` when `total` steps are spread over `count` groups.
fn group(total: usize, count: usize, index: usize) -> std::ops::Range<usize> {
    total * index / count..total * (index + 1) / count
}

/// One run being drawn: its colours, the steps it has left to show, and its route.
struct Lane<'a> {
    scheme: &'a ColorScheme,
    steps: Vec<Node>,
    route: Vec<Node>,
    colors: Vec<Vec<u32>>,
    recent: Vec<Node>,
    ends: (Node, Node),
    routed: bool,
}

impl<'a> Lane<'a> {
    fn new(
        maze: &Maze,
        (source, destination): (Node, Node),
        steps: Vec<Node>,
        route: Vec<Node>,
        scheme: &'a ColorScheme,
    ) -> Self {
        let mut colors = cell_colors(maze, scheme, &[], &vec![]);
        colors[source.row][source.col] = scheme.color_source;
        colors[destination.row][destination.col] = scheme.color_destination;
        Self {
            scheme,
            steps,
            route,
            colors,
            recent: vec![],
            ends: (source, destination),
            routed: false,
        }
    }

    fn pinned(&self, node: Node) -> bool {
        node == self.ends.0 || node == self.ends.1
    }

    /// Shows the steps in `range` as the trail's head; once the steps have run out, the route.
    fn show(&mut self, range: std::ops::Range<usize>) {
        let scheme = self.scheme;
        for node in self.recent.drain(..) {
            self.colors[node.row][node.col] = scheme.color_traversed;
        }
        let len = self.steps.len();
        if range.start < len {
            let reached = self.steps[range.start..range.end.min(len)].iter().copied();
            let reached: Vec<Node> = reached.filter(|&node| !self.pinned(node)).collect();
            for node in &reached {
                self.colors[node.row][node.col] = scheme.color_visiting;
            }
            self.recent = reached;
        } else if !self.routed {
            self.routed = true;
            for &node in &self.route {
                if !self.pinned(node) {
                    self.colors[node.row][node.col] = scheme.color_path;
                }
            }
        }
    }
}

/// How many lanes sit side by side, as the app lays out a race.
pub(crate) fn columns(lanes: usize) -> usize {
    match lanes {
        0 | 1 => 1,
        2..=4 => 2,
        _ => 3,
    }
}

/// Pixels between lanes.
const GAP: u32 = 4;

/// Runs side by side, every one taking the same number of steps per frame and holding its route once
/// it is done; `steps` and `route` per lane. Lanes go left to right, then down.
fn lanes_gif(
    path: &Path,
    maze: &Maze,
    ends: (Node, Node),
    runs: Vec<(Vec<Node>, Vec<Node>)>,
    style: &Style,
) -> Result<(), String> {
    let scheme = style.scheme;
    let mut painter = Painter::new(maze.unit_shape, maze.rows(), maze.cols(), style.zoom)?;
    if style.thin_walls {
        painter = painter.with_thin_walls(maze, scheme.color_block, style.wall_width);
    }
    let perimeter = style.perimeter.then_some(scheme.color_perimeter);
    let total = runs.iter().map(|(steps, _)| steps.len()).max().unwrap_or(0);
    let count = total.min(style.frames.max(1));
    let columns = columns(runs.len());
    let rows = runs.len().div_ceil(columns);
    let mut lanes: Vec<Lane> = runs
        .into_iter()
        .map(|(steps, route)| Lane::new(maze, ends, steps, route, scheme))
        .collect();
    encode(path, count, |index| {
        let range = if index < count { group(total, count, index) } else { total..total };
        let mut images = lanes.iter_mut().map(|lane| {
            lane.show(range.clone());
            painter.draw(&lane.colors, scheme.color_bg, perimeter)
        });
        if columns == 1 && rows == 1 {
            return images.next().expect("a lane");
        }
        let images: Vec<RgbImage> = images.collect();
        let (width, height) = images[0].dimensions();
        let (across, down) = (columns as u32, rows as u32);
        let size = |n: u32, side: u32| n * side + (n - 1) * GAP;
        let mut tiled = RgbImage::from_pixel(size(across, width), size(down, height), rgb(scheme.color_perimeter));
        for (index, image) in images.iter().enumerate() {
            let (column, row) = (index as u32 % across, index as u32 / across);
            let (x, y) = (column * (width + GAP), row * (height + GAP));
            image::imageops::replace(&mut tiled, image, x.into(), y.into());
        }
        // Places no lane fills are background, not dividers.
        for index in images.len()..(columns * rows) {
            let (column, row) = (index as u32 % across, index as u32 / across);
            let blank = RgbImage::from_pixel(width, height, rgb(scheme.color_bg));
            image::imageops::replace(
                &mut tiled,
                &blank,
                (column * (width + GAP)).into(),
                (row * (height + GAP)).into(),
            );
        }
        tiled
    })
}

/// A solver spreading from `source`, ending on its route.
pub(crate) fn solve_gif(
    path: &Path,
    maze: &Maze,
    source: Node,
    destination: Node,
    options: &SolveOptions,
    style: &Style,
) -> Result<(), String> {
    let run = visit_order(maze, source, destination, options);
    lanes_gif(path, maze, (source, destination), vec![run], style)
}

/// Solvers raced from `source`, side by side in the order given, each taking one step at a time.
pub(crate) fn race_gif(
    path: &Path,
    maze: &Maze,
    source: Node,
    destination: Node,
    solvers: &[SolveOptions],
    style: &Style,
) -> Result<(), String> {
    let runs = solvers
        .iter()
        .map(|options| step_heads(maze, source, destination, options))
        .collect();
    lanes_gif(path, maze, (source, destination), runs, style)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::DEFAULT_WEIGHT;
    use crate::engine::{GenerateOptions, GeneratorKind, SolverKind, blank_maze};
    use crate::maze::heuristics::manhattan_heuristic;
    use crate::maze::node::WeightDirection;
    use crate::maze::{NodeFactory, OPEN, UnitShape};
    use image::AnimationDecoder;
    use image::codecs::gif::GifDecoder;
    use std::fs::File;
    use std::io::BufReader;

    fn frames(path: &Path) -> Vec<Frame> {
        let decoder = GifDecoder::new(BufReader::new(File::open(path).unwrap())).unwrap();
        decoder.into_frames().collect_frames().unwrap()
    }

    #[test]
    fn groups_cover_every_step_once() {
        for (total, count) in [(10, 3), (3, 3), (100, 7)] {
            let all: Vec<usize> = (0..count).flat_map(|i| group(total, count, i)).collect();
            assert_eq!(all, (0..total).collect::<Vec<_>>());
        }
    }

    #[test]
    fn gifs_respect_the_frame_limit() {
        let folder = std::env::temp_dir().join(format!("amazeing-gif-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let scheme = ColorScheme::default();
        let style = Style {
            scheme: &scheme,
            zoom: 0.25,
            perimeter: true,
            thin_walls: false,
            wall_width: crate::geometry::walls::WALL_WIDTH,
            frames: 6,
        };
        let blank = blank_maze(UnitShape::Square, 9, 9, 1.0);
        let node = |r, c| NodeFactory::new(9, 9).at(r, c).unwrap();
        let options = GenerateOptions {
            generator: GeneratorKind::Dfs,
            heuristic: manhattan_heuristic,
            jumble_factor: 0,
            weight_direction: WeightDirection::Forward,
            max_extra_cycles: 1,
            braid: 0,
            sparse: 0,
            terrain: 0,
            mix: 50,
            seed: 4,
            routes: Default::default(),
        };
        let a = folder.join("a.gif");
        let mut maze = blank.clone();
        crate::engine::generate_maze(&mut maze, &[node(4, 4)], None, &options);

        let open: Vec<Node> = (0..81).map(|i| node(i / 9, i % 9)).filter(|&n| maze[n] == OPEN).collect();
        let solve = SolveOptions {
            solver: SolverKind::Bfs,
            heuristic: manhattan_heuristic,
            weight: DEFAULT_WEIGHT,
            all_paths: false,
            max_paths: 0,
            heatmap: None,
        };
        solve_gif(&a, &maze, open[0], open[open.len() - 1], &solve, &style).unwrap();
        let drawn = frames(&a);
        assert!((2..=7).contains(&drawn.len()));
        assert_ne!(drawn[0].buffer(), drawn[drawn.len() - 1].buffer());
        assert!(solve_gif(&folder.join("no/where.gif"), &maze, open[0], open[1], &solve, &style).is_err());

        // A race of three lays two lanes across and two down, with one place left blank.
        let b = folder.join("b.gif");
        let solvers =
            [SolverKind::Bfs, SolverKind::Dfs, SolverKind::AStar].map(|solver| SolveOptions { solver, ..solve });
        race_gif(&b, &maze, open[0], open[open.len() - 1], &solvers, &style).unwrap();
        let raced = frames(&b);
        let (width, height) = drawn[0].buffer().dimensions();
        assert_eq!(raced[0].buffer().dimensions(), (2 * width + GAP, 2 * height + GAP));
        assert!((2..=7).contains(&raced.len()));
        let last = raced[raced.len() - 1].buffer();
        let corner = last.get_pixel(width + GAP + 1, height + GAP + 1);
        let bg = rgb(scheme.color_bg);
        assert_eq!(corner.0[..3], bg.0, "the empty place is background");
        // Each lane ends on its route, and lanes are split by the perimeter colour.
        let near = |pixel: &image::Rgba<u8>, color: u32| {
            let want = rgb(color).0;
            (0..3).all(|i| pixel.0[i].abs_diff(want[i]) <= 12)
        };
        for (column, row) in [(0, 0), (1, 0), (0, 1)] {
            let (x0, y0) = (column * (width + GAP), row * (height + GAP));
            let tile = (x0..x0 + width).flat_map(|x| (y0..y0 + height).map(move |y| (x, y)));
            assert!(
                tile.into_iter().any(|(x, y)| near(last.get_pixel(x, y), scheme.color_path)),
                "lane at {column},{row}"
            );
        }
        assert!((0..height).all(|y| near(last.get_pixel(width + 1, y), scheme.color_perimeter)));
        std::fs::remove_dir_all(folder).unwrap();
    }
}
