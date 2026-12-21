//! One maze's run as frames: which cells it has reached, its marks, and how the effects light them.

use super::*;

/// One run being drawn: its colours, the steps it has left to show, and its route.
pub(super) struct Lane<'a> {
    pub(super) scheme: &'a ColorScheme,
    pub(super) steps: Vec<Node>,
    pub(super) route: Vec<Node>,
    pub(super) colors: Vec<Vec<u32>>,
    pub(super) recent: Vec<Node>,
    pub(super) ends: (Node, Node),
    pub(super) routed: bool,
    pub(super) cols: usize,
    /// Each cell's terrain, row by row, which shows through the marks on mud and water.
    pub(super) ground: Vec<Terrain>,
    /// The frame each cell was first reached on.
    pub(super) reached: Vec<Option<usize>>,
    /// The cell reached last, while the run goes on.
    pub(super) head: Option<usize>,
    /// The ripples started: at which cell, on which frame.
    pub(super) pulses: Vec<(usize, usize)>,
    /// The frame the route was first shown on.
    pub(super) routed_at: Option<usize>,
    /// How far along the route each cell lies, in pixels, or NaN off it.
    pub(super) route_at: Vec<f32>,
    /// Each cell's place on the route, counted in cells from the start, or NaN off it.
    pub(super) route_place: Vec<f32>,
    /// Each cell's open neighbours, for the frontier.
    pub(super) neighbours: Vec<Vec<usize>>,
    /// How strongly Beacon's halo shows on each cell.
    pub(super) halo: Vec<f32>,
}

/// What the effects of every lane are drawn on: the cells' centres and the effects' sizes.
pub(super) struct Scene {
    pub(super) centres: Vec<Point>,
    pub(super) sizes: Sizes,
    pub(super) background: u32,
    /// How many steps a frame shows, in steps a second: the pace the band along the route keeps.
    pub(super) pace: f32,
}

/// The accent the app's window takes, so a GIF's effects match the app's.
pub(super) fn accent(scheme: &ColorScheme) -> u32 {
    crate::gui::accent_hex(scheme)
}

/// A colour's red, green and blue.
pub(super) fn channels(color: u32) -> [u8; 3] {
    let [_, r, g, b] = color.to_be_bytes();
    [r, g, b]
}

pub(super) fn distance(a: Point, b: Point) -> f32 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

impl<'a> Lane<'a> {
    pub(super) fn new(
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
    pub(super) fn is_recent(&self, index: usize) -> bool {
        self.recent.iter().any(|node| node.row * self.cols + node.col == index)
    }

    /// Whether the cell at `index` has an open cell beside it that the run has not reached.
    pub(super) fn borders_unreached(&self, index: usize) -> bool {
        self.neighbours[index].iter().any(|&next| self.reached[next].is_none())
    }

    /// Notes how far along the route each cell lies, from the cells' `centres`.
    pub(super) fn place_route(&mut self, centres: &[Point]) {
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

    pub(super) fn pinned(&self, node: Node) -> bool {
        node == self.ends.0 || node == self.ends.1
    }

    /// Shows the steps in `range`, on frame `frame`, as the trail's head; once the steps have run
    /// out, the route.
    pub(super) fn show(&mut self, range: std::ops::Range<usize>, frame: usize) {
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
    pub(super) fn mark(&mut self, node: Node, colour: u32) {
        let ground = self.ground[node.row * self.cols + node.col];
        self.colors[node.row][node.col] = on_ground(self.scheme, colour, ground);
    }

    /// Stamps the cells first reached by the steps in `range` with `frame`, moves the light to the
    /// last, and starts a ripple at the first, as the app does: one at a time, a few at once.
    pub(super) fn note_reached(&mut self, range: std::ops::Range<usize>, frame: usize) {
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
    pub(super) fn light(&self, frame: usize, chosen: &GifEffects, scene: &Scene) -> Light {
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
    pub(super) fn lit(&self, frame: usize, chosen: &GifEffects, scene: &Scene, light: &Light) -> Vec<Vec<u32>> {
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
pub(super) struct Light {
    /// Where the newest cell's centre is, while the run goes on.
    pub(super) focus: Option<Point>,
    pub(super) tints: Tints,
    /// The ripples running: where each started, and how long ago.
    pub(super) pulses: Vec<(Point, f32)>,
    pub(super) accent: [u8; 3],
    pub(super) background: [u8; 3],
}

impl Light {
    /// The colour the light and the ripples give something of colour `fill` at `at`.
    pub(super) fn colour(&self, at: Point, fill: [u8; 4], sizes: &Sizes) -> u32 {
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

/// The colour a generation's mark gives a cell: open behind the walkers, and the visiting colour on
/// their routes, brightening toward the peak colour at each walker's head.
pub(super) fn mark_colour(scheme: &ColorScheme, mark: Mark) -> u32 {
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
