//! What the effects along a run remember: its clocks, when it reached each cell, ripples, the
//! settling after a build, flow and the frontier. Nothing here draws.

use super::*;
use crate::util::ByCell;

/// These tints change with the mark. Fade their weights with the base colour so a
/// fresh trail or the removal of fog cannot hide the first frame of a transition.
#[derive(Clone, Copy, PartialEq)]
pub(super) struct Tints {
    pub(super) reveal: f32,
    pub(super) backtrack: f32,
    pub(super) trail: f32,
}

impl Tints {
    fn new(mark: Option<Mark>, age: f32, along: Along) -> Self {
        Self {
            reveal: f32::from(along.reveal && mark.is_none()),
            backtrack: f32::from(along.backtrack && matches!(mark, Some(Mark::Open | Mark::Traversed))),
            trail: if along.trail && !matches!(mark, Some(Mark::SnakeHead | Mark::Mouse)) {
                effects::trail_fraction(age)
            } else {
                0.0
            },
        }
    }

    fn blend(self, to: Self, t: f32) -> Self {
        let lerp = |a: f32, b: f32| a + (b - a) * t;
        Self {
            reveal: lerp(self.reveal, to.reveal),
            backtrack: lerp(self.backtrack, to.backtrack),
            trail: lerp(self.trail, to.trail),
        }
    }
}

/// How many places along the way through a cell are kept of a fade caught while its colour crossed the cell.
const SAMPLES: usize = 6;

struct Transition {
    /// The colour and tints the cell turns from, in its middle if they differ across it.
    from: (Color32, Tints),
    /// The same at even steps from where the cell is entered to its far side, for a fade that began while another
    /// was crossing it.
    across: Option<Box<[(Color32, Tints); SAMPLES]>>,
    start: f32,
    /// Which way a build opened the cell, as a way of length 1 in maze coordinates, if it is known.
    way: Option<Point>,
    /// Whether the new colour comes in along that way rather than everywhere at once.
    sweeps: bool,
}

/// How soft the edge of a colour coming in is, as a share of the cell it crosses.
const SWEEP_EDGE: f32 = 0.8;
/// A cell going on being visited by a run takes a colour so close to its last, channel by channel, that a fade goes on.
const SAME_COLOUR: u8 = 6;

impl Transition {
    /// How far the fade has come `across` of the way through the cell, `progress` through the whole of it: the same
    /// everywhere, but where the colour comes in along a way. Everywhere without a place.
    fn at(&self, progress: f32, across: Option<f32>) -> f32 {
        match across {
            Some(across) if self.sweeps => {
                ((progress * (1.0 + SWEEP_EDGE) - across.clamp(0.0, 1.0)) / SWEEP_EDGE).clamp(0.0, 1.0)
            }
            _ => progress,
        }
    }

    /// What the cell turns from, `across` of the way through it, or in its middle.
    fn from(&self, across: Option<f32>) -> (Color32, Tints) {
        let (Some(samples), Some(across)) = (&self.across, across) else {
            return self.from;
        };
        let place = across.clamp(0.0, 1.0) * (SAMPLES - 1) as f32;
        let before = (place as usize).min(SAMPLES - 2);
        let ((a, a_tints), (b, b_tints)) = (samples[before], samples[before + 1]);
        let rest = place - before as f32;
        (mix(a, b, rest), a_tints.blend(b_tints, rest))
    }

    /// What shows of the fade, `progress` through the whole of it, `across` of the way through the cell, while it
    /// turns to the colour and tints `to`.
    fn shown(&self, progress: f32, (colour, tints): (Color32, Tints), across: Option<f32>) -> (Color32, Tints) {
        let ((from, from_tints), t) = (self.from(across), self.at(progress, across));
        (mix(from, colour, t), from_tints.blend(tints, t))
    }
}

/// Whether two colours look the same but for a small step.
fn close(a: Color32, b: Color32) -> bool {
    a.to_array()
        .into_iter()
        .zip(b.to_array())
        .all(|(a, b)| a.abs_diff(b) <= SAME_COLOUR)
}

/// What a finished build passes on to the maze it made.
pub(super) struct Past {
    reached: Vec<f32>,
    born: Vec<f32>,
    pulses: Vec<(Point, f32)>,
    fresh: Vec<usize>,
}

