//! The formulas behind the visual effects. Distances and sizes are in screen points, taken from
//! the canvas's shorter side, so an effect covers the same share of the window at any cell count
//! and any zoom. A few limits follow the size of a cell on screen instead, so that cells never
//! crash into each other and a coarse maze still shows every effect.

use std::ops::RangeInclusive;

/// How far the torch reaches, as a share of the canvas's shorter side.
const TORCH_REACH: f32 = 0.34;
/// How much of that reach is lit evenly, before the light eases off.
const TORCH_CORE: f32 = 0.18;
/// How much of their own colour cells beyond the torch keep, the rest being the background
/// (0 = background, 1 = untouched), at strength 1.
const TORCH_AMBIENT: f32 = 0.62;
/// The least of their own colour the torch may leave distant cells, however strong.
const DARKEST_AMBIENT: f32 = 0.2;

/// The most of the accent any cell takes from the effects along the run, however strong.
const MOST_TINT: f32 = 0.9;

/// How far ripples reach, as a share of the canvas's shorter side.
const RIPPLE_REACH: f32 = 0.25;
/// How wide a ripple's ring is, as a share of the canvas's shorter side.
const WAVELENGTH: f32 = 0.08;
/// How much of that width leads the crest; the rest trails off behind it.
const RIPPLE_LEAD: f32 = 0.25;
/// How long the ripple a newly reached cell starts lasts, in seconds of the run.
pub(crate) const PULSE_SECONDS: f32 = 3.0;
/// The least time between two ripples starting, in seconds of the run: a second, a slow pulse,
/// well under three brightenings a second (WCAG 2.3.1), and a fast run does not set off a ripple on
/// every cell.
pub(crate) const PULSE_GAP: f32 = 1.0;
/// The most ripples running at once: as many as can start within a ripple's life.
pub(crate) const MOST_PULSES: usize = 4;
/// How long the burst along the route takes when a solve ends, in
/// seconds.
pub(super) const FINALE_SECONDS: f32 = 1.0;
/// How long that burst's band is, as a share of the canvas's shorter side.
const FINALE_BAND: f32 = 0.15;
/// How much of the bright colour the middle of that band takes, at strength 1.
const FINALE_PEAK: f32 = 0.7;
/// How fast ripples travel, in shares of the canvas's shorter side per second.
const RIPPLE_SPEED: f32 = 0.08;
/// How far the shape ripple pushes cells at its crest, as a share of the canvas's shorter side.
const RIPPLE_PUSH: f32 = 0.006;
/// The shape ripple never pushes a cell further than this share of a cell.
const PUSH_CELLS: f32 = 0.35;
/// Ripples push cells only from this size on screen, in points, and in full from the second: smaller ones would tear
/// thin walls apart.
const PUSHED_CELLS: (f32, f32) = (6.0, 10.0);
/// How much of the bright accent a ripple's crest gives a cell, at strength 1.
const RIPPLE_PEAK: f32 = 0.55;

/// How long a newly reached cell keeps its trail, in seconds, and the least at speed.
const TRAIL_SECONDS: f32 = 2.0;
const TRAIL_LEAST: f32 = 0.7;
/// How many steps a second the trail keeps its whole time up to; faster runs shorten it, so that two legs side by side
/// stay two.
const TRAIL_PACE: f32 = 40.0;
/// How much of the accent a cell takes the moment it is reached, at strength 1.
const TRAIL_PEAK: f32 = 0.9;
/// How the trail eases out: under 1, a cell keeps most of its trail for longer, then lets it go.
const TRAIL_EASE: f32 = 0.6;
/// How much of the trail is its clear head, which goes within this part of its time.
const TRAIL_HEAD: (f32, f32) = (0.2, 0.2);
/// How long a newly reached cell takes to grow to full size, in seconds.
pub(super) const POP_SECONDS: f32 = 0.6;
/// How large a newly reached cell starts, at strength 1.
const POP_FROM: f32 = 0.35;
/// The smallest a newly reached cell may start, however strong.
const POP_SMALLEST: f32 = 0.2;
/// How far a growing cell overshoots before it settles, as a share of how far it grows: a pop
/// rather than a fade-in.
const POP_OVERSHOOT: f32 = 1.70158;
/// How many cells a second grow in full; more grow less, down to the least share, so that a broad wave leaves no gaps.
const POP_PACE: f32 = 25.0;
const POP_LEAST: f32 = 0.35;
/// The largest a growing cell is drawn, so that it never covers a wall.
const POP_LARGEST: f32 = 1.06;
/// How much of its own colour a cell the run has not reached keeps under Reveal, at strength 1.
const REVEAL_KEPT: f32 = 0.2;
/// How strongly a side of a room shows as the mouse first sees it, and how wide its strokes are, as a share of a cell.
pub(super) const SIDE_PEAK: f32 = 0.95;
pub(super) const SIDE_WIDTH: f32 = 0.14;
/// The part of its time it shows in full, and how much wider than its own width it starts.
const SIDE_HELD: f32 = 0.3;
const SIDE_SWELL: f32 = 0.7;
/// How many steps of the mouse it shows for, and the least and the most seconds.
const SIDE_STEPS: f32 = 8.0;
const SIDE_SECONDS: (f32, f32) = (0.4, 1.2);
/// How far apart a wall and a passage the run has not reached stay under Reveal and Torch together, as the eye sees
/// them (0.1 is plain to see).
const REVEAL_APART: f64 = 0.13;
/// The most of its own colour that may take, so that what is not reached is always darker than what the torch alone
/// leaves.
const REVEAL_MOST_KEPT: f32 = 0.45;
/// How much of its own colour a cell the run stepped back past keeps under Backtrack, at strength 1.
const BACKTRACK_KEPT: f32 = 0.68;
/// How grey a cell the run stepped back past turns (0 = its colour, 1 = grey), at strength 1.
const BACKTRACK_GREY: f32 = 0.45;
/// How far a frontier cell's door moves toward the colour opposite its own lightness, at strength 1.
const FRONTIER_PEAK: f32 = 0.6;
/// How often the doors breathe, in times a second: slow, far below three flashes a second.
const FRONTIER_HERTZ: f32 = 0.5;
/// How far the doors dim between breaths, as a share of their brightest.
const FRONTIER_DIP: f32 = 0.3;
/// How large a door is drawn inside its cell, leaving a ring of the cell's own colour around it.
pub(super) const FRONTIER_INSET: f32 = 0.8;
/// How long the band travelling along the route is, in route cells, at least and at most, and as a share of a route
/// between: on a short one it is short, so that it is seen to move.
const FLOW_BAND_CELLS: (f32, f32) = (3.0, 10.0);
const FLOW_BAND_SHARE: f32 = 0.35;
/// How many of those cells the band's nose takes to brighten.
const FLOW_NOSE: f32 = 1.0;
/// How the band dims behind its nose: over 1, its tail is long and quiet.
const FLOW_TAIL: f32 = 1.7;
/// The least time a pass of the band takes, in seconds, so no cell lights more than three times
/// a second (WCAG 2.3.1).
const FLOW_LEAST_PASS: f32 = 1.0 / 3.0;
/// How much of the bright colour the middle of the band takes, at strength 1.
const FLOW_PEAK: f32 = 0.9;
/// The least of its own colour a faded cell keeps, however strong.
const LEAST_KEPT: f32 = 0.1;

