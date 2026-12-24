//! Animated GIFs of a solve or a generation, drawn without a window.

use crate::cli::{ArgEffect, ColorScheme};
use crate::engine::{
    GenerateOptions, Generation, Mark, Marks, Progress, Selection, SolveOptions, step_heads, visit_order,
};
use crate::file::write_bytes;
use crate::geometry::Point;
use crate::geometry::centres::Seam;
use crate::gui::effects::{
    self, MOST_PULSES, PULSE_GAP, PULSE_SECONDS, Sizes, Tints, color_effect, flow, flow_band, least_kept, left_behind,
    recent, ring, torchlight, trail, trail_haste, unreached,
};
use crate::maze::Terrain;
use crate::maze::steps::SHOWN_DEPTH;
use crate::maze::{Maze, Node, OPEN};
use crate::raster::{Painter, rgb};
use crate::svg::{cell_colors, on_ground};
use image::RgbImage;
use std::path::Path;

mod encode;
mod lane;

use encode::*;
use lane::*;

/// How a GIF is drawn.
/// Why a GIF could not be written; worded in `gui/errors.rs`.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum GifError {
    /// Its frames cannot be drawn.
    Picture(crate::raster::PictureError),
    /// The maze's recipe no longer makes a maze.
    NotRemade,
    /// The generation stopped without a maze.
    Stopped,
    /// A frame wider or taller than a GIF holds.
    TooWide(u32),
    /// The file could not be written.
    Write { path: std::path::PathBuf, error: String },
}

impl From<crate::raster::PictureError> for GifError {
    fn from(error: crate::raster::PictureError) -> Self {
        Self::Picture(error)
    }
}

pub(crate) struct Style<'a> {
    pub(crate) scheme: &'a ColorScheme,
    pub(crate) zoom: f32,
    pub(crate) perimeter: bool,
    /// Bars marking passages across a wrapped grid's joined edges.
    pub(crate) seam_marks: bool,
    pub(crate) thin_walls: bool,
    pub(crate) walls_only: bool,
    /// How thick thin walls are, in pixels at zoom 1.
    pub(crate) wall_width: f32,
    /// Most frames to write; steps are grouped to fit.
    pub(crate) frames: usize,
    pub(crate) effects: GifEffects,
}

/// The effects a GIF draws, sized from the picture's shorter side. Their time follows the frames,
/// not the clock, so the same maze and settings always give the same GIF.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct GifEffects {
    /// Cells fade toward the background away from each run's newest cell.
    pub(crate) torch: bool,
    /// Rings of light and shade from newly reached cells; a GIF draws rings that push as colour.
    pub(crate) ripple: bool,
    /// Newly reached cells keep a fading glow in the accent.
    pub(crate) trail: bool,
    /// Cells not reached yet sit dimmed until the run ends.
    pub(crate) reveal: bool,
    /// A bright band runs once along each route after the run.
    pub(crate) flow: bool,
    /// Cells a run is done with that still have an unreached open cell beside them turn lighter
    /// or darker than their own colour, breathing unless Calm holds them still.
    pub(crate) frontier: Option<Breath>,
    /// Cells a run is done with turn a muted grey.
    pub(crate) backtrack: bool,
    /// A soft halo around the start and the goal, breathing unless Calm holds it still.
    pub(crate) beacon: Option<Breath>,
    pub(crate) strength: f32,
    /// The colour the trail and the band tint toward.
    pub(crate) accent: u32,
    /// The least of its own colour a cell keeps under Reveal and Torch together.
    pub(crate) least_kept: f32,
}

/// How Beacon's halo and Frontier's doors move.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Breath {
    /// Steady, under Calm.
    Still,
    /// Breathing slowly.
    Slow,
}

impl Default for GifEffects {
    fn default() -> Self {
        Self {
            torch: false,
            ripple: false,
            trail: false,
            reveal: false,
            flow: false,
            frontier: None,
            backtrack: false,
            beacon: None,
            strength: 1.0,
            accent: 0,
            least_kept: 0.0,
        }
    }
}

impl GifEffects {
    /// From effect names, as presets and `--effects` give them. A GIF draws the torch, the ripples
    /// as colour, Trail, Reveal, Flow, Frontier and Backtrack; Calm leaves out the ripples and Flow,
    /// and Pop, which moves cells, is left out.
    pub(crate) fn from_names(names: &[ArgEffect], strength: f32, scheme: &ColorScheme) -> Self {
        let has = |name| names.contains(&name);
        let calm = has(ArgEffect::Calm);
        Self {
            torch: has(ArgEffect::Torch),
            ripple: has(ArgEffect::Ripple) && !calm,
            trail: has(ArgEffect::Trail),
            reveal: has(ArgEffect::Reveal),
            flow: has(ArgEffect::Flow) && !calm,
            frontier: has(ArgEffect::Frontier).then_some(if calm { Breath::Still } else { Breath::Slow }),
            backtrack: has(ArgEffect::Backtrack),
            beacon: has(ArgEffect::Beacon).then_some(if calm { Breath::Still } else { Breath::Slow }),
            strength,
            accent: accent(scheme),
            least_kept: [scheme.color_open, scheme.color_mud, scheme.color_water]
                .map(|passage| {
                    let [r, g, b] = channels(passage);
                    let [wall_r, wall_g, wall_b] = channels(scheme.color_block);
                    least_kept([r, g, b, 255], [wall_r, wall_g, wall_b, 255], channels(scheme.color_bg))
                })
                .into_iter()
                .fold(0.0, f32::max),
        }
    }

