//! The formulas behind the visual effects. Distances and sizes are in screen points, taken from
//! the canvas's shorter side, so an effect covers the same share of the window at any cell count
//! and any zoom. A few limits follow the size of a cell on screen instead, so that cells never
//! crash into each other and a coarse maze still shows every effect.

use std::ops::RangeInclusive;

/// How far the torch reaches, as a share of the canvas's shorter side.
const TORCH_REACH: f32 = 0.30;
/// How much of their own colour cells beyond the torch keep, the rest being the background
/// (0 = background, 1 = untouched), at strength 1.
const TORCH_AMBIENT: f32 = 0.62;
/// The least of their own colour the torch may leave distant cells, however strong.
const DARKEST_AMBIENT: f32 = 0.2;

/// How far the glow reaches, as a share of the canvas's shorter side.
const GLOW_REACH: f32 = 0.08;
/// The glow reaches at least this many cells, so a coarse maze still shows it.
const GLOW_LEAST_CELLS: f32 = 1.5;
/// How much of the glow colour the lit cell takes at strength 1 (0 = none, 1 = all).
const GLOW_PEAK: f32 = 0.38;
/// The most of the glow colour any cell takes, however strong.
const GLOW_MOST: f32 = 0.8;

/// How far the lens reaches, as a share of the canvas's shorter side.
const LENS_REACH: f32 = 0.12;
/// How much larger the lens draws the lit cell, at strength 1.
const ZOOM_STRENGTH: f32 = 0.12;
/// Cells grow or shrink by at most this factor, so the gaps between them survive.
const SCALE_LIMITS: RangeInclusive<f32> = 0.88..=1.12;

/// How far ripples reach, as a share of the canvas's shorter side.
const RIPPLE_REACH: f32 = 0.25;
/// How wide a ripple's ring is, as a share of the canvas's shorter side.
const WAVELENGTH: f32 = 0.06;
/// How long the ripple a newly reached cell starts lasts, in seconds of the run.
pub(crate) const PULSE_SECONDS: f32 = 0.6;
/// The least time between two ripples starting, in seconds of the run, so a fast run does not
/// set off a ripple on every cell.
pub(crate) const PULSE_GAP: f32 = 0.08;
/// The most ripples running at once.
pub(crate) const MOST_PULSES: usize = 12;
/// How long the burst along the route, or the sweep across the maze, takes when a run ends, in
/// seconds.
pub(crate) const FINALE_SECONDS: f32 = 1.0;
/// How long that burst or sweep's band is, as a share of the canvas's shorter side.
const FINALE_BAND: f32 = 0.15;
/// How much of the bright colour the middle of that band takes, at strength 1.
const FINALE_PEAK: f32 = 0.7;
/// How fast ripples travel, in shares of the canvas's shorter side per second.
const RIPPLE_SPEED: f32 = 0.4;
/// How far the shape ripple pushes cells at its crest, as a share of the canvas's shorter side.
const RIPPLE_PUSH: f32 = 0.01;
/// The shape ripple never pushes a cell further than this share of a cell.
const PUSH_CELLS: f32 = 0.35;
/// How much the colour ripple brightens or darkens at its crest, at strength 1.
const COLOUR_RIPPLE_AMPLITUDE: f32 = 0.18;

/// How long a newly reached cell keeps its trail, in seconds.
const TRAIL_SECONDS: f32 = 1.2;
/// How much of the accent a cell takes the moment it is reached, at strength 1.
const TRAIL_PEAK: f32 = 0.8;
/// How long a newly reached cell takes to grow to full size, in seconds.
const POP_SECONDS: f32 = 0.3;
/// How large a newly reached cell starts, at strength 1.
const POP_FROM: f32 = 0.35;
/// The smallest a newly reached cell may start, however strong.
const POP_SMALLEST: f32 = 0.2;
/// How much of its own colour a cell the run has not reached keeps under Reveal, at strength 1.
const REVEAL_KEPT: f32 = 0.2;
/// How much of its own colour a cell the run stepped back past keeps under Backtrack, at strength 1.
const BACKTRACK_KEPT: f32 = 0.45;
/// How grey a cell the run stepped back past turns (0 = its colour, 1 = grey), at strength 1.
const BACKTRACK_GREY: f32 = 0.9;
/// How much of the accent a frontier cell takes, at strength 1.
const FRONTIER_PEAK: f32 = 0.75;
/// How long the band travelling along the route is, as a share of the canvas's shorter side.
const FLOW_BAND: f32 = 0.16;
/// How fast the band travels, in shares of the canvas's shorter side per second.
const FLOW_SPEED: f32 = 0.5;
/// How much of the bright colour the middle of the band takes, at strength 1.
const FLOW_PEAK: f32 = 0.9;
/// The least of its own colour a faded cell keeps, however strong.
const LEAST_KEPT: f32 = 0.1;