/// The strengths offered: half as large and strong as usual, up to twice.
pub(crate) const STRENGTHS: RangeInclusive<f32> = 0.5..=2.0;

/// The effects' sizes and amounts on one canvas, in points.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Sizes {
    pub(super) torch: f32,
    pub(super) ripple: f32,
    wavelength: f32,
    /// How fast ripples travel, in points per second.
    pub(super) speed: f32,
    pub(super) push: f32,
    strength: f32,
    /// How long the band of the burst at a solve's end is, in points.
    finale_band: f32,
}

impl Sizes {
    /// The sizes on a canvas whose shorter side is `side` points, with cells about `cell` points
    /// across, all scaled by `strength`.
    pub(crate) fn new(side: f32, cell: f32, strength: f32) -> Self {
        let strength = strength.clamp(*STRENGTHS.start(), *STRENGTHS.end());
        let reach = side * strength;
        Self {
            torch: TORCH_REACH * reach,
            ripple: RIPPLE_REACH * reach,
            wavelength: (WAVELENGTH * side).max(f32::EPSILON),
            speed: RIPPLE_SPEED * side,
            push: (RIPPLE_PUSH * reach).min(PUSH_CELLS * cell)
                * ((cell - PUSHED_CELLS.0) / (PUSHED_CELLS.1 - PUSHED_CELLS.0)).clamp(0.0, 1.0),
            strength,
            finale_band: (FINALE_BAND * reach).max(f32::EPSILON),
        }
    }
}

/// A 150 ms fade at the default 100 steps/s. A fourth root keeps fades visible across
/// the logarithmic speed slider: every 16-fold speed increase halves their duration.
pub(super) fn transition_seconds(steps_per_second: f32, strength: f32) -> f32 {
    let scale = (100.0 / steps_per_second.max(1.0)).sqrt().sqrt();
    (0.15 * scale).clamp(0.05, 0.4) * strength
}

/// 1 at the centre, easing to 0 at `radius` and beyond.
pub(super) fn smooth_falloff(distance: f32, radius: f32) -> f32 {
    if radius <= 0.0 {
        return 0.0;
    }
    let t = (distance / radius).clamp(0.0, 1.0);
    1.0 - t * t * (3.0 - 2.0 * t)
}

/// How strongly the ring of a ripple that started `age` seconds ago shows `distance` points from
/// where it started: the most on the ring, which widens over time, and fading as it ages. It rises at once and trails
/// off softly behind.
pub(crate) fn ring(distance: f32, age: f32, sizes: &Sizes) -> f32 {
    if !(0.0..PULSE_SECONDS).contains(&age) {
        return 0.0;
    }
    if !ring_span(age, sizes).contains(&distance) {
        return 0.0;
    }
    let ahead = distance - age * sizes.speed;
    let lead = RIPPLE_LEAD * sizes.wavelength;
    let t = ahead.abs() / if ahead > 0.0 { lead } else { sizes.wavelength - lead };
    if t >= 1.0 {
        return 0.0;
    }
    let shape = if ahead > 0.0 { 1.0 - t * t } else { (1.0 - t) * (1.0 - t) };
    shape * (1.0 - age / PULSE_SECONDS) * smooth_falloff(distance, sizes.ripple)
}

/// How near to where it started and how far from it the ring of a ripple that started `age` seconds ago shows, in points.
pub(super) fn ring_span(age: f32, sizes: &Sizes) -> std::ops::Range<f32> {
    let crest = age * sizes.speed;
    let lead = RIPPLE_LEAD * sizes.wavelength;
    (crest - (sizes.wavelength - lead)).max(0.0)..(crest + lead).min(sizes.ripple)
}

/// How far from where it started a ripple's ring can show, in points.
#[cfg(test)]
pub(super) fn ring_reach(sizes: &Sizes) -> f32 {
    (PULSE_SECONDS * sizes.speed + RIPPLE_LEAD * sizes.wavelength).min(sizes.ripple)
}

