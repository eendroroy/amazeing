//! The visual effects around the newest visited cell of an animation.

use crate::cli::ArgEffect;
use crate::geometry::Point;
use crate::gui::effects::{color_effect, geometry_deformation};
use crate::maze::Node;
use eframe::egui::Color32;

/// Groups all optional visual-effect toggles into a single value.
#[derive(Debug, Clone, Default)]
pub(super) struct EffectOptions {
    pub(super) torch: bool,
    pub(super) fisheye: bool,
    pub(super) glow: bool,
    pub(super) shockwave_pulse: bool,
    pub(super) gravity_well: bool,
    pub(super) chromatic_wave: bool,
}

impl EffectOptions {
    /// Build from a list of chosen effects.
    pub(super) fn from_args(effects: &[ArgEffect]) -> Self {
        Self {
            torch: effects.contains(&ArgEffect::Torch),
            fisheye: effects.contains(&ArgEffect::FishEye),
            glow: effects.contains(&ArgEffect::Glow),
            shockwave_pulse: effects.contains(&ArgEffect::ShockwavePulse),
            gravity_well: effects.contains(&ArgEffect::GravityWell),
            chromatic_wave: effects.contains(&ArgEffect::ChromaticWave),
        }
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
    pub(super) fn options(&self) -> EffectOptions {
        EffectOptions::from_args(&self.0)
    }
}

/// Moves `points` of cell `(row, col)` as the shape-changing `effects` move its corners, relative
/// to `focus`, the centre of the lit cell.
pub(super) fn deform(
    effects: &EffectOptions,
    light: Light,
    focus: Point,
    (row, col): (usize, usize),
    points: &mut [Point],
) {
    if !(effects.fisheye || effects.gravity_well || effects.shockwave_pulse) {
        return;
    }
    let distance = (row as f32 - light.cell.row as f32).hypot(col as f32 - light.cell.col as f32);
    let (scale, ripple) =
        geometry_deformation(distance, light.time, effects.fisheye, effects.gravity_well, effects.shockwave_pulse);
    for point in points {
        let (dx, dy) = (point.0 - focus.0, point.1 - focus.1);
        let length = dx.hypot(dy);
        let push = if length > 0.001 { ripple / length } else { 0.0 };
        *point = (focus.0 + dx * (scale + push), focus.1 + dy * (scale + push));
    }
}

/// Applies `effects` to one cell: its colour, and its corners relative to `focus`, the
/// centre of the lit cell.
pub(super) fn light_cell(
    effects: &EffectOptions,
    light: Light,
    focus: Point,
    (row, col): (usize, usize),
    fill: Color32,
    corners: &mut [Point],
) -> Color32 {
    deform(effects, light, focus, (row, col), corners);
    let distance = (row as f32 - light.cell.row as f32).hypot(col as f32 - light.cell.col as f32);

    if !(effects.torch || effects.glow || effects.chromatic_wave) {
        return fill;
    }
    let glow = [light.glow.r(), light.glow.g(), light.glow.b()];
    let [r, g, b, _] =
        color_effect(fill.to_array(), glow, distance, light.time, effects.torch, effects.glow, effects.chromatic_wave);
    Color32::from_rgb(r, g, b)
}