/// The strengths offered: half as large and strong as usual, up to twice.
pub(crate) const STRENGTHS: RangeInclusive<f32> = 0.5..=2.0;

/// The effects' sizes and amounts on one canvas, in points.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Sizes {
    pub(crate) torch: f32,
    pub(crate) glow: f32,
    pub(crate) lens: f32,
    pub(crate) ripple: f32,
    wavelength: f32,
    /// How fast ripples travel, in points per second.
    pub(crate) speed: f32,
    pub(crate) push: f32,
    strength: f32,
    /// How long the band of the burst or sweep at a run's end is, in points.
    finale_band: f32,
    /// How long the band travelling along the route is, in points.
    pub(crate) band: f32,
    /// How fast the band travels, in points per second.
    pub(crate) flow_speed: f32,
}

impl Sizes {
    /// The sizes on a canvas whose shorter side is `side` points, with cells about `cell` points
    /// across, all scaled by `strength`.
    pub(crate) fn new(side: f32, cell: f32, strength: f32) -> Self {
        let strength = strength.clamp(*STRENGTHS.start(), *STRENGTHS.end());
        let reach = side * strength;
        Self {
            torch: TORCH_REACH * reach,
            glow: (GLOW_REACH * reach).max(GLOW_LEAST_CELLS * cell),
            lens: LENS_REACH * reach,
            ripple: RIPPLE_REACH * reach,
            wavelength: (WAVELENGTH * side).max(f32::EPSILON),
            speed: RIPPLE_SPEED * side,
            push: (RIPPLE_PUSH * reach).min(PUSH_CELLS * cell),
            strength,
            finale_band: (FINALE_BAND * reach).max(f32::EPSILON),
            band: (FLOW_BAND * reach).max(f32::EPSILON),
            flow_speed: FLOW_SPEED * side,
        }
    }
}

/// 1 at the centre, easing to 0 at `radius` and beyond.
pub(crate) fn smooth_falloff(distance: f32, radius: f32) -> f32 {
    if radius <= 0.0 {
        return 0.0;
    }
    let t = (distance / radius).clamp(0.0, 1.0);
    1.0 - t * t * (3.0 - 2.0 * t)
}

/// How much larger the lens draws a cell `distance` points from the lit cell.
pub(crate) fn lens_scale(distance: f32, sizes: &Sizes) -> f32 {
    let scale = 1.0 + ZOOM_STRENGTH * sizes.strength * smooth_falloff(distance, sizes.lens);
    scale.clamp(*SCALE_LIMITS.start(), *SCALE_LIMITS.end())
}

/// How strongly the ring of a ripple that started `age` seconds ago shows `distance` points from
/// where it started: the most on the ring, which widens over time, and fading as it ages.
pub(crate) fn ring(distance: f32, age: f32, sizes: &Sizes) -> f32 {
    if !(0.0..PULSE_SECONDS).contains(&age) {
        return 0.0;
    }
    let t = (distance - age * sizes.speed) / (sizes.wavelength / 2.0);
    if t.abs() >= 1.0 {
        return 0.0;
    }
    (1.0 - t * t) * (1.0 - age / PULSE_SECONDS) * smooth_falloff(distance, sizes.ripple)
}

/// How far from where it started a ripple's ring can show, in points.
pub(crate) fn ring_reach(sizes: &Sizes) -> f32 {
    (PULSE_SECONDS * sizes.speed + sizes.wavelength / 2.0).min(sizes.ripple)
}

/// Where the band of the burst or sweep that started `age` seconds ago has come to, in points
/// from where it started, on a way `length` points long; none before it starts or once it has
/// passed the end.
pub(crate) fn finale_front(age: f32, length: f32, sizes: &Sizes) -> Option<f32> {
    (0.0..FINALE_SECONDS)
        .contains(&age)
        .then(|| age / FINALE_SECONDS * (length + sizes.finale_band))
}