/// Where the band of the burst that started `age` seconds ago has come to, in points
/// from where it started, on a way `length` points long; none before it starts or once it has
/// passed the end.
pub(super) fn finale_front(age: f32, length: f32, sizes: &Sizes) -> Option<f32> {
    (0.0..FINALE_SECONDS)
        .contains(&age)
        .then_some(age / FINALE_SECONDS * (length + sizes.finale_band))
}

/// How much of the bright colour a cell `behind` points behind the burst's front takes.
pub(super) fn finale(behind: f32, sizes: &Sizes) -> f32 {
    if !(0.0..=sizes.finale_band).contains(&behind) {
        return 0.0;
    }
    (FINALE_PEAK * sizes.strength).min(1.0) * (std::f32::consts::PI * behind / sizes.finale_band).sin()
}

/// The effects that change colours.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Tints {
    pub(crate) torch: bool,
}

/// The colour of a cell `distance` points from the lit cell, from its own colour `base`, the
/// `background` the torch fades toward, the `bright` accent the ripples' rings tint toward and how
/// strongly they show on it, `ripple`.
pub(crate) fn color_effect(
    base: [u8; 4],
    background: [u8; 3],
    bright: [u8; 3],
    distance: f32,
    ripple: f32,
    sizes: &Sizes,
    Tints { torch }: Tints,
) -> [u8; 4] {
    let lit = if torch { torchlight(distance, sizes) } else { 1.0 };
    let faded = |channel: usize| fade(base[channel] as f32, background[channel], lit).clamp(0.0, 255.0) as u8;
    let faded = [faded(0), faded(1), faded(2), base[3]];
    mix(faded, bright, ripple_tint(ripple, sizes))
}

/// How much of the bright accent the ripples' rings give a cell they show on with `ripple`.
pub(super) fn ripple_tint(ripple: f32, sizes: &Sizes) -> f32 {
    (RIPPLE_PEAK * sizes.strength).min(MOST_TINT) * ripple.clamp(0.0, 1.0)
}

/// How much of its own colour the torch leaves a cell `distance` points from the lit one.
pub(crate) fn torchlight(distance: f32, sizes: &Sizes) -> f32 {
    let ambient = ambient(sizes);
    let core = TORCH_CORE * sizes.torch;
    ambient + (1.0 - ambient) * smooth_falloff((distance - core).max(0.0), sizes.torch - core)
}

/// How much of their own colour the torch leaves cells beyond its reach.
pub(super) fn ambient(sizes: &Sizes) -> f32 {
    (1.0 - (1.0 - TORCH_AMBIENT) * sizes.strength).max(DARKEST_AMBIENT)
}

/// A colour channel moved toward the background's, keeping `kept` of its own (1 = untouched).
pub(super) fn fade(channel: f32, background: u8, kept: f32) -> f32 {
    background as f32 + (channel - background as f32) * kept
}

/// How much of their own colour cells keep where an effect that fades them keeps `kept` at
/// strength 1.
fn kept(kept: f32, sizes: &Sizes) -> f32 {
    (1.0 - (1.0 - kept) * sizes.strength).clamp(LEAST_KEPT, 1.0)
}

/// The colour the effects tint toward on `background`: the accent on a light one, where a paler colour would sink into
/// it, and otherwise the [`lighter`] one.
pub(crate) fn bright(accent: [u8; 3], background: [u8; 3]) -> [u8; 3] {
    let [r, g, b] = background;
    if luma([r, g, b, 255]) >= 128.0 { accent } else { lighter(accent) }
}

/// The accent halfway to white, so that it stands out on any dark cell, however close the accent is to the cells' own
/// colours.
pub(super) fn lighter(accent: [u8; 3]) -> [u8; 3] {
    let [r, g, b, _] = mix([accent[0], accent[1], accent[2], 255], [255; 3], 0.5);
    [r, g, b]
}

/// `base` moved `amount` of the way toward `toward` (0 = untouched, 1 = all the way).
pub(crate) fn mix(base: [u8; 4], toward: [u8; 3], amount: f32) -> [u8; 4] {
    let amount = amount.clamp(0.0, 1.0);
    let channel = |i: usize| (base[i] as f32 + (toward[i] as f32 - base[i] as f32) * amount).round() as u8;
    [channel(0), channel(1), channel(2), base[3]]
}

/// How much of the accent a cell reached `age` seconds ago takes: the most at once, easing out to
/// none after [`TRAIL_SECONDS`], so the tail stays bright for a while before it goes.
pub(crate) fn trail(age: f32, sizes: &Sizes) -> f32 {
    trail_peak(sizes) * trail_fraction(age)
}

pub(super) fn trail_peak(sizes: &Sizes) -> f32 {
    (TRAIL_PEAK * sizes.strength).min(MOST_TINT)
}

pub(super) fn trail_fraction(age: f32) -> f32 {
    if !(0.0..TRAIL_SECONDS).contains(&age) {
        return 0.0;
    }
    let (gone, (head, soon)) = (age / TRAIL_SECONDS, TRAIL_HEAD);
    let fresh = (1.0 - gone / soon).max(0.0);
    head * fresh * fresh + (1.0 - head) * (1.0 - gone).powf(TRAIL_EASE)
}

/// How many times faster than usual the trail of a run at `steps_per_second` goes.
pub(crate) fn trail_haste(steps_per_second: f32) -> f32 {
    let seconds = TRAIL_SECONDS * (TRAIL_PACE / steps_per_second.max(TRAIL_PACE)).sqrt();
    TRAIL_SECONDS / seconds.max(TRAIL_LEAST)
}

/// How much of its growing a cell shows of a run at `steps_per_second`, from 1 down.
pub(super) fn pop_share(steps_per_second: f32) -> f32 {
    (POP_PACE / steps_per_second.max(POP_PACE)).sqrt().max(POP_LEAST)
}

