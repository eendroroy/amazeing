//! The visual effects around the newest visited cell of an animation.

use crate::cli::ArgEffect;
use crate::geometry::Point;
use crate::gui::effects::{Sizes, Tints, ambient, color_effect, geometry_deformation};
use crate::maze::Node;
use eframe::egui::Color32;

/// With more cells than this in reach, the effects that move cells are left out and only the
/// colours change, so a fine maze stays smooth.
pub(super) const MOST_BENT_CELLS: usize = 20_000;

/// The Light control: a light around the newest cell.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Lamp {
    #[default]
    Off,
    /// Cells fade toward the background away from the newest cell.
    Torch,
    /// Cells near the newest cell take on the theme accent.
    Glow,
}

/// The Lens control: cells near the newest cell drawn larger.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Lens {
    #[default]
    Off,
    Magnify,
}

/// The Ripple control: rings travelling out from the newest cell.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Ripple {
    #[default]
    Off,
    /// Rings of light and shade.
    Colour,
    /// Rings that push cells gently aside.
    Shape,
}

/// The effects that follow the run rather than its newest cell, each on or off.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Along {
    /// Newly reached cells keep a fading glow in the accent.
    pub(super) trail: bool,
    /// Newly reached cells grow to full size.
    pub(super) pop: bool,
    /// Cells not reached yet sit sunk toward the background.
    pub(super) reveal: bool,
    /// A bright band travels along the found route.
    pub(super) flow: bool,
    /// The cells a solve may grow from next glow softly.
    pub(super) frontier: bool,
    /// Cells the run stepped back past turn a muted grey.
    pub(super) backtrack: bool,
}

/// The three controls around the newest cell, and the effects along the run.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Effects {
    pub(super) light: Lamp,
    pub(super) lens: Lens,
    pub(super) ripple: Ripple,
    pub(super) along: Along,
}

impl Effects {
    /// From effect names, as presets keep them. Where two names pick the same control, the later
    /// one wins; `gravity-well` leaves the lens off.
    pub(super) fn from_names(names: &[ArgEffect]) -> Self {
        names.iter().fold(Self::default(), |mut effects, name| {
            match name {
                ArgEffect::Torch => effects.light = Lamp::Torch,
                ArgEffect::Glow => effects.light = Lamp::Glow,
                ArgEffect::Magnify => effects.lens = Lens::Magnify,
                ArgEffect::RippleColour => effects.ripple = Ripple::Colour,
                ArgEffect::RippleShape => effects.ripple = Ripple::Shape,
                ArgEffect::Trail => effects.along.trail = true,
                ArgEffect::Pop => effects.along.pop = true,
                ArgEffect::Reveal => effects.along.reveal = true,
                ArgEffect::Flow => effects.along.flow = true,
                ArgEffect::Frontier => effects.along.frontier = true,
                ArgEffect::Backtrack => effects.along.backtrack = true,
                ArgEffect::GravityWell => {}
            }
            effects
        })
    }

    /// The names of the effects switched on, for a preset.
    pub(super) fn names(&self) -> Vec<ArgEffect> {
        let light = match self.light {
            Lamp::Off => None,
            Lamp::Torch => Some(ArgEffect::Torch),
            Lamp::Glow => Some(ArgEffect::Glow),
        };
        let lens = (self.lens == Lens::Magnify).then_some(ArgEffect::Magnify);
        let ripple = match self.ripple {
            Ripple::Off => None,
            Ripple::Colour => Some(ArgEffect::RippleColour),
            Ripple::Shape => Some(ArgEffect::RippleShape),
        };
        let Along {
            trail,
            pop,
            reveal,
            flow,
            frontier,
            backtrack,
        } = self.along;
        let along = [
            (trail, ArgEffect::Trail),
            (pop, ArgEffect::Pop),
            (reveal, ArgEffect::Reveal),
            (flow, ArgEffect::Flow),
            (frontier, ArgEffect::Frontier),
            (backtrack, ArgEffect::Backtrack),
        ];
        let along = along.into_iter().filter(|(on, _)| *on).map(|(_, name)| Some(name));
        [light, lens, ripple].into_iter().chain(along).flatten().collect()
    }