/// What a mark means to the frontier.
#[derive(Clone, Copy, PartialEq)]
enum Stage {
    Unreached,
    Newest,
    /// Reached and left behind. A cell on the way to the newest one is too: a depth-first search comes back to its
    /// branches last.
    Passed,
    Other,
}

impl Stage {
    fn of(mark: Option<Mark>) -> Self {
        match mark {
            None | Some(Mark::Destination) => Self::Unreached,
            Some(Mark::Visiting(Rank::MAX)) => Self::Newest,
            Some(Mark::Visiting(_) | Mark::Traversed) => Self::Passed,
            _ => Self::Other,
        }
    }
}

/// The state of the effects along a run, apart from the marks.
pub(super) struct Run {
    /// The run's clock, in seconds: it stands still while the run is paused. Marks applied now
    /// arrive at this time.
    clock: f32,
    /// The motion clock, in seconds: it keeps running while the run is paused, so what moves
    /// finishes or goes on.
    motion: f32,
    pub(super) transition_duration: Option<f32>,
    pub(super) transition_effects: Along,
    transitions: ByCell<usize, Transition>,
    /// Whether each cell is among them: asked several times of every cell of a frame.
    changing: Vec<bool>,
    /// Whether the cells a build opens one after the other take their colour from where they join.
    pub(super) sweeps: bool,
    /// The cell the last step of a build that opened any opened, if it was just one.
    pub(super) opened: Option<usize>,
    /// When the run last reached each cell, on the run's clock, for Trail.
    pub(super) reached: Vec<f32>,
    /// When the run last reached each cell, on the motion clock, for Pop.
    pub(super) born: Vec<f32>,
    /// The cells reached of late, some more than once: those whose trail shows or that still grow are all among them.
    fresh: Vec<usize>,
    /// The cells whose marks came to mean something else to the frontier since it was last worked out.
    turned: Vec<usize>,
    /// The cells a solve may grow from next, each with the cells beside it that it has not reached, worked out again
    /// once the marks change.
    frontier: Option<ByCell<usize, Vec<usize>>>,
    /// How many steps a second the run takes, for the effects that follow its pace; none when not told.
    pace: Option<f32>,
    /// The ripples newly reached cells started: where, and when on the motion clock.
    pub(super) pulses: Vec<(Point, f32)>,
    /// The marks a build left when it finished, which the effects along the run go on reading
    /// while they fade, so Reveal and Backtrack go out as gently as the rest.
    left: Option<Vec<Option<Mark>>>,
    /// Each cell's colour as a watched build finished, and when on the motion clock: the cells
    /// turn from it to their own over a second.
    settling: Option<(Vec<Color32>, f32)>,
    /// How far each cell of a just-built maze lies from the start, as a share of the farthest, or
    /// NaN where it cannot be reached: Flow's flood crosses the maze by it while the cells settle.
    flood: Option<Vec<f32>>,
    /// The route the flow band travels: each cell on it and how far along it lies, in maze units.
    pub(super) flow: Vec<(usize, f32)>,
    /// How far along that route each cell lies, or NaN off it; empty without a route.
    flow_at: Vec<f32>,
    /// Each cell's place on that route, counted in cells from the start, or NaN off it.
    flow_index: Vec<f32>,
    /// Where the flow band's head is, in route cells since the route was set, and how fast it
    /// moves, in cells a second: the run's speed.
    pub(super) flow_head: (f32, f32),
}

impl Run {
    /// Nothing run yet over a maze of `cells` cells.
    pub(super) fn new(cells: usize) -> Self {
        Self {
            clock: 0.0,
            motion: 0.0,
            transition_duration: None,
            transition_effects: Along::default(),
            transitions: ByCell::default(),
            changing: vec![false; cells],
            sweeps: false,
            opened: None,
            reached: vec![f32::NEG_INFINITY; cells],
            born: vec![f32::NEG_INFINITY; cells],
            fresh: vec![],
            turned: vec![],
            frontier: None,
            pace: None,
            pulses: vec![],
            left: None,
            settling: None,
            flood: None,
            flow: vec![],
            flow_at: vec![],
            flow_index: vec![],
            flow_head: (0.0, 0.0),
        }
    }