/// Whether a cell reached `age` seconds ago still shows its trail or is still growing.
pub(crate) fn recent(age: f32) -> bool {
    (0.0..TRAIL_SECONDS.max(POP_SECONDS)).contains(&age)
}

/// How large a cell reached `age` seconds ago is drawn: small at once, growing a little past full
/// size (never beyond [`POP_LARGEST`]) and settling at full size after [`POP_SECONDS`]. It grows by a `share` of the usual.
pub(super) fn pop(age: f32, share: f32, sizes: &Sizes) -> f32 {
    if !(0.0..POP_SECONDS).contains(&age) {
        return 1.0;
    }
    let from = (1.0 - (1.0 - POP_FROM) * sizes.strength * share).max(POP_SMALLEST);
    let t = age / POP_SECONDS;
    // Back-out: overshoots, then settles.
    let rest = t - 1.0;
    let eased = 1.0 + (POP_OVERSHOOT + 1.0) * rest * rest * rest + POP_OVERSHOOT * rest * rest;
    (from + (1.0 - from) * eased).min(POP_LARGEST)
}

/// How strongly a side of a room shows `age` seconds after the mouse first saw it, of the `seconds` it shows for, from 1
/// to 0, and how many times its own width it has: wider at first, unless it is `still`. None once it is over.
pub(super) fn side(age: f32, seconds: f32, still: bool) -> Option<(f32, f32)> {
    let gone = age / seconds;
    if !(0.0..1.0).contains(&gone) {
        return None;
    }
    let left = 1.0 - ((gone - SIDE_HELD) / (1.0 - SIDE_HELD)).max(0.0);
    let swell = (1.0 - gone / SIDE_HELD).max(0.0);
    Some((left * left * (3.0 - 2.0 * left), if still { 1.0 } else { 1.0 + SIDE_SWELL * swell * swell }))
}

/// How long the sides the mouse sees show at `steps_per_second`: for a few steps, within what the eye can follow.
pub(super) fn side_seconds(steps_per_second: f32) -> f32 {
    (SIDE_STEPS / steps_per_second.max(f32::EPSILON)).clamp(SIDE_SECONDS.0, SIDE_SECONDS.1)
}

/// A cell the run has not reached yet, sunk toward the background as under fog. Where the torch leaves the cell `lit`
/// of its colour it sinks only so far that `least` is left after both.
pub(crate) fn unreached(lit: f32, least: f32, base: [u8; 4], background: [u8; 3], sizes: &Sizes) -> [u8; 4] {
    let left = kept(REVEAL_KEPT, sizes).max(least / lit.max(f32::EPSILON)).min(1.0);
    mix(base, background, 1.0 - left)
}

/// The least of their own colours a `passage` and a `wall` may keep on `background` while the eye still tells them apart.
pub(crate) fn least_kept(passage: [u8; 4], wall: [u8; 4], background: [u8; 3]) -> f32 {
    let packed = |[r, g, b, _]: [u8; 4]| u32::from_be_bytes([0, r, g, b]);
    let told = |kept: f32| {
        let sunk = |colour| packed(mix(colour, background, 1.0 - kept));
        crate::cli::apart(sunk(passage), sunk(wall)) >= REVEAL_APART
    };
    let (mut hidden, mut seen) = (0.0, REVEAL_MOST_KEPT);
    for _ in 0..6 {
        let middle = (hidden + seen) / 2.0;
        if told(middle) { seen = middle } else { hidden = middle }
    }
    seen
}

/// A cell the run stepped back past, greyed and sunk toward the background.
pub(crate) fn left_behind(base: [u8; 4], background: [u8; 3], sizes: &Sizes) -> [u8; 4] {
    let grey = mix(base, [luma(base).round() as u8; 3], (BACKTRACK_GREY * sizes.strength).min(1.0));
    mix(grey, background, 1.0 - kept(BACKTRACK_KEPT, sizes))
}

/// How light a colour looks, from 0 to 255.
pub(super) fn luma(colour: [u8; 4]) -> f32 {
    0.299 * colour[0] as f32 + 0.587 * colour[1] as f32 + 0.114 * colour[2] as f32
}

/// The colour a frontier door on a cell of colour `cell` moves toward: white on a dark cell, black
/// on a light one, so that the door differs from the cells around it whatever the theme.
pub(crate) fn frontier_mark(cell: [u8; 4]) -> [u8; 3] {
    if luma(cell) < 128.0 { [255; 3] } else { [0; 3] }
}

/// How far a frontier door moves toward [`frontier_mark`] at `time` seconds: steady when `still`,
/// otherwise breathing slowly.
pub(crate) fn frontier(time: f32, still: bool, sizes: &Sizes) -> f32 {
    breathe((FRONTIER_PEAK * sizes.strength).min(MOST_TINT), FRONTIER_HERTZ, FRONTIER_DIP, time, still)
}

/// `peak` dimmed by up to `dip` of itself `hertz` times a second at `time` seconds, or held halfway
/// when `still`.
fn breathe(peak: f32, hertz: f32, dip: f32, time: f32, still: bool) -> f32 {
    if still {
        return peak * (1.0 - dip / 2.0);
    }
    let breath = 0.5 + 0.5 * (std::f32::consts::TAU * hertz * time).cos();
    peak * (1.0 - dip * (1.0 - breath))
}

