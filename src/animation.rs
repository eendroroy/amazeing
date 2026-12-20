//! Animated GIFs of a solve or a generation, drawn without a window.

use crate::cli::{ArgEffect, ColorScheme};
use crate::engine::{
    GenerateOptions, Generation, Mark, Marks, Progress, Selection, SolveOptions, step_heads, visit_order,
};
use crate::file::write_bytes;
use crate::geometry::Point;
use crate::gui::effects::{
    self, FLOW_BAND_CELLS, MOST_PULSES, PULSE_GAP, PULSE_SECONDS, Sizes, Tints, color_effect, flow, left_behind,
    recent, ring, trail, unreached,
};
use crate::maze::Terrain;
use crate::maze::steps::SHOWN_DEPTH;
use crate::maze::{Maze, Node, OPEN};
use crate::raster::{Painter, rgb};
use crate::svg::{cell_colors, on_ground};
use image::RgbImage;
use std::io;
use std::path::Path;

/// How a GIF is drawn.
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

/// Writes `count + 1` frames: `draw(i)` for each group and then `draw(count)` held longer.
fn encode(path: &Path, count: usize, mut draw: impl FnMut(usize) -> RgbImage) -> Result<(), String> {
    let mut encoded = || {
        let mut bytes = vec![];
        let mut previous: Option<RgbImage> = None;
        let mut first = Some(draw(0));
        let (width, height) = first.as_ref().map_or((0, 0), |image| (image.width(), image.height()));
        let mut encoder = gif::Encoder::new(&mut bytes, side(width)?, side(height)?, &[]).map_err(io::Error::other)?;
        encoder.set_repeat(gif::Repeat::Infinite).map_err(io::Error::other)?;
        for index in 0..=count {
            let ms = if index == count { LAST_FRAME_MS } else { FRAME_MS };
            let image = first.take().unwrap_or_else(|| draw(index));
            // Each frame after the first holds only the box where it differs from the one before,
            // drawn over it.
            let (left, top, width, height) = previous
                .as_ref()
                .map_or((0, 0, image.width(), image.height()), |before| changed(before, &image));
            let part = image::imageops::crop_imm(&image, left, top, width, height).to_image();
            let mut frame = gif::Frame::from_rgb_speed(side(width)?, side(height)?, part.as_raw(), 10);
            (frame.left, frame.top) = (side(left)?, side(top)?);
            frame.dispose = gif::DisposalMethod::Keep;
            frame.delay = (ms / 10) as u16;
            encoder.write_frame(&frame).map_err(io::Error::other)?;
            previous = Some(image);
        }
        drop(encoder);
        write_bytes(path, &bytes)
    };
    encoded().map_err(|error: io::Error| format!("could not write '{}': {error}", path.display()))
}

/// A picture's side as a GIF holds it.
fn side(length: u32) -> io::Result<u16> {
    u16::try_from(length).map_err(|_| io::Error::other(format!("a GIF is at most 65535 pixels a side, not {length}")))
}

/// The box, as left, top, width and height, around every pixel where `after` differs from
/// `before`; a single pixel when none does, as a frame cannot be empty.
fn changed(before: &RgbImage, after: &RgbImage) -> (u32, u32, u32, u32) {
    if before.dimensions() != after.dimensions() {
        return (0, 0, after.width(), after.height());
    }
    let width = after.width() as usize * 3;
    let rows = before.as_raw().chunks(width).zip(after.as_raw().chunks(width));
    let (mut top, mut bottom, mut left, mut right) = (u32::MAX, 0, usize::MAX, 0);
    for (row, (a, b)) in rows.enumerate() {
        let Some(first) = a.iter().zip(b).position(|(x, y)| x != y) else {
            continue;
        };
        let last = width - 1 - a.iter().rev().zip(b.iter().rev()).position(|(x, y)| x != y).unwrap();
        (top, bottom) = (top.min(row as u32), row as u32);
        (left, right) = (left.min(first / 3), right.max(last / 3));
    }
    if top == u32::MAX {
        return (0, 0, 1, 1);
    }
    (left as u32, top, (right - left) as u32 + 1, bottom - top + 1)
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
    cols: usize,
    /// Each cell's terrain, row by row, which shows through the marks on mud and water.
    ground: Vec<Terrain>,
    /// The frame each cell was first reached on.
    reached: Vec<Option<usize>>,
    /// The cell reached last, while the run goes on.
    head: Option<usize>,
    /// The ripples started: at which cell, on which frame.
    pulses: Vec<(usize, usize)>,
    /// The frame the route was first shown on.
    routed_at: Option<usize>,
    /// How far along the route each cell lies, in pixels, or NaN off it.
    route_at: Vec<f32>,
    /// Each cell's place on the route, counted in cells from the start, or NaN off it.
    route_place: Vec<f32>,
    /// Each cell's open neighbours, for the frontier.
    neighbours: Vec<Vec<usize>>,
    /// How strongly Beacon's halo shows on each cell.
    halo: Vec<f32>,
}