    /// Sets the run's clock and the motion clock, in seconds. Whether every cell's colour changes
    /// with them, as the cells settle.
    #[must_use]
    pub(super) fn set_clocks(&mut self, run: f32, motion: f32) -> bool {
        self.clock = run;
        self.motion = motion;
        let mut fresh = std::mem::take(&mut self.fresh);
        fresh.retain(|&index| {
            effects::recent(self.trail_age(index, run)) || (motion - self.born[index]) < effects::POP_SECONDS
        });
        self.fresh = fresh;
        let Some((_, start)) = self.settling else { return false };
        if motion - start >= FADE_OUT_SECONDS {
            self.settling = None;
            self.flood = None;
        }
        true
    }

    /// The motion clock, in seconds.
    pub(super) fn motion(&self) -> f32 {
        self.motion
    }

    /// Keep the same fraction of each fade complete when speed or strength changes.
    pub(super) fn set_transition_duration(&mut self, seconds: Option<f32>) {
        if let (Some(old), Some(new)) = (self.transition_duration, seconds)
            && old != new
        {
            for fade in self.transitions.values_mut() {
                fade.start = self.motion - (self.motion - fade.start) * (new / old);
            }
        }
        self.transition_duration = seconds;
    }

    fn fade(&self, index: usize) -> Option<(&Transition, f32)> {
        let duration = self.transition_duration?;
        if !self.changing[index] {
            return None;
        }
        let fade = self.transitions.get(&index)?;
        if self.motion >= fade.start + duration {
            return None;
        }
        let progress = 1.0 - effects::smooth_falloff(self.motion - fade.start, duration);
        Some((fade, progress))
    }

    /// Starts a fade of the cell `index` as its mark turns from `old` to `new` and its colour from `previous` to `to`,
    /// or goes on from what is on screen. A build that opened the cell came the `way` given, if that is known.
    pub(super) fn transition(
        &mut self,
        index: usize,
        (old, new): (Option<Mark>, Option<Mark>),
        (previous, to): (Color32, Color32),
        way: Option<Point>,
    ) {
        let along = self.transition_effects;
        let age = self.trail_age(index, self.clock);
        let before = Tints::new(old, age, along);
        let entering = matches!(new, Some(Mark::Visiting(_))) && !matches!(old, Some(Mark::Visiting(_)));
        let after = Tints::new(new, if entering { 0.0 } else { age }, along);
        if previous == to && before == after {
            return;
        }
        let fade = match self.fade(index) {
            // The run only moved on: the fade does too, toward a colour a shade off.
            Some(_) if before == after && close(previous, to) => return,
            Some((fade, t)) => {
                let shown = |across| fade.shown(t, (previous, before), across);
                let uneven = fade.sweeps || fade.across.is_some();
                Transition {
                    from: shown(uneven.then_some(0.5)),
                    across: uneven
                        .then(|| Box::new(std::array::from_fn(|at| shown(Some(at as f32 / (SAMPLES - 1) as f32))))),
                    start: self.motion,
                    way: way.or(fade.way),
                    sweeps: way.is_some(),
                }
            }
            None => Transition {
                from: (previous, before),
                across: None,
                start: self.motion,
                way,
                sweeps: way.is_some(),
            },
        };
        if fade.across.is_none() && fade.from == (to, after) {
            self.transitions.remove(&index);
            self.changing[index] = false;
        } else {
            self.transitions.insert(index, fade);
            self.changing[index] = true;
        }
    }

    /// The way the colour of the cell `index` differs along, while it does.
    pub(super) fn way(&self, index: usize) -> Option<Point> {
        let (fade, _) = self.fade(index)?;
        fade.way.filter(|_| fade.sweeps || fade.across.is_some())
    }

    /// The tints of the cell `index`, `across` of the way through it, or in its middle.
    pub(super) fn tints(
        &self,
        index: usize,
        mark: Option<Mark>,
        time: f32,
        along: Along,
        across: Option<f32>,
    ) -> Tints {
        let target = Tints::new(mark, self.trail_age(index, time), along);
        self.fade(index)
            .map_or(target, |(fade, t)| fade.shown(t, (Color32::default(), target), across).1)
    }

    /// Tells the effects that follow the run's pace how many steps a second it takes.
    pub(super) fn set_pace(&mut self, steps_per_second: f32) {
        self.pace = Some(steps_per_second);
    }

    /// How long ago the run reached the cell `index` at `time`, in seconds of a trail of the usual length.
    fn trail_age(&self, index: usize, time: f32) -> f32 {
        (time - self.reached[index]) * self.pace.map_or(1.0, effects::trail_haste)
    }