/// How much of the bright colour Beacon's halo takes at its brightest, at strength 1.
const BEACON_PEAK: f32 = 0.8;
/// How often the halo breathes, in times a second: slow, far below three flashes a second.
const BEACON_HERTZ: f32 = 0.5;
/// How far the halo dims between breaths, as a share of its brightest.
const BEACON_DIP: f32 = 0.25;
/// How strongly the halo's inner and outer rings show: brightest beside the start, and one cell off the goal, so that
/// the two differ even while still.
const BEACON_START: (f32, f32) = (1.0, 0.35);
const BEACON_GOAL: (f32, f32) = (0.45, 1.0);
/// The most of the halo a cell takes that lies between a start and a goal close together.
const BEACON_SHARED: f32 = 0.4;

/// How strongly Beacon's halo shows on each of `cells` cells around the `starts` and the `goals`, given each cell's
/// open `neighbours`: on the open cells beside an end and on those beside them, less where the two meet, and
/// never on the ends themselves.
pub(crate) fn halo(
    cells: usize,
    starts: &[usize],
    goals: &[usize],
    neighbours: impl Fn(usize) -> Vec<usize>,
) -> Vec<f32> {
    let is_end = |cell: &usize| starts.contains(cell) || goals.contains(cell);
    let mut halo = rings(cells, starts, BEACON_START, is_end, &neighbours);
    for (shown, goal) in halo.iter_mut().zip(rings(cells, goals, BEACON_GOAL, is_end, &neighbours)) {
        let both = *shown > 0.0 && goal > 0.0;
        *shown = if both { BEACON_SHARED } else { shown.max(goal) };
    }
    halo
}

/// The two rings around the `ends` alone.
fn rings(
    cells: usize,
    ends: &[usize],
    (inside, outside): (f32, f32),
    is_end: impl Fn(&usize) -> bool,
    neighbours: &impl Fn(usize) -> Vec<usize>,
) -> Vec<f32> {
    let mut halo = vec![0.0; cells];
    let inner: Vec<usize> = ends
        .iter()
        .flat_map(|&end| neighbours(end))
        .filter(|next| !is_end(next))
        .collect();
    for &cell in &inner {
        for next in neighbours(cell) {
            if !is_end(&next) && halo[next] == 0.0 {
                halo[next] = outside;
            }
        }
    }
    for &cell in &inner {
        halo[cell] = inside;
    }
    halo
}

/// How much of the bright colour Beacon's halo gives a cell at `time` seconds: steady when `still`,
/// otherwise breathing slowly.
pub(crate) fn beacon(time: f32, still: bool, sizes: &Sizes) -> f32 {
    breathe((BEACON_PEAK * sizes.strength).min(MOST_TINT), BEACON_HERTZ, BEACON_DIP, time, still)
}

/// How wide the flood's wave is, as a share of the distance to the farthest cell.
const FLOOD_BAND: f32 = 0.25;
/// How much of the bright colour the middle of the flood's wave takes, at strength 1.
const FLOOD_PEAK: f32 = 0.6;

/// How much of the bright colour the flood gives a cell `share` of the way to the farthest cell,
/// `progress` of the way through the flood (0 = starting, 1 = done): one wave from the start
/// outward, gone when it ends.
pub(super) fn flood(progress: f32, share: f32, sizes: &Sizes) -> f32 {
    if !(0.0..1.0).contains(&progress) {
        return 0.0;
    }
    let behind = progress * (1.0 + FLOOD_BAND) - share;
    if !(0.0..=FLOOD_BAND).contains(&behind) {
        return 0.0;
    }
    (FLOOD_PEAK * sizes.strength).min(MOST_TINT) * (std::f32::consts::PI * behind / FLOOD_BAND).sin()
}

/// How long the band is on a route of `cells` cells, in cells.
pub(crate) fn flow_band(cells: f32) -> f32 {
    (FLOW_BAND_SHARE * cells).clamp(FLOW_BAND_CELLS.0, FLOW_BAND_CELLS.1)
}

/// How many route cells one pass of the band covers, its gap included, on a route of `cells`
/// cells crossed at `speed` cells a second: the route, the band entering and leaving, and one band
/// length of gap, but never less than [`FLOW_LEAST_PASS`] of travel.
pub(super) fn flow_period(cells: f32, speed: f32) -> f32 {
    (cells + 2.0 * flow_band(cells)).max(speed * FLOW_LEAST_PASS)
}

/// The places on such a route the band covers with its head `head` cells on since the route was set, which may go past
/// the route's end.
pub(super) fn flow_span(head: f32, cells: f32, speed: f32) -> std::ops::Range<usize> {
    let head = head.rem_euclid(flow_period(cells, speed));
    (head - flow_band(cells)).max(0.0).ceil() as usize..head.floor() as usize + 1
}