    pub(crate) fn any(&self) -> bool {
        self.torch
            || self.ripple
            || self.trail
            || self.reveal
            || self.flow
            || self.frontier.is_some()
            || self.backtrack
            || self.beacon.is_some()
    }
}

const FRAME_MS: u32 = 50;
/// Seconds of the effects' time per frame.
const FRAME_SECONDS: f32 = FRAME_MS as f32 / 1000.0;
/// The finished picture is held longer.
const LAST_FRAME_MS: u32 = 2000;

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

/// The painter of every frame, with the marks and walls `style` asks for.
fn painter_for(maze: &Maze, style: &Style) -> Result<Painter, GifError> {
    let block = style.scheme.color_block;
    let mut painter = Painter::new(maze.unit_shape, maze.rows(), maze.cols(), style.zoom)?.with_stairs(maze);
    if style.seam_marks {
        painter = painter.with_seam_stubs(maze);
    }
    Ok(if style.walls_only {
        painter.with_walls_only(maze, style.wall_width)
    } else if style.thin_walls {
        painter.with_thin_walls(maze, block, style.wall_width)
    } else {
        painter.with_bridges(maze, block)
    })
}

/// Pictures of one size in one, `across` to a row, with dividers between them.
fn tiled(images: &[RgbImage], across: u32, scheme: &ColorScheme) -> RgbImage {
    let (width, height) = images[0].dimensions();
    let down = (images.len() as u32).div_ceil(across);
    let size = |n: u32, side: u32| n * side + (n - 1) * GAP;
    let mut tiled = RgbImage::from_pixel(size(across, width), size(down, height), rgb(scheme.color_perimeter));
    // Places no lane fills are background, not dividers.
    let blank = RgbImage::from_pixel(width, height, rgb(scheme.color_bg));
    let filled = images.iter().chain(std::iter::repeat(&blank));
    for (index, image) in (0..across * down).zip(filled) {
        let (x, y) = (index % across * (width + GAP), index / across * (height + GAP));
        image::imageops::replace(&mut tiled, image, x.into(), y.into());
    }
    tiled
}