/// What the effects of every lane are drawn on: the cells' centres and the effects' sizes.
struct Scene {
    centres: Vec<Point>,
    sizes: Sizes,
    background: u32,
    /// How many steps a frame shows, in steps a second: the pace the band along the route keeps.
    pace: f32,
}

/// The accent the app's window takes, so a GIF's effects match the app's.
fn accent(scheme: &ColorScheme) -> u32 {
    crate::gui::accent_hex(scheme)
}

/// A colour's red, green and blue.
fn channels(color: u32) -> [u8; 3] {
    let [_, r, g, b] = color.to_be_bytes();
    [r, g, b]
}

fn distance(a: Point, b: Point) -> f32 {
    (a.0 - b.0).hypot(a.1 - b.1)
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
        let (factory, cols) = (maze.factory(), maze.cols());
        let open = |cell: usize| maze.data[cell / cols][cell % cols] == OPEN;
        // Tunnels taken, as the solvers take them.
        let neighbours: Vec<Vec<usize>> = (0..maze.rows() * cols)
            .map(|cell| {
                let linked = factory
                    .at(cell / cols, cell % cols)
                    .into_iter()
                    .flat_map(|node| maze.linked(node));
                linked
                    .map(|next| next.row * cols + next.col)
                    .filter(|&next| open(next))
                    .collect()
            })
            .collect();
        let ends = [source.row * cols + source.col, destination.row * cols + destination.col];
        let halo = effects::halo(neighbours.len(), &ends, |cell| neighbours[cell].clone());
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
            cols: maze.cols(),
            ground: (0..maze.rows())
                .flat_map(|row| (0..maze.cols()).map(move |col| (row, col)))
                .map(|(row, col)| maze.terrain(row, col))
                .collect(),
            reached: vec![None; maze.rows() * maze.cols()],
            head: None,
            pulses: vec![],
            routed_at: None,
            route_at: vec![],
            route_place: vec![],
            neighbours,
            halo,
        }
    }

    /// Whether the cell at `index` is among those reached by the latest frame.
    fn is_recent(&self, index: usize) -> bool {
        self.recent.iter().any(|node| node.row * self.cols + node.col == index)
    }

    /// Whether the cell at `index` has an open cell beside it that the run has not reached.
    fn borders_unreached(&self, index: usize) -> bool {
        self.neighbours[index].iter().any(|&next| self.reached[next].is_none())
    }

    /// Notes how far along the route each cell lies, from the cells' `centres`.
    fn place_route(&mut self, centres: &[Point]) {
        self.route_at = vec![f32::NAN; centres.len()];
        self.route_place = vec![f32::NAN; centres.len()];
        for (place, node) in self.route.iter().enumerate() {
            self.route_place[node.row * self.cols + node.col] = place as f32;
        }
        let mut along = 0.0;
        let mut last: Option<Point> = None;
        for node in &self.route {
            let index = node.row * self.cols + node.col;
            let centre = centres[index];
            along += last.map_or(0.0, |last| distance(last, centre));
            self.route_at[index] = along;
            last = Some(centre);
        }
    }

    fn pinned(&self, node: Node) -> bool {
        node == self.ends.0 || node == self.ends.1
    }

    /// Shows the steps in `range`, on frame `frame`, as the trail's head; once the steps have run
    /// out, the route.
    fn show(&mut self, range: std::ops::Range<usize>, frame: usize) {
        let scheme = self.scheme;
        for node in std::mem::take(&mut self.recent) {
            self.mark(node, scheme.color_traversed);
        }
        let len = self.steps.len();
        if range.start < len {
            let reached = self.steps[range.start..range.end.min(len)].iter().copied();
            let reached: Vec<Node> = reached.filter(|&node| !self.pinned(node)).collect();
            for &node in &reached {
                self.mark(node, scheme.color_visiting);
            }
            self.note_reached(range.start..range.end.min(len), frame);
            self.recent = reached;
        } else if !self.routed {
            self.routed = true;
            self.routed_at = Some(frame);
            self.head = None;
            for index in 0..self.route.len() {
                let node = self.route[index];
                if !self.pinned(node) {
                    self.mark(node, scheme.color_path);
                }
            }
        }
    }
}

