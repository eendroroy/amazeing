//! The visual effects around the newest visited cell of an animation.

use crate::cli::ArgEffect;
use crate::geometry::Point;
use crate::gui::effects::{Sizes, Tints, ambient, color_effect, geometry_deformation};
use crate::maze::Node;
use eframe::egui::Color32;

/// With more cells than this in reach, the effects that move cells are left out and only the
/// colours change, so a fine maze stays smooth.
pub(super) const MOST_BENT_CELLS: usize = 20_000;

/// Groups all optional visual-effect toggles into a single value.
#[derive(Debug, Clone)]
pub(super) struct EffectOptions {
    pub(super) torch: bool,
    pub(super) fisheye: bool,
    pub(super) glow: bool,
    pub(super) shockwave_pulse: bool,
    pub(super) gravity_well: bool,
    pub(super) chromatic_wave: bool,
    /// Scales every effect's reach and amount; 1 is as designed.
    pub(super) strength: f32,
}

impl Default for EffectOptions {
    fn default() -> Self {
        Self::from_args(&[], 1.0)
    }
}

impl EffectOptions {
    /// Build from a list of chosen effects.
    pub(super) fn from_args(effects: &[ArgEffect], strength: f32) -> Self {
        Self {
            torch: effects.contains(&ArgEffect::Torch),
            fisheye: effects.contains(&ArgEffect::FishEye),
            glow: effects.contains(&ArgEffect::Glow),
            shockwave_pulse: effects.contains(&ArgEffect::ShockwavePulse),
            gravity_well: effects.contains(&ArgEffect::GravityWell),
            chromatic_wave: effects.contains(&ArgEffect::ChromaticWave),
            strength,
        }
    }

    /// Whether any effect moves cells.
    pub(super) fn bends(&self) -> bool {
        self.fisheye || self.gravity_well || self.shockwave_pulse
    }

    /// How far from the lit cell any chosen effect reaches, in points. Beyond it only the torch
    /// changes cells, all by the same amount.
    pub(super) fn reach(&self, sizes: &Sizes) -> f32 {
        [
            (self.torch, sizes.torch),
            (self.glow, sizes.glow),
            (self.fisheye || self.gravity_well, sizes.lens),
            (self.shockwave_pulse || self.chromatic_wave, sizes.ripple),
        ]
        .into_iter()
        .filter(|(on, _)| *on)
        .fold(0.0, |far, (_, reach)| far.max(reach))
    }
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Light {
    pub(super) cell: Node,
    /// Seconds since start, driving the animated rings.
    pub(super) time: f32,
    /// Colour that the glow effect bleeds onto neighbours.
    pub(super) glow: Color32,
}

/// The effects switched on, in the order offered.
#[derive(Debug, Clone, Default)]
pub(super) struct Effects(pub(super) Vec<ArgEffect>);

impl Effects {
    pub(super) fn options(&self, strength: f32) -> EffectOptions {
        EffectOptions::from_args(&self.0, strength)
    }
}

/// One lit frame: the effects, their sizes on this canvas, and where the light is.
pub(super) struct Lit<'a> {
    pub(super) effects: &'a EffectOptions,
    pub(super) light: Light,
    pub(super) sizes: Sizes,
    /// The lit cell's centre, in maze coordinates.
    pub(super) focus: Point,
    /// Points on screen per maze unit.
    pub(super) scale: f32,
    /// Whether cells may move this frame; not with too many cells in reach.
    pub(super) bends: bool,
}

impl Lit<'_> {
    /// How far a point in maze coordinates is from the lit cell, in points on screen.
    pub(super) fn distance(&self, at: Point) -> f32 {
        (at.0 - self.focus.0).hypot(at.1 - self.focus.1) * self.scale
    }

    /// How far any effect reaches, in maze units.
    pub(super) fn reach(&self) -> f32 {
        self.effects.reach(&self.sizes) / self.scale.max(f32::EPSILON)
    }

    /// How bright the torch leaves cells beyond its reach; 1 without the torch.
    pub(super) fn ambient(&self) -> f32 {
        if self.effects.torch { ambient(&self.sizes) } else { 1.0 }
    }

    /// Moves `points` of the cell centred at `centre` as the shape-changing effects move them.
    pub(super) fn deform(&self, centre: Point, points: &mut [Point]) {
        if !(self.bends && self.effects.bends()) {
            return;
        }
        let effects = self.effects;
        let (scale, push) = geometry_deformation(
            self.distance(centre),
            self.light.time,
            &self.sizes,
            effects.fisheye,
            effects.gravity_well,
            effects.shockwave_pulse,
        );
        let push = push / self.scale.max(f32::EPSILON);
        for point in points {
            let (dx, dy) = (point.0 - self.focus.0, point.1 - self.focus.1);
            let length = dx.hypot(dy);
            let outward = if length > 0.001 { push / length } else { 0.0 };
            *point = (self.focus.0 + dx * (scale + outward), self.focus.1 + dy * (scale + outward));
        }
    }

    /// Applies the effects to the cell centred at `centre`: its corners and its colour.
    pub(super) fn light_cell(&self, centre: Point, fill: Color32, corners: &mut [Point]) -> Color32 {
        self.deform(centre, corners);
        let effects = self.effects;
        if !(effects.torch || effects.glow || effects.chromatic_wave) {
            return fill;
        }
        let glow = [self.light.glow.r(), self.light.glow.g(), self.light.glow.b()];
        let [r, g, b, _] = color_effect(
            fill.to_array(),
            glow,
            self.distance(centre),
            self.light.time,
            &self.sizes,
            Tints {
                torch: effects.torch,
                glow: effects.glow,
                chromatic_wave: effects.chromatic_wave,
            },
        );
        Color32::from_rgb(r, g, b)
    }
}