    /// Only the effects that still show once a run has ended: the band along the route.
    pub(super) fn after_the_run(&self) -> Self {
        Self {
            along: Along {
                flow: self.along.flow,
                ..Along::default()
            },
            ..Self::default()
        }
    }

    /// Without Frontier, which only a solve has.
    pub(super) fn without_frontier(mut self) -> Self {
        self.along.frontier = false;
        self
    }

    /// Whether any effect is switched on.
    pub(super) fn any(&self) -> bool {
        *self != Self::default()
    }

    pub(super) fn options(&self, strength: f32) -> EffectOptions {
        EffectOptions { effects: *self, strength }
    }
}

/// The effects switched on, with their strength.
#[derive(Debug, Clone, Copy)]
pub(super) struct EffectOptions {
    pub(super) effects: Effects,
    /// Scales every effect's reach and amount; 1 is as designed.
    pub(super) strength: f32,
}

impl Default for EffectOptions {
    fn default() -> Self {
        Effects::default().options(1.0)
    }
}

impl EffectOptions {
    /// Build from effect names.
    #[cfg(test)]
    pub(super) fn from_args(effects: &[ArgEffect], strength: f32) -> Self {
        Effects::from_names(effects).options(strength)
    }

    /// The effects along the run.
    pub(super) fn along(&self) -> Along {
        self.effects.along
    }

    /// Whether an effect along the run changes cells beyond the effects' reach.
    pub(super) fn reaches_every_cell(&self) -> bool {
        let Along {
            trail,
            pop,
            reveal,
            flow,
            frontier,
            backtrack,
        } = self.effects.along;
        trail || pop || reveal || flow || frontier || backtrack
    }

    fn torch(&self) -> bool {
        self.effects.light == Lamp::Torch
    }

    fn glow(&self) -> bool {
        self.effects.light == Lamp::Glow
    }

    fn magnify(&self) -> bool {
        self.effects.lens == Lens::Magnify
    }

    fn colour_ripple(&self) -> bool {
        self.effects.ripple == Ripple::Colour
    }

    fn shape_ripple(&self) -> bool {
        self.effects.ripple == Ripple::Shape
    }

    /// Whether any effect moves cells.
    pub(super) fn bends(&self) -> bool {
        self.magnify() || self.shape_ripple()
    }

    /// How far from the lit cell any chosen effect reaches, in points. Beyond it only the torch
    /// changes cells, all by the same amount.
    pub(super) fn reach(&self, sizes: &Sizes) -> f32 {
        let light = match self.effects.light {
            Lamp::Off => 0.0,
            Lamp::Torch => sizes.torch,
            Lamp::Glow => sizes.glow,
        };
        let lens = if self.magnify() { sizes.lens } else { 0.0 };
        let ripple = if self.effects.ripple == Ripple::Off { 0.0 } else { sizes.ripple };
        light.max(lens).max(ripple)
    }
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Light {
    pub(super) cell: Node,
    /// Seconds since start, driving the animated rings.
    pub(super) time: f32,
    /// The theme accent, which the glow tints toward.
    pub(super) glow: Color32,
    /// The theme background, which the torch fades toward.
    pub(super) background: Color32,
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

    /// How much of their own colour the torch leaves cells beyond its reach, the rest being the
    /// background; 1 without the torch.
    pub(super) fn ambient(&self) -> f32 {
        if self.effects.torch() { ambient(&self.sizes) } else { 1.0 }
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
            effects.magnify(),
            effects.shape_ripple(),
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
        if !(effects.torch() || effects.glow() || effects.colour_ripple()) {
            return fill;
        }
        let rgb = |colour: Color32| [colour.r(), colour.g(), colour.b()];
        let [r, g, b, _] = color_effect(
            fill.to_array(),
            rgb(self.light.glow),
            rgb(self.light.background),
            self.distance(centre),
            self.light.time,
            &self.sizes,
            Tints {
                torch: effects.torch(),
                glow: effects.glow(),
                colour_ripple: effects.colour_ripple(),
            },
        );
        Color32::from_rgb(r, g, b)
    }
}