impl Lane<'_> {
    /// Colours a cell with a run's mark, the ground showing through on mud and water.
    fn mark(&mut self, node: Node, colour: u32) {
        let ground = self.ground[node.row * self.cols + node.col];
        self.colors[node.row][node.col] = on_ground(self.scheme, colour, ground);
    }

    /// Stamps the cells first reached by the steps in `range` with `frame`, moves the light to the
    /// last, and starts a ripple at the first, as the app does: one at a time, a few at once.
    fn note_reached(&mut self, range: std::ops::Range<usize>, frame: usize) {
        let mut first = None;
        for node in &self.steps[range] {
            let index = node.row * self.cols + node.col;
            if self.reached[index].is_none() {
                self.reached[index] = Some(frame);
                first = first.or(Some(index));
            }
            self.head = Some(index);
        }
        let age = |born: usize| (frame - born) as f32 * FRAME_SECONDS;
        self.pulses.retain(|&(_, born)| age(born) < PULSE_SECONDS);
        if let Some(index) = first
            && self.pulses.last().is_none_or(|&(_, born)| age(born) >= PULSE_GAP)
        {
            if self.pulses.len() == MOST_PULSES {
                self.pulses.remove(0);
            }
            self.pulses.push((index, frame));
        }
    }

    /// The lane's colours on frame `frame` with `chosen` effects on.
    /// The lane's light and ripples on frame `frame`.
    fn light(&self, frame: usize, chosen: &GifEffects, scene: &Scene) -> Light {
        let seconds = |since: usize| frame.saturating_sub(since) as f32 * FRAME_SECONDS;
        let focus = self.head.filter(|_| !self.routed).map(|index| scene.centres[index]);
        let pulses = if chosen.ripple {
            let pulses = self.pulses.iter().map(|&(index, born)| (scene.centres[index], seconds(born)));
            pulses.filter(|&(_, age)| age < PULSE_SECONDS).collect()
        } else {
            vec![]
        };
        Light {
            focus,
            tints: Tints {
                torch: chosen.torch && focus.is_some(),
            },
            pulses,
            accent: channels(chosen.accent),
            background: channels(scene.background),
        }
    }

    /// The lane's colours on frame `frame`, with `chosen` effects and its `light`.
    fn lit(&self, frame: usize, chosen: &GifEffects, scene: &Scene, light: &Light) -> Vec<Vec<u32>> {
        let sizes = &scene.sizes;
        let (background, accent) = (light.background, light.accent);
        let bright = effects::bright(accent);
        let seconds = |since: usize| frame.saturating_sub(since) as f32 * FRAME_SECONDS;
        let running = !self.routed;
        // The band enters at the start once the route shows, at the run's pace.
        let head = self
            .routed_at
            .filter(|_| chosen.flow && !self.route.is_empty())
            .map(|at| seconds(at) * scene.pace);
        let cells = self.route.len() as f32;
        let mut colors = self.colors.clone();
        for (index, &centre) in scene.centres.iter().enumerate() {
            let (row, col) = (index / self.cols, index % self.cols);
            let own = self.colors[row][col];
            if own == scene.background {
                continue;
            }
            let [r, g, b] = channels(own);
            let mut fill = [r, g, b, 255];
            let pinned = [self.ends.0, self.ends.1].iter().any(|end| (end.row, end.col) == (row, col));
            if chosen.reveal && running && self.reached[index].is_none() && !pinned {
                fill = unreached(fill, background, sizes);
            }
            // Cells the run is done with: reached, and no longer among the newest.
            let done = running && !pinned && self.reached[index].is_some() && !self.is_recent(index);
            if chosen.backtrack && done {
                fill = left_behind(fill, background, sizes);
            }
            if let Some(breath) = chosen.beacon
                && running
                && !pinned
                && self.halo[index] > 0.0
            {
                let amount =
                    self.halo[index] * effects::beacon(frame as f32 * FRAME_SECONDS, breath == Breath::Still, sizes);
                fill = effects::mix(fill, bright, amount);
            }
            if chosen.trail
                && let Some(at) = self.reached[index]
                && recent(seconds(at))
            {
                fill = effects::mix(fill, bright, trail(seconds(at), sizes));
            }
            // After the trail, so that a fresh trail does not hide the doors.
            if let Some(breath) = chosen.frontier
                && done
                && self.borders_unreached(index)
            {
                let amount = effects::frontier(frame as f32 * FRAME_SECONDS, breath == Breath::Still, sizes);
                fill = effects::mix(fill, effects::frontier_mark(fill), amount);
            }
            if let Some(head) = head
                && let Some(&place) = self.route_place.get(index).filter(|place| !place.is_nan())
            {
                fill = effects::mix(fill, bright, flow(head, place, cells, scene.pace, sizes));
            }
            colors[row][col] = light.colour(centre, fill, sizes);
        }
        colors
    }
}