    /// How large a cell is drawn at `motion` seconds while it grows.
    pub(super) fn pop(&self, index: usize, motion: f32, sizes: &Sizes) -> f32 {
        effects::pop(motion - self.born[index], self.pace.map_or(1.0, effects::pop_share), sizes)
    }

    pub(super) fn transitioning(&self) -> bool {
        !self.transitions.is_empty()
    }

    pub(super) fn changing_cells(&self) -> impl Iterator<Item = usize> + '_ {
        self.transitions.keys().copied()
    }

    pub(super) fn clear_transitions(&mut self) {
        for (index, _) in self.transitions.drain() {
            self.changing[index] = false;
        }
    }

    pub(super) fn retire_transitions(&mut self) {
        if let Some(duration) = self.transition_duration {
            self.transitions.retain(|&index, fade| {
                let still = self.motion < fade.start + duration;
                self.changing[index] = still;
                still
            });
        }
    }

    /// Notes the mark of the cell `index`, its middle at `centre`, changing from `old` to `new`.
    pub(super) fn note_change(&mut self, index: usize, centre: Point, old: Option<Mark>, new: Option<Mark>) {
        // The snake's head reaches cells as a search does, for the same effects, but ripples start from its food. The mouse
        // starts its own.
        let visiting = |mark: Option<Mark>| matches!(mark, Some(Mark::Visiting(_) | Mark::SnakeHead | Mark::Mouse));
        if visiting(new) && !visiting(old) {
            self.reach(index);
            if !matches!(new, Some(Mark::SnakeHead | Mark::Mouse)) {
                self.ripple(centre);
            }
        }
        if self.frontier.is_some() && Stage::of(old) != Stage::of(new) {
            self.turned.push(index);
        }
    }

    /// The run comes to a cell now.
    pub(super) fn reach(&mut self, index: usize) {
        self.reached[index] = self.clock;
        self.born[index] = self.motion;
        self.fresh.push(index);
    }

    /// Starts a ripple at `centre`, once the last has had its gap.
    fn ripple(&mut self, centre: Point) {
        if !self.may_ripple() {
            return;
        }
        self.pulses.push((centre, self.motion));
        if self.pulses.len() > MOST_PULSES {
            self.pulses.remove(0);
        }
    }

    fn may_ripple(&self) -> bool {
        self.pulses.last().is_none_or(|&(_, born)| self.motion - born >= PULSE_GAP)
    }

    /// Forgets that `cells` were reached, as a step back takes their marks away.
    pub(super) fn step_back(&mut self, cells: impl IntoIterator<Item = usize>) {
        for index in cells {
            (self.reached[index], self.born[index]) = (f32::NEG_INFINITY, f32::NEG_INFINITY);
        }
        self.pulses.clear();
        self.opened = None;
    }

    /// Forgets the last run. The clocks and the route the flow band travels stay.
    pub(super) fn forget(&mut self) {
        self.transition_duration = None;
        self.clear_transitions();
        self.opened = None;
        self.reached.fill(f32::NEG_INFINITY);
        self.born.fill(f32::NEG_INFINITY);
        self.fresh.clear();
        self.forget_frontier();
        self.pulses.clear();
        self.left = None;
        self.settling = None;
        self.flood = None;
    }

    /// Takes out what a finished build's effects need to fade; give it back with [`Self::keep_past`].
    pub(super) fn take_past(&mut self) -> Past {
        Past {
            reached: std::mem::take(&mut self.reached),
            born: std::mem::take(&mut self.born),
            pulses: std::mem::take(&mut self.pulses),
            fresh: std::mem::take(&mut self.fresh),
        }
    }

    /// Goes on from a finished build's `past` and the marks it `left`.
    pub(super) fn keep_past(&mut self, past: Past, left: Vec<Option<Mark>>) {
        (self.reached, self.born, self.pulses, self.fresh) = (past.reached, past.born, past.pulses, past.fresh);
        self.left = Some(left);
    }

    /// Whether a build just finished and its marks are still read.
    pub(super) fn has_left(&self) -> bool {
        self.left.is_some()
    }

    /// The mark a finished build left on a cell.
    pub(super) fn left_on(&self, index: usize) -> Option<Mark> {
        self.left.as_ref().and_then(|left| left[index])
    }

    /// Turns the cells from the colours `before` to their own over a second, Flow's flood crossing
    /// them by `flood` meanwhile.
    pub(super) fn settle(&mut self, before: Vec<Color32>, flood: Option<Vec<f32>>) {
        self.settling = Some((before, self.motion));
        self.flood = flood;
    }

    /// The colour of a cell whose own is `own`, while the cells settle, `across` of the way through it, or in its middle.
    pub(super) fn settled(&self, index: usize, own: Color32, across: Option<f32>) -> Color32 {
        if let Some((before, start)) = &self.settling {
            return mix(before[index], own, (self.motion - start) / FADE_OUT_SECONDS);
        }
        self.fade(index)
            .map_or(own, |(fade, t)| mix(fade.from(across).0, own, fade.at(t, across)))
    }

    /// Whether Flow's flood is crossing a just-built maze.
    pub(super) fn is_flooding(&self) -> bool {
        self.flood.is_some() && self.settling.is_some()
    }

    /// Whether the cells are still turning to their own colours.
    pub(super) fn is_settling(&self) -> bool {
        self.settling.is_some()
    }

    /// How far Flow's flood has come at `motion` seconds, as a share of a settling, and how far
    /// off the cell `index` lies, as a share of the farthest; none where it does not reach.
    pub(super) fn flood_at(&self, index: usize, motion: f32) -> Option<(f32, f32)> {
        let (flood, (_, start)) = (self.flood.as_ref()?, self.settling.as_ref()?);
        let share = flood.get(index).copied().filter(|share| !share.is_nan())?;
        Some(((motion - start) / FADE_OUT_SECONDS, share))
    }

    /// Keeps the paused newest cell `index` alive, its middle at `centre`: it starts a ripple as
    /// often as ripples may start and, with `pop`, grows again every
    /// [`PAUSED_POP_SECONDS`](crate::gui::lighting::PAUSED_POP_SECONDS).
    pub(super) fn pulse_at(&mut self, index: usize, centre: Point, ripple: bool, pop: bool) {
        if ripple {
            self.ripple(centre);
        }
        if pop && self.motion - self.born[index] >= crate::gui::lighting::PAUSED_POP_SECONDS {
            self.born[index] = self.motion;
            self.fresh.push(index);
        }
    }

    /// The ripples running at `motion` seconds of the motion clock.
    pub(super) fn pulses_at(&self, motion: f32) -> Vec<Pulse> {
        self.pulses
            .iter()
            .map(|&(at, born)| Pulse { at, age: motion - born })
            .filter(|pulse| (0.0..PULSE_SECONDS).contains(&pulse.age))
            .collect()
    }

    /// Moves the flow band on by `seconds` at `speed` route cells a second.
    pub(super) fn advance_flow(&mut self, seconds: f32, speed: f32) {
        if !self.flow.is_empty() {
            self.flow_head = (self.flow_head.0 + seconds * speed, speed);
        }
    }

    /// Whether something drawn moves on its own while the run is paused, with `effects` at
    /// `motion` seconds of the motion clock: a ripple still running, a cell still growing, the
    /// cells settling, the band along a route, or the beacon or the frontier doors breathing.
    pub(super) fn is_moving(&self, effects: &EffectOptions, motion: f32) -> bool {
        let shown = effects.effects;
        let age = |born: f32| motion - born;
        let rippling = shown.ripple && self.pulses.iter().any(|&(_, born)| age(born) < PULSE_SECONDS);
        let popping = shown.along.pop
            && (self.fresh.iter()).any(|&index| (0.0..effects::POP_SECONDS).contains(&age(self.born[index])));
        let flowing = shown.along.flow && !self.flow.is_empty();
        let breathing = (shown.along.beacon || shown.along.frontier) && !shown.calm;
        rippling || popping || flowing || breathing || self.settling.is_some() || self.transitioning()
    }

    /// Works out the open doors a solve left behind on `maze`, marked as `marks` say: cells it is
    /// done with, not among those it is visiting now, that still have an open neighbour it has not
    /// reached.
    pub(super) fn refresh_frontier(&mut self, maze: &Maze, marks: &[Option<Mark>]) {
        let (grid, cols) = (maze.grid(), maze.cols());
        let unreached =
            |cell: usize| maze.data[cell / cols][cell % cols] == OPEN && Stage::of(marks[cell]) == Stage::Unreached;
        let around = |cell: usize| {
            let around = grid.neighbours(cell);
            note(Work::Neighbours, around.len());
            around
        };
        let ways = |cell: usize| -> Vec<usize> {
            if Stage::of(marks[cell]) != Stage::Passed {
                return vec![];
            }
            around(cell).into_iter().filter(|&next| unreached(next)).collect()
        };
        let mut turned = std::mem::take(&mut self.turned);
        let (cells, mut frontier): (Vec<usize>, _) = match self.frontier.take() {
            // Only the cells that changed and those beside them can have opened or closed a way.
            Some(frontier) => {
                turned.sort_unstable();
                turned.dedup();
                let beside: Vec<usize> = turned.iter().flat_map(|&cell| around(cell)).collect();
                turned.extend(beside);
                turned.sort_unstable();
                turned.dedup();
                (turned, frontier)
            }
            None => ((0..marks.len()).collect(), ByCell::default()),
        };
        for cell in cells {
            let ways = ways(cell);
            if ways.is_empty() {
                frontier.remove(&cell);
            } else {
                frontier.insert(cell, ways);
            }
        }
        self.frontier = Some(frontier);
    }

    /// Whether the frontier kept up to date is the one worked out from the start.
    #[cfg(test)]
    pub(super) fn frontier_holds(&mut self, maze: &Maze, marks: &[Option<Mark>]) -> bool {
        let kept = self.frontier.clone();
        self.forget_frontier();
        self.refresh_frontier(maze, marks);
        kept == self.frontier
    }

    /// Forgets the frontier, as when cells open or close.
    pub(super) fn forget_frontier(&mut self) {
        self.frontier = None;
        self.turned.clear();
    }

    /// The cells that `along` changes on their own, some more than once and some unchanged after all.
    pub(super) fn changed_along(&self, along: Along) -> Vec<usize> {
        let mut cells = vec![];
        if along.trail || along.pop {
            cells.extend_from_slice(&self.fresh);
            cells.extend(self.changing_cells());
        }
        if along.frontier {
            cells.extend(self.frontier.iter().flatten().map(|(&cell, _)| cell));
        }
        if along.flow {
            let route = self.flow.len();
            let (head, speed) = self.flow_head;
            let lit = effects::flow_span(head, route as f32, speed);
            cells.extend(
                self.flow[lit.start.min(route)..lit.end.min(route)]
                    .iter()
                    .map(|&(cell, _)| cell),
            );
        }
        cells
    }

    /// How many frontier doors show.
    pub(super) fn doors(&self) -> usize {
        self.frontier.as_ref().map_or(0, |frontier| frontier.len())
    }

    /// The cells a cell of the frontier last worked out opens to; none off it.
    pub(super) fn ways_on(&self, index: usize) -> Option<&[usize]> {
        self.frontier.as_ref()?.get(&index).map(Vec::as_slice)
    }

    /// Sets the `route` the flow band travels along, through cells with their middles at `centres`
    /// and across `seam`; an empty one leaves no band. Returns whether it changed.
    pub(super) fn set_flow(
        &mut self,
        route: impl ExactSizeIterator<Item = usize> + Clone,
        centres: &[Point],
        seam: &Seam,
    ) -> bool {
        if self.flow.len() == route.len() && self.flow.iter().map(|&(index, _)| index).eq(route.clone()) {
            return false;
        }
        let mut along = 0.0;
        let mut last: Option<usize> = None;
        self.flow = route
            .map(|index| {
                if let Some(last) = last {
                    along += seam.distance(centres[last], centres[index]);
                }
                last = Some(index);
                (index, along)
            })
            .collect();
        self.flow_at.clear();
        self.flow_index.clear();
        self.flow_head = (0.0, self.flow_head.1);
        if !self.flow.is_empty() {
            self.flow_at.resize(centres.len(), f32::NAN);
            self.flow_index.resize(centres.len(), f32::NAN);
            for (place, &(index, along)) in self.flow.iter().enumerate() {
                self.flow_at[index] = along;
                self.flow_index[index] = place as f32;
            }
        }
        true
    }

    /// How long the flow band's route is, in maze units.
    pub(super) fn flow_length(&self) -> f32 {
        self.flow.last().map_or(0.0, |&(_, along)| along)
    }

    /// How far along that route a cell lies, in maze units, if it is on it.
    pub(super) fn flow_along(&self, index: usize) -> Option<f32> {
        self.flow_at.get(index).copied().filter(|at| !at.is_nan())
    }

    /// A cell's place on that route, counted in cells from the start, if it is on it.
    pub(super) fn flow_place(&self, index: usize) -> Option<f32> {
        self.flow_index.get(index).copied().filter(|place| !place.is_nan())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maze::Wrap;

    const VISITING: Option<Mark> = Some(Mark::Visiting(Rank::MAX));

    #[test]
    fn ripples_keep_their_gap_and_their_limit() {
        let mut run = Run::new(100);
        let _ = run.set_clocks(1.0, 1.0);
        run.note_change(0, (0.0, 0.0), None, VISITING);
        run.note_change(1, (1.0, 0.0), None, VISITING);
        assert_eq!(run.pulses, [((0.0, 0.0), 1.0)], "the second comes too soon");
        assert!(!run.may_ripple());
        assert_eq!((run.reached[1], run.born[1]), (1.0, 1.0), "though it is reached");
        for step in 0..2 * MOST_PULSES {
            let _ = run.set_clocks(1.0, 2.0 + step as f32 * (PULSE_GAP + 0.001));
            run.note_change(2 + step, (step as f32, 0.0), None, VISITING);
        }
        assert_eq!(run.pulses.len(), MOST_PULSES);
        assert_eq!(run.pulses.last().unwrap().0.0, (2 * MOST_PULSES - 1) as f32, "the newest stay");
        run.step_back([0]);
        assert!(run.pulses.is_empty() && run.reached[0] == f32::NEG_INFINITY && run.reached[1] == 1.0);
        assert!(run.may_ripple());
    }

    #[test]
    fn settling_ends_after_its_second_and_takes_the_flood_along() {
        let mut run = Run::new(1);
        assert!(!run.set_clocks(5.0, 5.0), "nothing to recolour");
        run.settle(vec![Color32::BLACK], Some(vec![0.5]));
        assert!(run.is_settling() && run.is_flooding());
        assert_eq!(run.settled(0, Color32::WHITE, None), Color32::BLACK);
        assert!(run.set_clocks(5.0, 5.0 + FADE_OUT_SECONDS / 2.0));
        assert_eq!(run.flood_at(0, 5.0 + FADE_OUT_SECONDS / 2.0), Some((0.5, 0.5)));
        assert!(run.set_clocks(5.0, 5.0 + FADE_OUT_SECONDS), "once more, for the cells' own colours");
        assert!(!run.is_settling() && !run.is_flooding());
        assert_eq!(run.settled(0, Color32::WHITE, None), Color32::WHITE);
        assert!(!run.set_clocks(5.0, 9.0));
    }

    #[test]
    fn a_route_over_a_joined_edge_counts_the_short_way_and_outlives_a_run() {
        let maze = crate::engine::wrapped_blank(UnitShape::Square, 20, 20, Wrap::Both, 1.0).unwrap();
        let (_, polygons) = maze.grid().layout(1.0);
        let centres: Vec<Point> = polygons.iter().map(|polygon| centre(polygon)).collect();
        let seam = Seam::of(&maze, &polygons);
        let mut run = Run::new(centres.len());
        let mut length = |route: [usize; 4]| {
            assert!(run.set_flow(route.into_iter(), &centres, &seam));
            assert!(!run.set_flow(route.into_iter(), &centres, &seam), "the same route");
            run.flow_length()
        };
        let (inside, over) = (length([5, 6, 7, 8]), length([18, 19, 0, 1]));
        assert!((over - inside).abs() < 1e-2, "{over} {inside}");
        run.forget();
        assert_eq!((run.flow_place(0), run.flow_place(5)), (Some(2.0), None));
        assert!((run.flow_along(1).unwrap() - over).abs() < 1e-6);
    }

    #[test]
    fn the_frontier_is_worked_out_again_once_marks_change() {
        let maze = Maze::new(UnitShape::Square, 1, 4, OPEN);
        let mut marks = vec![None; 4];
        let mut run = Run::new(4);
        let frontier = |run: &Run| (0..4).filter(|&cell| run.ways_on(cell).is_some()).collect::<Vec<_>>();
        marks[0] = Some(Mark::Traversed);
        run.refresh_frontier(&maze, &marks);
        assert_eq!(frontier(&run), [0]);
        marks[1] = Some(Mark::Traversed);
        run.note_change(1, (0.0, 0.0), None, marks[1]);
        assert_eq!(frontier(&run), [0], "as it was until asked for");
        run.refresh_frontier(&maze, &marks);
        assert_eq!(frontier(&run), [1], "the first has no unreached neighbour left");
    }
}