/// How much of the bright colour a cell `behind` points behind the burst or sweep's front takes.
pub(crate) fn finale(behind: f32, sizes: &Sizes) -> f32 {
    if !(0.0..=sizes.finale_band).contains(&behind) {
        return 0.0;
    }
    (FINALE_PEAK * sizes.strength).min(1.0) * (std::f32::consts::PI * behind / sizes.finale_band).sin()
}

/// The effects that change colours.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Tints {
    pub(crate) torch: bool,
    pub(crate) glow: bool,
}

/// The colour of a cell `distance` points from the lit cell, from its own colour `base`, the glow
/// colour `source`, the `background` the torch fades toward and how strongly the ripples' rings
/// show on it, `ripple`.
pub(crate) fn color_effect(
    base: [u8; 4],
    source: [u8; 3],
    background: [u8; 3],
    distance: f32,
    ripple: f32,
    sizes: &Sizes,
    Tints { torch, glow }: Tints,
) -> [u8; 4] {
    let tint = if glow {
        (GLOW_PEAK * sizes.strength).min(GLOW_MOST) * smooth_falloff(distance, sizes.glow)
    } else {
        0.0
    };
    let lit = if torch {
        let ambient = ambient(sizes);
        ambient + (1.0 - ambient) * smooth_falloff(distance, sizes.torch)
    } else {
        1.0
    };
    let wave = 1.0 + COLOUR_RIPPLE_AMPLITUDE * sizes.strength * ripple.clamp(0.0, 1.0);
    let mix = |channel: usize| {
        let tinted = base[channel] as f32 * (1.0 - tint) + source[channel] as f32 * tint;
        let faded = fade(tinted, background[channel], lit);
        (faded * wave).clamp(0.0, 255.0) as u8
    };
    [mix(0), mix(1), mix(2), base[3]]
}

/// How much of their own colour the torch leaves cells beyond its reach.
pub(crate) fn ambient(sizes: &Sizes) -> f32 {
    (1.0 - (1.0 - TORCH_AMBIENT) * sizes.strength).max(DARKEST_AMBIENT)
}

/// A colour channel moved toward the background's, keeping `kept` of its own (1 = untouched).
pub(crate) fn fade(channel: f32, background: u8, kept: f32) -> f32 {
    background as f32 + (channel - background as f32) * kept
}

/// How much of their own colour cells keep where an effect that fades them keeps `kept` at
/// strength 1.
fn kept(kept: f32, sizes: &Sizes) -> f32 {
    (1.0 - (1.0 - kept) * sizes.strength).clamp(LEAST_KEPT, 1.0)
}

/// The colour the effects along the run tint toward: the accent halfway to white, so that it
/// stands out on any cell, however close the accent is to the cells' own colours.
pub(crate) fn bright(accent: [u8; 3]) -> [u8; 3] {
    let [r, g, b, _] = mix([accent[0], accent[1], accent[2], 255], [255; 3], 0.5);
    [r, g, b]
}

/// `base` moved `amount` of the way toward `toward` (0 = untouched, 1 = all the way).
pub(crate) fn mix(base: [u8; 4], toward: [u8; 3], amount: f32) -> [u8; 4] {
    let amount = amount.clamp(0.0, 1.0);
    let channel = |i: usize| (base[i] as f32 + (toward[i] as f32 - base[i] as f32) * amount).round() as u8;
    [channel(0), channel(1), channel(2), base[3]]
}

/// How much of the accent a cell reached `age` seconds ago takes: the most at once, none after
/// [`TRAIL_SECONDS`].
pub(crate) fn trail(age: f32, sizes: &Sizes) -> f32 {
    if !(0.0..TRAIL_SECONDS).contains(&age) {
        return 0.0;
    }
    let left = 1.0 - age / TRAIL_SECONDS;
    (TRAIL_PEAK * sizes.strength).min(GLOW_MOST) * left
}

/// Whether a cell reached `age` seconds ago still shows its trail or is still growing.
pub(crate) fn recent(age: f32) -> bool {
    (0.0..TRAIL_SECONDS.max(POP_SECONDS)).contains(&age)
}