/// One lane's light and ripples on one frame.
struct Light {
    /// Where the newest cell's centre is, while the run goes on.
    focus: Option<Point>,
    tints: Tints,
    /// The ripples running: where each started, and how long ago.
    pulses: Vec<(Point, f32)>,
    accent: [u8; 3],
    background: [u8; 3],
}

impl Light {
    /// The colour the light and the ripples give something of colour `fill` at `at`.
    fn colour(&self, at: Point, fill: [u8; 4], sizes: &Sizes) -> u32 {
        let ripple: f32 = self
            .pulses
            .iter()
            .map(|&(from, age)| ring(distance(at, from), age, sizes))
            .sum();
        let [r, g, b, _] = if self.tints.torch || ripple > 0.0 {
            let distance = self.focus.map_or(f32::MAX, |focus| distance(at, focus));
            color_effect(fill, self.background, effects::bright(self.accent), distance, ripple, sizes, self.tints)
        } else {
            fill
        };
        u32::from_be_bytes([0, r, g, b])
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
    let mut painter = Painter::new(maze.unit_shape, maze.rows(), maze.cols(), style.zoom)?.with_stairs(maze);
    if style.seam_marks {
        painter = painter.with_seam_stubs(maze);
    }
    if style.walls_only {
        painter = painter.with_walls_only(maze, style.wall_width);
    } else if style.thin_walls {
        painter = painter.with_thin_walls(maze, scheme.color_block, style.wall_width);
    } else {
        painter = painter.with_bridges(maze, scheme.color_block);
    }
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
        sizes: Sizes::new(width.min(height) as f32, painter.cell_size(), chosen.strength),
        background: scheme.color_bg,
        pace: 0.0,
    };
    lanes.iter_mut().for_each(|lane| lane.place_route(&scene.centres));
    // With Flow, frames after the run let the band cross the longest route from start to goal, at
    // the run's pace, as far as a quarter of the frames allow.
    let longest = lanes.iter().map(|lane| lane.route.len()).max().unwrap_or(0) as f32;
    let flowing = |per_frame: f32| {
        let crossing = (longest + FLOW_BAND_CELLS) / per_frame.max(f32::EPSILON);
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
) -> Result<(), String> {
    let scheme = style.scheme;
    let mut run = Generation::default();
    if !run.start(blank.clone(), selection, options) {
        return Err("this maze cannot be made again".to_owned());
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
            Progress::Failed => return Err("the generation stopped without a maze".to_owned()),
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

/// The colour a generation's mark gives a cell: open behind the walkers, and the visiting colour on
/// their routes, brightening toward the peak colour at each walker's head.
fn mark_colour(scheme: &ColorScheme, mark: Mark) -> u32 {
    match mark {
        Mark::Visiting(rank) => {
            let age = (crate::maze::Rank::MAX.saturating_sub(rank) as f32 / SHOWN_DEPTH as f32).clamp(0.0, 1.0);
            let [r, g, b] = channels(scheme.color_visiting);
            let peak = channels(scheme.color_visiting_peak);
            let [r, g, b, _] = effects::mix([peak[0], peak[1], peak[2], 255], [r, g, b], age);
            u32::from_be_bytes([0, r, g, b])
        }
        Mark::Block => scheme.color_block,
        Mark::Source => scheme.color_source,
        Mark::Destination => scheme.color_destination,
        _ => scheme.color_open,
    }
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
    use crate::maze::node::WeightDirection;
    use crate::maze::{NodeFactory, OPEN, UnitShape};
    use image::AnimationDecoder;
    use image::codecs::gif::GifDecoder;
    use image::{Frame, buffer::ConvertBuffer};
    use std::fs::File;
    use std::io::BufReader;

    #[test]
    fn a_gif_tints_with_the_same_accent_as_the_window() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/theme/red-biased.toml");
        for scheme in [ColorScheme::default(), ColorScheme::load(&path).unwrap()] {
            let effects = GifEffects::from_names(&[ArgEffect::Trail], 1.0, &scheme);
            assert_eq!(effects.accent, crate::gui::accent_hex(&scheme));
        }
        // The window lifts a dark accent to stand out on its panel; a plain average of start and goal would not.
        let scheme = ColorScheme::load(&path).unwrap();
        let (start, goal) = (channels(scheme.color_source), channels(scheme.color_destination));
        let half = |i: usize| (start[i] as u16 + goal[i] as u16).div_ceil(2) as u8;
        assert_ne!(accent(&scheme), u32::from_be_bytes([0, half(0), half(1), half(2)]));
    }

    fn frames(path: &Path) -> Vec<Frame> {
        let decoder = GifDecoder::new(BufReader::new(File::open(path).unwrap())).unwrap();
        decoder.into_frames().collect_frames().unwrap()
    }

    #[test]
    fn frames_hold_only_what_changed_and_play_back_whole() {
        let path = std::env::temp_dir().join(format!("amazeing-diff-{}.gif", std::process::id()));
        let picture = |index: usize| {
            let mut image = RgbImage::from_pixel(40, 30, image::Rgb([20, 30, 40]));
            for (x, y) in (0..index as u32).map(|i| (5 + i * 3, 4 + i * 2)) {
                image.put_pixel(x, y, image::Rgb([250, 200, 10]));
            }
            if index == 3 {
                image.put_pixel(39, 29, image::Rgb([0, 0, 255]));
            }
            image
        };
        // Frame 5 repeats frame 4: nothing changed.
        encode(&path, 5, |index| picture(index.min(4))).unwrap();
        let bytes = std::fs::read(&path).unwrap();
        let played = frames(&path);
        let _ = std::fs::remove_file(&path);
        assert_eq!(played.len(), 6);
        for (index, frame) in played.iter().enumerate() {
            let whole: RgbImage = frame.buffer().convert();
            assert_eq!(whole, picture(index.min(4)), "frame {index}");
        }
        assert!(bytes.len() < 6 * 40 * 30 / 4, "{} bytes", bytes.len());
        assert_eq!(changed(&picture(1), &picture(2)), (8, 6, 1, 1));
        assert_eq!(changed(&picture(2), &picture(3)), (11, 8, 29, 22));
        assert_eq!(changed(&picture(4), &picture(4)), (0, 0, 1, 1));
    }

    #[test]
    fn groups_cover_every_step_once() {
        for (total, count) in [(10, 3), (3, 3), (100, 7)] {
            let all: Vec<usize> = (0..count).flat_map(|i| group(total, count, i)).collect();
            assert_eq!(all, (0..total).collect::<Vec<_>>());
        }
    }

    #[test]
    fn a_generation_gif_carves_from_the_blank_grid_and_ends_on_the_maze_the_seed_makes() {
        let folder = std::env::temp_dir().join(format!("amazeing-gen-gif-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let scheme = ColorScheme::default();
        let style = Style {
            scheme: &scheme,
            zoom: 0.25,
            perimeter: false,
            seam_marks: false,
            thin_walls: false,
            walls_only: false,
            wall_width: crate::geometry::walls::WALL_WIDTH,
            frames: 8,
            effects: GifEffects::default(),
        };
        let blank = blank_maze(UnitShape::Square, 9, 9, 1.0);
        let node = |r, c| NodeFactory::new(9, 9).at(r, c).unwrap();
        let options = GenerateOptions {
            generator: GeneratorKind::Dfs,
            heuristic: crate::maze::heuristics::Heuristic::Manhattan,
            jumble_factor: 0,
            weight_direction: WeightDirection::Forward,
            max_extra_cycles: 0,
            braid: 0,
            sparse: 0,
            weave: 0,
            stairs: 1,
            terrain: 0,
            mix: 50,
            seed: 7,
            routes: Default::default(),
        };
        let selection = Selection {
            sources: vec![node(4, 4)],
            destination: None,
        };
        let mut made = blank.clone();
        crate::engine::generate_maze(&mut made, &selection.sources, None, &options);
        let goal = crate::engine::farthest_from(&made, node(4, 4));

        let path = folder.join("made.gif");
        generation_gif(&path, &blank, &selection, options, (&selection.sources, goal), &style).unwrap();
        let drawn = frames(&path);
        assert!((3..=9).contains(&drawn.len()), "{} frames", drawn.len());
        assert_ne!(drawn[0].buffer(), drawn[drawn.len() - 1].buffer(), "the maze is carved");

        // The last frame is the maze the seed makes, with its ends.
        let painter = Painter::new(UnitShape::Square, 9, 9, 0.25).unwrap();
        let mut colors = cell_colors(&made, &scheme, &[], &vec![]);
        colors[4][4] = scheme.color_source;
        let goal = goal.unwrap();
        colors[goal.row][goal.col] = scheme.color_destination;
        let expected: image::RgbaImage = painter.draw(&colors, scheme.color_bg, None).convert();
        assert_eq!(drawn[drawn.len() - 1].buffer(), &expected);

        let nothing = Selection::default();
        assert!(generation_gif(&path, &blank, &nothing, options, (&[], None), &style).is_err());
        let style = Style { walls_only: true, ..style };
        generation_gif(&path, &blank, &selection, options, (&selection.sources, Some(goal)), &style).unwrap();
        let drawn = frames(&path);
        let expected: image::RgbaImage = painter
            .with_walls_only(&made, style.wall_width)
            .draw(&colors, scheme.color_bg, None)
            .convert();
        assert_eq!(drawn.last().unwrap().buffer(), &expected);
        assert_ne!(drawn[0].buffer(), &expected);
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
            seam_marks: true,
            thin_walls: false,
            walls_only: false,
            wall_width: crate::geometry::walls::WALL_WIDTH,
            frames: 6,
            effects: GifEffects::default(),
        };
        let blank = blank_maze(UnitShape::Square, 9, 9, 1.0);
        let node = |r, c| NodeFactory::new(9, 9).at(r, c).unwrap();
        let options = GenerateOptions {
            generator: GeneratorKind::Dfs,
            heuristic: crate::maze::heuristics::Heuristic::Manhattan,
            jumble_factor: 0,
            weight_direction: WeightDirection::Forward,
            max_extra_cycles: 1,
            braid: 0,
            sparse: 0,
            weave: 0,
            stairs: 1,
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
            heuristic: crate::maze::heuristics::Heuristic::Manhattan,
            weight: DEFAULT_WEIGHT,
            all_paths: false,
            max_paths: 0,
            heatmap: None,
            show_landmarks: false,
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

    /// A small made maze, its first and last open cells, and a breadth-first solve.
    fn sample() -> (Maze, Node, Node, SolveOptions) {
        let node = |r, c| NodeFactory::new(15, 15).at(r, c).unwrap();
        let mut maze = blank_maze(UnitShape::Square, 15, 15, 1.0);
        let options = GenerateOptions {
            generator: GeneratorKind::Dfs,
            heuristic: crate::maze::heuristics::Heuristic::Manhattan,
            jumble_factor: 0,
            weight_direction: WeightDirection::Forward,
            max_extra_cycles: 1,
            braid: 0,
            sparse: 0,
            weave: 0,
            stairs: 1,
            terrain: 0,
            mix: 50,
            seed: 7,
            routes: Default::default(),
        };
        crate::engine::generate_maze(&mut maze, &[node(7, 7)], None, &options);
        let open: Vec<Node> = (0..225).map(|i| node(i / 15, i % 15)).filter(|&n| maze[n] == OPEN).collect();
        let solve = SolveOptions {
            solver: SolverKind::Bfs,
            heuristic: crate::maze::heuristics::Heuristic::Manhattan,
            weight: DEFAULT_WEIGHT,
            all_paths: false,
            max_paths: 0,
            heatmap: None,
            show_landmarks: false,
        };
        (maze, open[0], open[open.len() - 1], solve)
    }

    #[test]
    fn effects_in_a_gif_follow_the_steps_and_end_on_the_plain_route() {
        let folder = std::env::temp_dir().join(format!("amazeing-gif-effects-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let scheme = ColorScheme::default();
        let (maze, source, destination, solve) = sample();
        let write = |name: &str, effects: GifEffects| {
            let style = Style {
                scheme: &scheme,
                zoom: 0.5,
                perimeter: false,
                seam_marks: false,
                thin_walls: false,
                walls_only: false,
                wall_width: crate::geometry::walls::WALL_WIDTH,
                frames: 40,
                effects,
            };
            let path = folder.join(name);
            solve_gif(&path, &maze, source, destination, &solve, &style).unwrap();
            frames(&path).into_iter().map(|frame| frame.into_buffer()).collect::<Vec<_>>()
        };
        let plain = write("plain.gif", GifEffects::default());
        let chosen = GifEffects {
            torch: true,
            ripple: true,
            trail: true,
            reveal: true,
            flow: true,
            accent: scheme.color_path,
            ..GifEffects::default()
        };
        let lit = write("lit.gif", chosen);
        assert_eq!(lit, write("again.gif", chosen), "the same maze and effects give the same GIF");
        assert!(lit.len() <= 41, "{} frames", lit.len());
        assert_ne!(lit[lit.len() / 2], plain[lit.len() / 2]);
        assert_eq!(lit.last(), plain.last(), "the held frame shows the route plainly");

        let flowing = write(
            "flow.gif",
            GifEffects {
                flow: true,
                accent: scheme.color_path,
                ..GifEffects::default()
            },
        );
        let held = flowing.last().unwrap();
        assert_eq!(Some(held), plain.last());
        let after_the_run = flowing[..flowing.len() - 1].iter().rev().take(4);
        assert!(after_the_run.into_iter().any(|frame| frame != held), "the band crosses the route after the run");
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn gif_effects_come_from_the_same_names_as_presets() {
        let scheme = ColorScheme::default();
        let names = [
            ArgEffect::Torch,
            ArgEffect::Ripple,
            ArgEffect::Trail,
            ArgEffect::Flow,
            ArgEffect::Frontier,
            ArgEffect::Backtrack,
        ];
        let effects = GifEffects::from_names(&names, 1.5, &scheme);
        assert!(effects.torch && effects.ripple && effects.trail && effects.flow && !effects.reveal);
        assert!(effects.frontier.is_some() && effects.backtrack && effects.beacon.is_none());
        let beacon = |names: &[ArgEffect]| GifEffects::from_names(names, 1.0, &scheme).beacon;
        assert_eq!(beacon(&[ArgEffect::Beacon]), Some(Breath::Slow));
        assert_eq!(beacon(&[ArgEffect::Beacon, ArgEffect::Calm]), Some(Breath::Still));
        assert_eq!(effects.strength, 1.5);
        let calm = GifEffects::from_names(&[names.as_slice(), &[ArgEffect::Calm]].concat(), 1.0, &scheme);
        assert!(
            calm.torch
                && calm.trail
                && calm.frontier == Some(Breath::Still)
                && calm.backtrack
                && !calm.ripple
                && !calm.flow
        );
        assert!(!GifEffects::from_names(&[ArgEffect::Pop], 1.0, &scheme).any());
    }

    #[test]
    fn walls_only_gif_finishes_with_colored_boundaries() {
        let path = std::env::temp_dir().join(format!("amazeing-walls-only-{}.gif", std::process::id()));
        let scheme = ColorScheme::default();
        let (maze, source, destination, solve) = sample();
        let style = Style {
            scheme: &scheme,
            zoom: 0.5,
            perimeter: false,
            seam_marks: false,
            thin_walls: false,
            walls_only: true,
            wall_width: 3.0,
            frames: 10,
            effects: GifEffects::from_names(&[ArgEffect::Torch, ArgEffect::Trail], 1.0, &scheme),
        };
        solve_gif(&path, &maze, source, destination, &solve, &style).unwrap();
        let drawn = frames(&path);
        let last = drawn.last().unwrap();
        assert!(last.buffer().pixels().any(|pixel| pixel.0[..3] != rgb(scheme.color_bg).0));
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn thin_walls_in_a_gif_take_the_light() {
        let folder = std::env::temp_dir().join(format!("amazeing-gif-walls-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let scheme = ColorScheme::default();
        let (maze, source, destination, solve) = sample();
        let write = |name: &str, effects: GifEffects| {
            let style = Style {
                scheme: &scheme,
                zoom: 0.5,
                perimeter: false,
                seam_marks: false,
                thin_walls: true,
                walls_only: false,
                wall_width: crate::geometry::walls::WALL_WIDTH,
                frames: 20,
                effects,
            };
            let path = folder.join(name);
            solve_gif(&path, &maze, source, destination, &solve, &style).unwrap();
            frames(&path).into_iter().map(|frame| frame.into_buffer()).collect::<Vec<_>>()
        };
        let plain = write("plain.gif", GifEffects::default());
        let torch = write(
            "torch.gif",
            GifEffects {
                torch: true,
                ..GifEffects::default()
            },
        );
        let wall = rgb(scheme.color_block);
        let walls = |frame: &image::RgbaImage| frame.pixels().filter(|pixel| pixel.0[..3] == wall.0).count();
        let middle = plain.len() / 2;
        assert!(walls(&plain[middle]) > 0);
        assert!(walls(&torch[middle]) < walls(&plain[middle]) / 2, "the torch dims the walls");
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_gif_draws_the_frontier_and_backtrack() {
        let folder = std::env::temp_dir().join(format!("amazeing-gif-doors-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let scheme = ColorScheme::default();
        let (maze, source, destination, solve) = sample();
        // Depth first leaves side branches behind it, which the frontier shows.
        let solve = SolveOptions {
            solver: SolverKind::Dfs,
            ..solve
        };
        let write = |name: &str, effects: GifEffects| {
            let style = Style {
                scheme: &scheme,
                zoom: 0.5,
                perimeter: false,
                seam_marks: false,
                thin_walls: false,
                walls_only: false,
                wall_width: crate::geometry::walls::WALL_WIDTH,
                frames: 20,
                effects,
            };
            let path = folder.join(name);
            solve_gif(&path, &maze, source, destination, &solve, &style).unwrap();
            frames(&path).into_iter().map(|frame| frame.into_buffer()).collect::<Vec<_>>()
        };
        let plain = write("plain.gif", GifEffects::default());
        let frontier = write(
            "frontier.gif",
            GifEffects {
                frontier: Some(Breath::Slow),
                ..GifEffects::default()
            },
        );
        let backtrack = write(
            "backtrack.gif",
            GifEffects {
                backtrack: true,
                ..GifEffects::default()
            },
        );
        let differs = |a: &[image::RgbaImage]| a.iter().zip(&plain).filter(|(a, b)| a != b).count();
        assert!(differs(&frontier) > 0, "the frontier shows while the run goes on");
        assert!(differs(&backtrack) > 0, "backtrack shows while the run goes on");
        assert_ne!(frontier, backtrack);
        let beacon = write(
            "beacon.gif",
            GifEffects {
                beacon: Some(Breath::Slow),
                ..GifEffects::default()
            },
        );
        assert!(differs(&beacon) > 0, "the beacon shows while the run goes on");
        assert_eq!(frontier.last(), plain.last(), "the held picture is plain");
        std::fs::remove_dir_all(folder).unwrap();
    }
}
