//! Animated GIFs of a solve or a generation, drawn without a window.

use crate::cli::ColorScheme;
use crate::engine::{GenerateOptions, SolveOptions, generation_order, visit_order};
use crate::file::write_bytes;
use crate::maze::{Maze, Node, OPEN};
use crate::raster::Painter;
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

/// A solver spreading from `source`, ending on its route.
pub(crate) fn solve_gif(
    path: &Path,
    maze: &Maze,
    source: Node,
    destination: Node,
    options: &SolveOptions,
    style: &Style,
) -> Result<(), String> {
    let (order, route) = visit_order(maze, source, destination, options);
    let painter = Painter::new(maze.unit_shape, maze.rows(), maze.cols(), style.zoom)?;
    let scheme = style.scheme;
    let perimeter = style.perimeter.then_some(scheme.color_perimeter);
    let count = order.len().min(style.frames.max(1));
    let mut colors = cell_colors(maze, scheme, &[], &vec![]);
    colors[source.row][source.col] = scheme.color_source;
    colors[destination.row][destination.col] = scheme.color_destination;
    let pinned = |node: Node| node == source || node == destination;
    let mut recent: Vec<Node> = vec![];
    encode(path, count, |index| {
        for node in recent.drain(..) {
            colors[node.row][node.col] = scheme.color_traversed;
        }
        if index < count {
            recent.extend(order[group(order.len(), count, index)].iter().copied().filter(|&n| !pinned(n)));
            for node in &recent {
                colors[node.row][node.col] = scheme.color_visiting;
            }
        } else {
            for node in route.iter().filter(|&&node| !pinned(node)) {
                colors[node.row][node.col] = scheme.color_path;
            }
        }
        painter.draw(&colors, scheme.color_bg, perimeter)
    })
}

/// A maze being generated from the blank grid `blank`. Returns the finished maze.
pub(crate) fn generation_gif(
    path: &Path,
    blank: &Maze,
    sources: &[Node],
    destination: Option<Node>,
    options: &GenerateOptions,
    style: &Style,
) -> Result<Maze, String> {
    let mut maze = blank.clone();
    let order = generation_order(&mut maze, sources, destination, options);
    let painter = Painter::new(maze.unit_shape, maze.rows(), maze.cols(), style.zoom)?;
    let scheme = style.scheme;
    let perimeter = style.perimeter.then_some(scheme.color_perimeter);
    let count = order.len().min(style.frames.max(1));
    let mut colors = cell_colors(blank, scheme, &[], &vec![]);
    let mut recent: Vec<Node> = vec![];
    encode(path, count, |index| {
        for node in recent.drain(..) {
            colors[node.row][node.col] = if maze[node] == OPEN { scheme.color_open } else { scheme.color_block };
        }
        if index < count {
            recent.extend_from_slice(&order[group(order.len(), count, index)]);
            for node in &recent {
                colors[node.row][node.col] = scheme.color_visiting;
            }
            painter.draw(&colors, scheme.color_bg, perimeter)
        } else {
            painter.draw(&cell_colors(&maze, scheme, &[], &vec![]), scheme.color_bg, perimeter)
        }
    })?;
    Ok(maze)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::DEFAULT_WEIGHT;
    use crate::engine::{GeneratorKind, SolverKind, blank_maze};
    use crate::maze::heuristics::manhattan_heuristic;
    use crate::maze::node::WeightDirection;
    use crate::maze::{NodeFactory, UnitShape};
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
    fn gifs_respect_the_frame_limit_and_repeat_for_a_seed() {
        let folder = std::env::temp_dir().join(format!("amazeing-gif-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let scheme = ColorScheme::default();
        let style = Style {
            scheme: &scheme,
            zoom: 0.25,
            perimeter: true,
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
        let (a, b) = (folder.join("a.gif"), folder.join("b.gif"));
        let maze = generation_gif(&a, &blank, &[node(4, 4)], None, &options, &style).unwrap();
        generation_gif(&b, &blank, &[node(4, 4)], None, &options, &style).unwrap();
        assert_eq!(std::fs::read(&a).unwrap(), std::fs::read(&b).unwrap());
        assert_eq!(frames(&a).len(), 7);
        let mut direct = blank.clone();
        crate::engine::generate_maze(&mut direct, &[node(4, 4)], None, &options);
        assert_eq!(maze.data, direct.data);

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
        std::fs::remove_dir_all(folder).unwrap();
    }
}