/// How large a cell reached `age` seconds ago is drawn: small at once, easing out to full size
/// after [`POP_SECONDS`].
pub(crate) fn pop(age: f32, sizes: &Sizes) -> f32 {
    if !(0.0..POP_SECONDS).contains(&age) {
        return 1.0;
    }
    let from = (1.0 - (1.0 - POP_FROM) * sizes.strength).max(POP_SMALLEST);
    let t = age / POP_SECONDS;
    let eased = 1.0 - (1.0 - t) * (1.0 - t) * (1.0 - t);
    from + (1.0 - from) * eased
}

/// A cell the run has not reached yet, sunk toward the background as under fog.
pub(crate) fn unreached(base: [u8; 4], background: [u8; 3], sizes: &Sizes) -> [u8; 4] {
    mix(base, background, 1.0 - kept(REVEAL_KEPT, sizes))
}

/// A cell the run stepped back past, greyed and sunk toward the background.
pub(crate) fn left_behind(base: [u8; 4], background: [u8; 3], sizes: &Sizes) -> [u8; 4] {
    let luma = (0.299 * base[0] as f32 + 0.587 * base[1] as f32 + 0.114 * base[2] as f32).round() as u8;
    let grey = mix(base, [luma; 3], (BACKTRACK_GREY * sizes.strength).min(1.0));
    mix(grey, background, 1.0 - kept(BACKTRACK_KEPT, sizes))
}

/// How much of the accent a frontier cell takes.
pub(crate) fn frontier(sizes: &Sizes) -> f32 {
    (FRONTIER_PEAK * sizes.strength).min(GLOW_MOST)
}

/// How far along the route the band's head is after `seconds`, in points, on a route `length`
/// points long. It runs from the start past the goal, then starts again.
pub(crate) fn flow_head(seconds: f32, length: f32, sizes: &Sizes) -> f32 {
    (seconds * sizes.flow_speed).rem_euclid(length + sizes.band)
}

