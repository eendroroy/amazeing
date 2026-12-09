//! The formulas behind the visual effects. Distances and sizes are in screen points, taken from
//! the canvas's shorter side, so an effect covers the same share of the window at any cell count
//! and any zoom. A few limits follow the size of a cell on screen instead, so that cells never
//! crash into each other and a coarse maze still shows every effect.

use std::f32::consts::TAU;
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
/// The distance between ripple crests, as a share of the canvas's shorter side.
const WAVELENGTH: f32 = 0.06;
/// How fast ripples travel, in shares of the canvas's shorter side per second.
const RIPPLE_SPEED: f32 = 0.4;
/// How far the shape ripple pushes cells at its crest, as a share of the canvas's shorter side.
const RIPPLE_PUSH: f32 = 0.01;
/// The shape ripple never pushes a cell further than this share of a cell.
const PUSH_CELLS: f32 = 0.35;
/// How much the colour ripple brightens or darkens at its crest, at strength 1.
const COLOUR_RIPPLE_AMPLITUDE: f32 = 0.18;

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
    speed: f32,
    push: f32,
    strength: f32,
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
        }
    }

    /// How far a ripple's crests have come at `distance` points after `seconds`, as an angle.
    fn phase(&self, distance: f32, seconds: f32) -> f32 {
        TAU * (distance - seconds * self.speed) / self.wavelength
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

/// How much a cell `distance` points from the lit cell grows, and how far its corners are pushed
/// outward, in points.
pub(crate) fn geometry_deformation(
    distance: f32,
    seconds: f32,
    sizes: &Sizes,
    magnify: bool,
    shape_ripple: bool,
) -> (f32, f32) {
    let scale = if magnify {
        1.0 + ZOOM_STRENGTH * sizes.strength * smooth_falloff(distance, sizes.lens)
    } else {
        1.0
    };
    let scale = scale.clamp(*SCALE_LIMITS.start(), *SCALE_LIMITS.end());
    let push = if shape_ripple {
        sizes.phase(distance, seconds).sin() * sizes.push * smooth_falloff(distance, sizes.ripple)
    } else {
        0.0
    };
    (scale, push)
}

/// The effects that change colours.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Tints {
    pub(crate) torch: bool,
    pub(crate) glow: bool,
    pub(crate) colour_ripple: bool,
}

/// The colour of a cell `distance` points from the lit cell, from its own colour `base`, the glow
/// colour `source` and the `background` the torch fades toward.
pub(crate) fn color_effect(
    base: [u8; 4],
    source: [u8; 3],
    background: [u8; 3],
    distance: f32,
    seconds: f32,
    sizes: &Sizes,
    Tints { torch, glow, colour_ripple }: Tints,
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
    let wave = if colour_ripple {
        let amplitude = COLOUR_RIPPLE_AMPLITUDE * sizes.strength;
        1.0 + amplitude * sizes.phase(distance, seconds).sin() * smooth_falloff(distance, sizes.ripple)
    } else {
        1.0
    };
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
    fn geometry_effects_compose_and_stay_bounded() {
        let (scale, _) = geometry_deformation(0.0, 0.5, &sizes(), true, false);
        assert!((scale - (1.0 + ZOOM_STRENGTH)).abs() < 1e-6);
        for strength in [0.5, 1.0, 2.0] {
            let sizes = Sizes::new(SIDE, 20.0, strength);
            for distance in [0.0, 10.0, 50.0, 150.0, 1000.0] {
                for seconds in [0.0, 1.0, 10.0] {
                    let (scale, push) = geometry_deformation(distance, seconds, &sizes, true, true);
                    assert!(SCALE_LIMITS.contains(&scale));
                    assert!(push.abs() <= sizes.push + 1e-6);
                }
            }
        }
    }

    #[test]
    fn effects_end_at_their_reach() {
        let sizes = sizes();
        let beyond = sizes.torch.max(sizes.ripple).max(sizes.lens) + 1.0;
        assert_eq!(geometry_deformation(beyond, 0.3, &sizes, true, true), (1.0, 0.0));
        let base = [80, 120, 200, 255];
        assert_eq!(
            color_effect(
                base,
                [255, 0, 0],
                [0, 0, 0],
                beyond,
                0.3,
                &sizes,
                Tints {
                    glow: true,
                    colour_ripple: true,
                    ..Tints::default()
                }
            ),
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
        let tinted = color_effect(base, source, [0; 3], 0.0, 0.5, &sizes(), Tints { glow: true, ..Tints::default() });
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
}
