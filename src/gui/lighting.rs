//! The visual effects around the newest visited cell of an animation.

use crate::cli::ArgEffect;
use crate::geometry::Point;
use crate::gui::effects::{FINALE_SECONDS, Sizes, Tints, ambient, color_effect, lens_scale, ring, ring_reach};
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

    /// Only the effects that still show once a run has ended: the band along the route, and the
    /// ripples, which finish and carry the band that crosses the maze at the end.
    pub(super) fn after_the_run(&self) -> Self {
        Self {
            ripple: self.ripple,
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

    /// How far from the lit cell the effects around it reach, in points. Beyond it only the torch
    /// changes cells, all by the same amount, and ripples reach from where they started.
    pub(super) fn reach(&self, sizes: &Sizes) -> f32 {
        let light = match self.effects.light {
            Lamp::Off => 0.0,
            Lamp::Torch => sizes.torch,
            Lamp::Glow => sizes.glow,
        };
        let lens = if self.magnify() { sizes.lens } else { 0.0 };
        light.max(lens)
    }
}

/// A ripple a newly reached cell started: where, in maze coordinates, and how long ago, in
/// seconds of the run.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Pulse {
    pub(super) at: Point,
    pub(super) age: f32,
}

/// The band that crosses the maze once when a watched run ends.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Finale {
    /// From the goal back along the route, when a solve reaches the goal; started at this time.
    Burst(f32),
    /// Across the maze from left to right, when a generation finishes; started at this time.
    Sweep(f32),
}

impl Finale {
    /// How long ago it started, at `time`.
    pub(super) fn age(&self, time: f32) -> f32 {
        let (Finale::Burst(born) | Finale::Sweep(born)) = *self;
        time - born
    }

    /// Whether it is still crossing at `time`.
    pub(super) fn running(&self, time: f32) -> bool {
        (0.0..FINALE_SECONDS).contains(&self.age(time))
    }
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Light {
    pub(super) cell: Node,
    /// Seconds of the run: they stand still while it is paused.
    pub(super) time: f32,
    /// The theme accent, which the glow tints toward.
    pub(super) glow: Color32,
    /// The theme background, which the torch fades toward.
    pub(super) background: Color32,
    /// The band crossing the maze because a watched run just ended.
    pub(super) finale: Option<Finale>,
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
    /// The ripples running, when Ripple is on.
    pub(super) pulses: Vec<Pulse>,
}

impl Lit<'_> {
    /// How far a point in maze coordinates is from the lit cell, in points on screen.
    pub(super) fn distance(&self, at: Point) -> f32 {
        (at.0 - self.focus.0).hypot(at.1 - self.focus.1) * self.scale
    }

    /// How far the effects around the lit cell reach, in maze units.
    #[cfg(test)]
    pub(super) fn reach(&self) -> f32 {
        self.effects.reach(&self.sizes) / self.scale.max(f32::EPSILON)
    }

    /// Whether an effect around the lit cell, or a ripple, reaches the cell centred at `centre`.
    pub(super) fn touches(&self, centre: Point) -> bool {
        if self.distance(centre) <= self.effects.reach(&self.sizes) {
            return true;
        }
        let reach = ring_reach(&self.sizes);
        self.pulses
            .iter()
            .any(|pulse| (centre.0 - pulse.at.0).hypot(centre.1 - pulse.at.1) * self.scale <= reach)
    }

    /// Whether the band crossing the maze at a run's end shows this frame.
    pub(super) fn finale(&self) -> Option<Finale> {
        self.light
            .finale
            .filter(|finale| self.effects.effects.ripple != Ripple::Off && finale.running(self.light.time))
    }

    /// How much of their own colour the torch leaves cells beyond its reach, the rest being the
    /// background; 1 without the torch.
    pub(super) fn ambient(&self) -> f32 {
        if self.effects.torch() { ambient(&self.sizes) } else { 1.0 }
    }

    /// How strongly the ripples' rings show on the cell centred at `centre`, and how far they push
    /// it, in maze units.
    fn ripples(&self, centre: Point) -> (f32, (f32, f32)) {
        let (mut strength, mut push) = (0.0, (0.0, 0.0));
        for pulse in &self.pulses {
            let (dx, dy) = (centre.0 - pulse.at.0, centre.1 - pulse.at.1);
            let length = dx.hypot(dy);
            let ring = ring(length * self.scale, pulse.age, &self.sizes);
            strength += ring;
            if length > 0.001 {
                push = (push.0 + ring * dx / length, push.1 + ring * dy / length);
            }
        }
        // Rings that meet push no further than one ring would, so cells never crash.
        let most = self.sizes.push / self.scale.max(f32::EPSILON);
        let length = push.0.hypot(push.1) * most;
        let cut = if length > most { most / length } else { 1.0 };
        (strength, (push.0 * most * cut, push.1 * most * cut))
    }

    /// Moves `points` of the cell centred at `centre` as the shape-changing effects move them.
    pub(super) fn deform(&self, centre: Point, points: &mut [Point]) {
        if !(self.bends && self.effects.bends()) {
            return;
        }
        if self.effects.magnify() {
            let scale = lens_scale(self.distance(centre), &self.sizes);
            for point in points.iter_mut() {
                *point =
                    (self.focus.0 + (point.0 - self.focus.0) * scale, self.focus.1 + (point.1 - self.focus.1) * scale);
            }
        }
        if self.effects.shape_ripple() {
            let (_, (dx, dy)) = self.ripples(centre);
            for point in points.iter_mut() {
                *point = (point.0 + dx, point.1 + dy);
            }
        }
    }

    /// Applies the effects to the cell centred at `centre`: its corners and its colour.
    pub(super) fn light_cell(&self, centre: Point, fill: Color32, corners: &mut [Point]) -> Color32 {
        self.deform(centre, corners);
        let effects = self.effects;
        if !(effects.torch() || effects.glow() || effects.colour_ripple()) {
            return fill;
        }
        let ripple = if effects.colour_ripple() { self.ripples(centre).0 } else { 0.0 };
        let rgb = |colour: Color32| [colour.r(), colour.g(), colour.b()];
        let [r, g, b, _] = color_effect(
            fill.to_array(),
            rgb(self.light.glow),
            rgb(self.light.background),
            self.distance(centre),
            ripple,
            &self.sizes,
            Tints {
                torch: effects.torch(),
                glow: effects.glow(),
            },
        );
        Color32::from_rgb(r, g, b)
    }
}