/// Runs side by side, every one taking the same number of steps per frame and holding its route once
/// it is done; `steps` and `route` per lane. Lanes go left to right, then down.
fn lanes_gif(
    path: &Path,
    maze: &Maze,
    ends: (Node, Node),
    runs: Vec<(Vec<Node>, Vec<Node>)>,
    style: &Style,
) -> Result<(), GifError> {
    let scheme = style.scheme;
    let painter = painter_for(maze, style)?;
    let perimeter = style.perimeter.then_some(scheme.color_perimeter);
    let total = runs.iter().map(|(steps, _)| steps.len()).max().unwrap_or(0);
    let columns = columns(runs.len());
    let rows = runs.len().div_ceil(columns);
    let mut lanes: Vec<Lane> = runs
        .into_iter()
        .map(|(steps, route)| Lane::new(maze, ends, steps, route, scheme))
        .collect();
    let chosen = style.effects;
    let (width, height) = painter.size();
    let scene = Scene {
        centres: painter.centres(),
        seam: painter.seam(maze),
        sizes: Sizes::new(width.min(height) as f32, painter.cell_size(), chosen.strength),
        background: scheme.color_bg,
        pace: 0.0,
    };
    lanes.iter_mut().for_each(|lane| lane.place_route());
    // With Flow, frames after the run let the band cross the longest route from start to goal, at
    // the run's pace, as far as a quarter of the frames allow.
    let longest = lanes.iter().map(|lane| lane.route.len()).max().unwrap_or(0) as f32;
    let flowing = |per_frame: f32| {
        let crossing = (longest + flow_band(longest)) / per_frame.max(f32::EPSILON);
        if chosen.flow && longest > 0.0 {
            (crossing.ceil() as usize).min(style.frames / 4)
        } else {
            0
        }
    };
    let steps = total.min(style.frames.saturating_sub(flowing(1.0)).max(1));
    let per_frame = (total as f32 / steps as f32).max(1.0);
    let steps = total.min(style.frames.saturating_sub(flowing(per_frame)).max(1));
    let count = steps + flowing(per_frame);
    let scene = Scene {
        pace: per_frame / FRAME_SECONDS,
        ..scene
    };
    encode(path, count, |index| {
        let range = if index < steps { group(total, steps, index) } else { total..total };
        let mut images = lanes.iter_mut().map(|lane| {
            lane.show(range.clone(), index);
            // The last frame, held, shows the routes plainly.
            if chosen.any() && index < count {
                let light = lane.light(index, &chosen, &scene);
                let colors = lane.lit(index, &chosen, &scene, &light);
                // Thin walls take the light and the ripples, as the app draws them.
                let wall = |at, plain| {
                    let [r, g, b] = channels(plain);
                    light.colour(at, [r, g, b, 255], &scene.sizes)
                };
                if style.walls_only {
                    painter.draw(&colors, scheme.color_bg, perimeter)
                } else {
                    painter.draw_lit(&colors, scheme.color_bg, perimeter, wall)
                }
            } else {
                painter.draw(&lane.colors, scheme.color_bg, perimeter)
            }
        });
        if columns == 1 && rows == 1 {
            return images.next().expect("a lane");
        }
        tiled(&images.collect::<Vec<_>>(), columns as u32, scheme)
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
) -> Result<(), GifError> {
    let run = visit_order(maze, source, destination, options);
    lanes_gif(path, maze, (source, destination), vec![run], style)
}

/// A maze being made from `blank`, as a watched generation shows it: walkers carving from the
/// selection's starts, then the finished maze with its `ends` held. Wall-only geometry follows
/// carved cells; other generation effects retain the existing plain rendering.
pub(crate) fn generation_gif(
    path: &Path,
    blank: &Maze,
    selection: &Selection,
    options: GenerateOptions,
    ends: (&[Node], Option<Node>),
    style: &Style,
) -> Result<(), GifError> {
    let scheme = style.scheme;
    let mut run = Generation::default();
    if !run.start(blank.clone(), selection, options) {
        return Err(GifError::NotRemade);
    }
    let mut steps: Vec<Marks> = vec![];
    let made = loop {
        let (marks, progress) = run.poll(1, selection);
        if !marks.is_empty() {
            steps.push(marks);
        }
        match progress {
            Progress::Running => {}
            Progress::Finished(made) => break made,
            Progress::Failed => return Err(GifError::Stopped),
        }
    };
    let painter = Painter::new(blank.unit_shape, blank.rows(), blank.cols(), style.zoom)?;
    let perimeter = style.perimeter.then_some(scheme.color_perimeter);
    let pin = |colors: &mut Vec<Vec<u32>>, sources: &[Node], destination: Option<Node>| {
        for node in sources {
            colors[node.row][node.col] = scheme.color_source;
        }
        if let Some(node) = destination {
            colors[node.row][node.col] = scheme.color_destination;
        }
    };
    let mut colors = cell_colors(blank, scheme, &[], &vec![]);
    pin(&mut colors, &selection.sources, selection.destination);
    let mut finished = cell_colors(&made.maze, scheme, &[], &vec![]);
    pin(&mut finished, ends.0, ends.1);
    let total = steps.len();
    let count = total.min(style.frames).max(1);
    // Bridges are laid once the maze is carved, so only the last frame shows them.
    let woven = Painter::new(blank.unit_shape, blank.rows(), blank.cols(), style.zoom)?;
    let woven = if style.walls_only {
        woven.with_walls_only(&made.maze, style.wall_width)
    } else {
        woven.with_bridges(&made.maze, scheme.color_block)
    };
    let mut current = blank.clone();
    encode(path, count, |index| {
        if index == count {
            return woven.draw(&finished, scheme.color_bg, perimeter);
        }
        for marks in &steps[group(total, count, index)] {
            for &(node, mark) in marks {
                colors[node.row][node.col] = mark_colour(scheme, mark);
                current.data[node.row][node.col] = if mark == Mark::Block { crate::maze::BLOCK } else { OPEN };
            }
        }
        if style.walls_only {
            Painter::new(blank.unit_shape, blank.rows(), blank.cols(), style.zoom)
                .expect("the layout was validated before encoding")
                .with_walls_only(&current, style.wall_width)
                .draw(&colors, scheme.color_bg, perimeter)
        } else {
            painter.draw(&colors, scheme.color_bg, perimeter)
        }
    })
}

/// Solvers raced from `source`, side by side in the order given, each taking one step at a time.
pub(crate) fn race_gif(
    path: &Path,
    maze: &Maze,
    source: Node,
    destination: Node,
    solvers: &[SolveOptions],
    style: &Style,
) -> Result<(), GifError> {
    let runs = solvers
        .iter()
        .map(|options| step_heads(maze, source, destination, options))
        .collect();
    lanes_gif(path, maze, (source, destination), runs, style)
}

#[cfg(test)]
mod tests;