/// How much of the bright colour a route cell `behind` points behind the band's head takes:
/// the most in the band's middle, none outside it.
pub(crate) fn flow(behind: f32, sizes: &Sizes) -> f32 {
    if !(0.0..=sizes.band).contains(&behind) {
        return 0.0;
    }
    (FLOW_PEAK * sizes.strength).min(1.0) * (std::f32::consts::PI * behind / sizes.band).sin()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIDE: f32 = 600.0;

    fn sizes() -> Sizes {
        Sizes::new(SIDE, 20.0, 1.0)
    }

    #[test]
    fn sizes_follow_the_canvas_not_the_cells() {
        let (coarse, fine) = (Sizes::new(SIDE, 60.0, 1.0), Sizes::new(SIDE, 3.0, 1.0));
        assert_eq!(coarse.torch, fine.torch);
        assert_eq!(coarse.ripple, fine.ripple);
        assert_eq!(coarse.lens, fine.lens);
        assert!((fine.torch - TORCH_REACH * SIDE).abs() < 1e-3);
        assert_eq!(Sizes::new(2.0 * SIDE, 20.0, 1.0).torch, 2.0 * fine.torch, "a bigger window, a bigger light");
    }

    #[test]
    fn cell_size_limits_the_push_and_keeps_the_glow_visible() {
        let fine = Sizes::new(SIDE, 3.0, 2.0);
        assert!(fine.push <= PUSH_CELLS * 3.0 + 1e-6, "{}", fine.push);
        let coarse = Sizes::new(SIDE, 200.0, 1.0);
        assert_eq!(coarse.glow, GLOW_LEAST_CELLS * 200.0);
    }

    #[test]
    fn strength_scales_reach_and_amount() {
        let (weak, strong) = (Sizes::new(SIDE, 20.0, 0.5), Sizes::new(SIDE, 20.0, 2.0));
        assert_eq!(strong.torch, 4.0 * weak.torch);
        assert!(ambient(&strong) < ambient(&weak));
        assert_eq!(Sizes::new(SIDE, 20.0, 9.0), Sizes::new(SIDE, 20.0, 2.0), "out of range is clamped");
    }

    #[test]
    fn lens_and_rings_stay_bounded() {
        assert!((lens_scale(0.0, &sizes()) - (1.0 + ZOOM_STRENGTH)).abs() < 1e-6);
        for strength in [0.5, 1.0, 2.0] {
            let sizes = Sizes::new(SIDE, 20.0, strength);
            for distance in [0.0, 10.0, 50.0, 150.0, 1000.0] {
                assert!(SCALE_LIMITS.contains(&lens_scale(distance, &sizes)));
                for age in [0.0, 0.1, 0.3, 0.59, 1.0] {
                    assert!((0.0..=1.0).contains(&ring(distance, age, &sizes)));
                }
            }
        }
    }

    #[test]
    fn a_ring_widens_and_fades_out() {
        let sizes = sizes();
        let crest = |age: f32| age * sizes.speed;
        assert!(ring(crest(0.1), 0.1, &sizes) > ring(crest(0.1) + 20.0, 0.1, &sizes));
        assert!(ring(crest(0.3), 0.3, &sizes) < ring(crest(0.1), 0.1, &sizes), "older rings are fainter");
        assert_eq!(ring(0.0, 0.3, &sizes), 0.0, "the ring has left its middle");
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
        let beyond = sizes.torch.max(sizes.ripple).max(sizes.lens) + 1.0;
        assert_eq!(lens_scale(beyond, &sizes), 1.0);
        assert_eq!(ring(beyond, 0.3, &sizes), 0.0);
        let base = [80, 120, 200, 255];
        assert_eq!(
            color_effect(base, [255, 0, 0], [0, 0, 0], beyond, 0.0, &sizes, Tints { glow: true, ..Tints::default() }),
            base
        );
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
        let source = [255, 220, 160];
        assert_eq!(color_effect(base, source, [0; 3], 2.0, 0.0, &sizes(), Tints::default()), base);
        let tinted = color_effect(base, source, [0; 3], 0.0, 0.0, &sizes(), Tints { glow: true, ..Tints::default() });
        assert_eq!(tinted[0], (base[0] as f32 * (1.0 - GLOW_PEAK) + source[0] as f32 * GLOW_PEAK) as u8);
        assert_eq!(tinted[3], base[3]);
    }

    #[test]
    fn torch_fades_toward_the_background() {
        let sizes = sizes();
        let (base, background) = ([200, 100, 50, 255], [20, 30, 40]);
        let torch = Tints {
            torch: true,
            ..Tints::default()
        };
        assert_eq!(
            color_effect(base, [0; 3], background, 0.0, 0.0, &sizes, torch),
            base,
            "the lit cell keeps its colour"
        );
        let far = color_effect(base, [0; 3], background, sizes.torch + 1.0, 0.0, &sizes, torch);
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
    fn pop_grows_to_full_size() {
        let sizes = sizes();
        assert!((pop(0.0, &sizes) - POP_FROM).abs() < 1e-6);
        assert!(pop(0.05, &sizes) > pop(0.0, &sizes));
        assert_eq!(pop(POP_SECONDS, &sizes), 1.0);
        assert!(pop(0.0, &Sizes::new(SIDE, 20.0, 2.0)) >= POP_SMALLEST);
    }

    #[test]
    fn fading_effects_keep_some_colour() {
        let (base, background) = ([200, 100, 50, 255], [20, 20, 20]);
        for strength in [0.5, 1.0, 2.0] {
            let sizes = Sizes::new(SIDE, 20.0, strength);
            for faded in [unreached(base, background, &sizes), left_behind(base, background, &sizes)] {
                assert_ne!(faded, base);
                assert!(faded[0] > background[0], "{faded:?}");
                assert_eq!(faded[3], base[3]);
            }
        }
        let grey = left_behind(base, background, &sizes());
        assert!(grey[0] - grey[2] < base[0] - base[2], "greyer: {grey:?}");
    }

    #[test]
    fn the_flow_band_travels_along_the_route_and_starts_again() {
        let sizes = sizes();
        assert_eq!(flow(-1.0, &sizes), 0.0);
        assert_eq!(flow(sizes.band + 1.0, &sizes), 0.0);
        assert!(flow(sizes.band / 2.0, &sizes) > 0.5);
        let length = 400.0;
        assert!(flow_head(0.1, length, &sizes) < flow_head(0.2, length, &sizes));
        let lap = (length + sizes.band) / sizes.flow_speed;
        assert!(flow_head(lap + 0.1, length, &sizes) - flow_head(0.1, length, &sizes) < 1e-2);
    }
}