/// How much of the bright colour the route cell `place` cells from the start takes, with the
/// band's head `head` cells on since the route was set, on a route of `cells` cells crossed at
/// `speed` cells a second: each pass runs from the start to the goal, the most in the band's nose, with a quiet tail
/// behind it.
pub(crate) fn flow(head: f32, place: f32, cells: f32, speed: f32, sizes: &Sizes) -> f32 {
    let behind = head.rem_euclid(flow_period(cells, speed)) - place;
    let band = flow_band(cells);
    if !(0.0..=band).contains(&behind) {
        return 0.0;
    }
    let shape = if behind < FLOW_NOSE {
        behind / FLOW_NOSE
    } else {
        (1.0 - (behind - FLOW_NOSE) / (band - FLOW_NOSE)).powf(FLOW_TAIL)
    };
    (FLOW_PEAK * sizes.strength).min(1.0) * shape
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIDE: f32 = 600.0;

    fn sizes() -> Sizes {
        Sizes::new(SIDE, 20.0, 1.0)
    }

    #[test]
    fn unreached_walls_stay_apart_from_passages_with_the_torch_in_every_theme() {
        let bytes = |colour| crate::gui::canvas::color(colour).to_array();
        let packed = |[r, g, b, _]: [u8; 4]| u32::from_be_bytes([0, r, g, b]);
        for (name, scheme) in crate::gui::themes::all() {
            let [r, g, b, _] = bytes(scheme.color_bg);
            let background = [r, g, b];
            let wall = bytes(scheme.color_block);
            for passage in [scheme.color_open, scheme.color_mud, scheme.color_water].map(bytes) {
                let least = least_kept(passage, wall, background);
                for strength in [0.5, 1.0, 1.5] {
                    let sizes = Sizes::new(600.0, 20.0, strength);
                    for torch in [1.0, ambient(&sizes)] {
                        let fogged = |colour| {
                            let fog = unreached(torch, least, colour, background, &sizes);
                            packed(mix(fog, background, 1.0 - torch))
                        };
                        let told = crate::cli::apart(fogged(passage), fogged(wall));
                        let full = crate::cli::apart(packed(passage), packed(wall));
                        assert!(told > (REVEAL_APART - 0.02).min(full * 0.4), "{name} at {strength}: {told:.3}");
                        assert!(told < full * 0.75, "{name} at {strength}: {told:.3} of {full:.3} is no fog");
                    }
                }
            }
        }
    }

    #[test]
    fn the_newest_cell_stands_out_from_what_is_under_the_fog_in_every_theme() {
        let bytes = |colour| crate::gui::canvas::color(colour).to_array();
        let packed = |[r, g, b, _]: [u8; 4]| u32::from_be_bytes([0, r, g, b]);
        for (name, scheme) in crate::gui::themes::all() {
            let [r, g, b, _] = bytes(scheme.color_bg);
            let background = [r, g, b];
            let accent = crate::gui::look::accent(scheme);
            let bright = bright([accent.r(), accent.g(), accent.b()], background);
            let peak = trail_peak(&sizes());
            let wall = bytes(scheme.color_block);
            let least = least_kept(bytes(scheme.color_open), wall, background);
            let fogged = |colour| packed(unreached(1.0, least, bytes(colour), background, &sizes()));
            // From where the search began to where it has got.
            for reached in [scheme.color_visiting, scheme.color_visiting_peak] {
                let newest = packed(mix(bytes(reached), bright, peak));
                let told = |colour| crate::cli::apart(newest, fogged(colour));
                let (open, wall) = (told(scheme.color_open), told(scheme.color_block));
                assert!(open > 0.15 && wall > 0.15, "{name}: {open:.3} from open ground, {wall:.3} from a wall");
            }
        }
    }

    #[test]
    fn a_dead_end_stays_apart_from_walls_and_from_what_is_not_reached_in_every_theme() {
        let bytes = |colour| crate::gui::canvas::color(colour).to_array();
        let packed = |[r, g, b, _]: [u8; 4]| u32::from_be_bytes([0, r, g, b]);
        for (name, scheme) in crate::gui::themes::all() {
            let [r, g, b, _] = bytes(scheme.color_bg);
            let left = packed(left_behind(bytes(scheme.color_traversed), [r, g, b], &sizes()));
            let from = |other| crate::cli::apart(left, other);
            let (wall, open) = (from(scheme.color_block), from(scheme.color_open));
            assert!(wall > 0.065 && open > 0.12, "{name}: {wall:.3} from a wall, {open:.3} from open ground");
            let passed = from(scheme.color_traversed);
            assert!(passed > 0.045, "{name}: {passed:.3} from a cell the run has passed");
        }
    }

    #[test]
    fn sizes_follow_the_canvas_not_the_cells() {
        let (coarse, fine) = (Sizes::new(SIDE, 60.0, 1.0), Sizes::new(SIDE, 3.0, 1.0));
        assert_eq!(coarse.torch, fine.torch);
        assert_eq!(coarse.ripple, fine.ripple);
        assert!((fine.torch - TORCH_REACH * SIDE).abs() < 1e-3);
        assert_eq!(Sizes::new(2.0 * SIDE, 20.0, 1.0).torch, 2.0 * fine.torch, "a bigger window, a bigger light");
    }

    #[test]
    fn cell_size_limits_the_push() {
        let fine = Sizes::new(SIDE, 3.0, 2.0);
        assert!(fine.push <= PUSH_CELLS * 3.0 + 1e-6, "{}", fine.push);
    }

    #[test]
    fn strength_scales_reach_and_amount() {
        let (weak, strong) = (Sizes::new(SIDE, 20.0, 0.5), Sizes::new(SIDE, 20.0, 2.0));
        assert_eq!(strong.torch, 4.0 * weak.torch);
        assert!(ambient(&strong) < ambient(&weak));
        assert_eq!(Sizes::new(SIDE, 20.0, 9.0), Sizes::new(SIDE, 20.0, 2.0), "out of range is clamped");
    }

    #[test]
    fn rings_stay_bounded() {
        for strength in [0.5, 1.0, 2.0] {
            let sizes = Sizes::new(SIDE, 20.0, strength);
            for distance in [0.0, 10.0, 50.0, 150.0, 1000.0] {
                for age in [0.0, 0.1, 0.3, 0.59, 1.0] {
                    assert!((0.0..=1.0).contains(&ring(distance, age, &sizes)));
                }
            }
        }
    }

    #[test]
    fn no_cell_brightens_more_than_three_times_a_second() {
        // Each ripple crosses a cell once; one starts at most every PULSE_GAP seconds.
        const { assert!(1.0 / PULSE_GAP <= 3.0) };
        const { assert!(MOST_PULSES as f32 >= PULSE_SECONDS / PULSE_GAP, "every ripple started within its life runs") };
    }

    #[test]
    fn a_ripple_tints_dark_cells_toward_the_bright_accent() {
        let sizes = sizes();
        let base = [20, 20, 30, 255];
        let crest = color_effect(base, [0; 3], [240, 200, 255], 0.0, 1.0, &sizes, Tints::default());
        assert!(crest[0] > base[0] + 40 && crest[2] > base[2] + 40, "{crest:?}");
        assert_eq!(color_effect(base, [0; 3], [240, 200, 255], 0.0, 0.0, &sizes, Tints::default()), base);
    }

    #[test]
    fn the_beacon_breathes_slowly_and_holds_still_under_calm() {
        let sizes = sizes();
        let (bright, dim) = (beacon(0.0, false, &sizes), beacon(1.0 / BEACON_HERTZ / 2.0, false, &sizes));
        assert!(bright > dim && dim > 0.0);
        const { assert!(BEACON_HERTZ <= 3.0) };
        assert_eq!(beacon(0.3, true, &sizes), beacon(1.7, true, &sizes));
    }

    #[test]
    fn a_frontier_door_stands_out_from_its_cell_on_dark_and_light_themes() {
        let sizes = sizes();
        for visited in [[40, 30, 90, 255], [70, 110, 160, 255], [200, 190, 250, 255], [235, 235, 220, 255]] {
            for time in [0.0, 1.0 / FRONTIER_HERTZ / 2.0] {
                let door = mix(visited, frontier_mark(visited), frontier(time, false, &sizes));
                assert!((luma(door) - luma(visited)).abs() >= 50.0, "{visited:?} → {door:?}");
            }
        }
    }

    #[test]
    fn frontier_doors_breathe_slowly_and_hold_still_under_calm() {
        let sizes = sizes();
        assert!(frontier(0.0, false, &sizes) > frontier(1.0 / FRONTIER_HERTZ / 2.0, false, &sizes));
        const { assert!(FRONTIER_HERTZ <= 3.0) };
        assert_eq!(frontier(0.3, true, &sizes), frontier(1.7, true, &sizes));
        const { assert!(FRONTIER_INSET < 1.0) };
    }

    #[test]
    fn the_beacon_stays_strong_between_breaths() {
        let sizes = sizes();
        let (bright, dim) = (beacon(0.0, false, &sizes), beacon(1.0 / BEACON_HERTZ / 2.0, false, &sizes));
        assert!(dim >= 0.6 * bright - 1e-6, "{dim} of {bright}");
        assert!(bright > trail(0.5, &sizes) * 0.8);
    }

    #[test]
    fn the_halo_has_two_rings_and_spares_the_ends() {
        // A row of seven cells, the ends at 0 and 6.
        let row = |cell: usize| {
            [cell.checked_sub(1), (cell < 6).then_some(cell + 1)]
                .into_iter()
                .flatten()
                .collect()
        };
        let (start, goal) = (BEACON_START, BEACON_GOAL);
        assert_eq!(halo(7, &[0], &[6], row), [0.0, start.0, start.1, 0.0, goal.1, goal.0, 0.0]);
        // One room apart, the passage between them takes little of either.
        let near = halo(7, &[2], &[4], row);
        assert_eq!(near[2..5], [0.0, BEACON_SHARED, 0.0]);
        assert_eq!((near[1], near[5]), (start.0, goal.0));
    }

    #[test]
    fn the_flood_crosses_once_from_the_start_outward() {
        let sizes = sizes();
        let at = |progress: f32, share: f32| flood(progress, share, &sizes);
        assert!(at(0.1, 0.0) > 0.0 && at(0.1, 0.8) == 0.0, "near cells first");
        assert!(at(0.9, 0.9) > 0.0 && at(0.9, 0.0) == 0.0, "far cells last");
        assert_eq!(at(1.0, 1.0), 0.0, "gone once it ends");
        assert_eq!(at(-0.1, 0.0), 0.0);
    }

    #[test]
    fn a_ring_widens_and_fades_out() {
        let sizes = sizes();
        let crest = |age: f32| age * sizes.speed;
        assert!(ring(crest(0.1), 0.1, &sizes) > ring(crest(0.1) + 20.0, 0.1, &sizes));
        assert!(ring(crest(0.3), 0.3, &sizes) < ring(crest(0.1), 0.1, &sizes), "older rings are fainter");
        assert_eq!(ring(0.0, 0.8, &sizes), 0.0, "the ring has left its middle");
        assert_eq!(ring(crest(0.7), PULSE_SECONDS + 0.1, &sizes), 0.0);
        assert!(ring_reach(&sizes) <= sizes.ripple);
    }

    #[test]
    fn the_run_end_band_crosses_once() {
        let sizes = sizes();
        let length = 500.0;
        assert_eq!(finale_front(-0.1, length, &sizes), None);
        let (early, late) = (finale_front(0.2, length, &sizes).unwrap(), finale_front(0.8, length, &sizes).unwrap());
        assert!(early < late && late <= length + sizes.finale_band);
        assert_eq!(finale_front(FINALE_SECONDS, length, &sizes), None, "gone once it has crossed");
        assert!(finale(sizes.finale_band / 2.0, &sizes) > 0.5);
        assert_eq!(finale(-1.0, &sizes), 0.0);
    }

    #[test]
    fn effects_end_at_their_reach() {
        let sizes = sizes();
        let beyond = sizes.torch.max(sizes.ripple) + 1.0;
        assert_eq!(ring(beyond, 0.3, &sizes), 0.0);
        let base = [80, 120, 200, 255];
        assert_eq!(color_effect(base, [0, 0, 0], [255; 3], beyond, 0.0, &sizes, Tints::default()), base);
    }

    #[test]
    fn smooth_falloff_has_flat_ends() {
        assert_eq!(smooth_falloff(0.0, 5.0), 1.0);
        assert_eq!(smooth_falloff(5.0, 5.0), 0.0);
        assert_eq!(smooth_falloff(10.0, 5.0), 0.0);
        assert_eq!(smooth_falloff(0.0, 0.0), 0.0);
    }

    #[test]
    fn color_effects_preserve_base_when_disabled_and_alpha_when_enabled() {
        let base = [80, 120, 200, 255];
        assert_eq!(color_effect(base, [0; 3], [255; 3], 2.0, 0.0, &sizes(), Tints::default()), base);
        let lit = color_effect(base, [0; 3], [255; 3], 400.0, 0.0, &sizes(), Tints { torch: true });
        assert!(lit[0] < base[0]);
        assert_eq!(lit[3], base[3]);
    }

    #[test]
    fn torch_fades_toward_the_background() {
        let sizes = sizes();
        let (base, background) = ([200, 100, 50, 255], [20, 30, 40]);
        let torch = Tints { torch: true };
        assert_eq!(
            color_effect(base, background, [255; 3], 0.0, 0.0, &sizes, torch),
            base,
            "the lit cell keeps its colour"
        );
        let far = color_effect(base, background, [255; 3], sizes.torch + 1.0, 0.0, &sizes, torch);
        let kept = ambient(&sizes);
        for channel in 0..3 {
            let expected = fade(base[channel] as f32, background[channel], kept) as u8;
            assert_eq!(far[channel], expected, "channel {channel}");
            assert!(far[channel] > (base[channel] as f32 * kept) as u8 || base[channel] <= background[channel]);
        }
    }

    #[test]
    fn trail_fades_to_nothing_within_its_time() {
        let sizes = sizes();
        assert!(trail(0.0, &sizes) > 0.3);
        assert!(trail(0.3, &sizes) < trail(0.1, &sizes));
        assert_eq!(trail(TRAIL_SECONDS, &sizes), 0.0);
        assert_eq!(trail(-0.1, &sizes), 0.0, "not reached yet");
        assert!(!recent(TRAIL_SECONDS) && recent(0.0));
    }

    #[test]
    fn the_trail_lasts_and_keeps_its_tail_bright() {
        let sizes = sizes();
        assert!(trail(1.5, &sizes) > 0.0, "still showing after a second and a half");
        let half = trail(TRAIL_SECONDS / 2.0, &sizes) / trail(0.0, &sizes);
        assert!(half > 0.5, "eases out rather than fading evenly: {half}");
        assert!(trail(0.0, &sizes) <= MOST_TINT);
    }

    #[test]
    fn pop_grows_to_full_size() {
        let sizes = sizes();
        assert!((pop(0.0, 1.0, &sizes) - POP_FROM).abs() < 1e-6);
        assert!(pop(0.05, 1.0, &sizes) > pop(0.0, 1.0, &sizes));
        assert_eq!(pop(POP_SECONDS, 1.0, &sizes), 1.0);
        assert!(pop(0.0, 1.0, &Sizes::new(SIDE, 20.0, 2.0)) >= POP_SMALLEST);
    }

    #[test]
    fn pop_overshoots_a_little_and_settles_in_time() {
        for strength in [0.5, 1.0, 2.0] {
            let sizes = Sizes::new(SIDE, 20.0, strength);
            let most = (0..=600).map(|ms| pop(ms as f32 / 1000.0, 1.0, &sizes)).fold(0.0, f32::max);
            assert!(most > 1.0 && most <= POP_LARGEST, "{most}");
            assert_eq!(pop(POP_SECONDS, 1.0, &sizes), 1.0);
        }
        const { assert!(POP_SECONDS >= 0.6 - 1e-6) };
        const { assert!(crate::gui::lighting::PAUSED_POP_SECONDS > POP_SECONDS) };
    }

    #[test]
    fn fading_effects_keep_some_colour() {
        let (base, background) = ([200, 100, 50, 255], [20, 20, 20]);
        for strength in [0.5, 1.0, 2.0] {
            let sizes = Sizes::new(SIDE, 20.0, strength);
            for faded in [unreached(1.0, 0.0, base, background, &sizes), left_behind(base, background, &sizes)] {
                assert_ne!(faded, base);
                assert!(faded[0] > background[0], "{faded:?}");
                assert_eq!(faded[3], base[3]);
            }
        }
        let grey = left_behind(base, background, &sizes());
        assert!(grey[0] - grey[2] < base[0] - base[2], "greyer: {grey:?}");
    }

    #[test]
    fn the_flow_band_enters_at_the_start_and_passes_to_the_goal() {
        let sizes = sizes();
        let (cells, speed) = (40.0, 10.0);
        let lit = |head: f32| -> Vec<f32> {
            (0..40)
                .map(|place| place as f32)
                .filter(|&place| flow(head, place, cells, speed, &sizes) > 0.0)
                .collect()
        };
        assert!(lit(0.0).is_empty(), "it has not come in yet");
        assert_eq!(lit(2.0), [0.0, 1.0], "it enters at the start");
        assert!(lit(25.0).iter().all(|&place| (25.0 - flow_band(cells)..25.0).contains(&place)), "then moves along");
        assert!(lit(cells + flow_band(cells)).is_empty(), "and leaves past the goal before the next pass");
        assert_eq!(lit(flow_period(cells, speed) + 2.0), [0.0, 1.0], "the next pass starts at the start");
    }

    #[test]
    fn no_route_cell_lights_more_than_three_times_a_second() {
        // A short route at a high speed: each pass takes at least a third of a second.
        let speed = 1000.0;
        assert!(flow_period(5.0, speed) / speed >= FLOW_LEAST_PASS - 1e-6);
        assert_eq!(flow_period(40.0, 10.0), 40.0 + 2.0 * flow_band(40.0), "slow runs keep a band-long gap");
    }
}
