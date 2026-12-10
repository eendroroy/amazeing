//! The visual effects around the newest visited cell of an animation.

use crate::cli::ArgEffect;
use crate::geometry::Point;
use crate::gui::effects::{FINALE_SECONDS, Sizes, Tints, ambient, color_effect, lens_scale, mix, ring, ring_reach};
use crate::maze::Node;
use eframe::egui::Color32;

/// With more cells than this in reach, the effects that move cells are left out and only the
/// colours change, so a fine maze stays smooth.
pub(super) const MOST_BENT_CELLS: usize = 20_000;

/// How long the effects that end with a run take to come in as it starts, in seconds of the run.
pub(super) const FADE_SECONDS: f32 = 0.2;
/// How long they take to go once it ends, in seconds.
pub(super) const FADE_OUT_SECONDS: f32 = 1.0;
/// How long the band along the route goes on at full strength once a run has ended, in seconds.
pub(super) const AFTER_HOLD_SECONDS: f32 = 2.0;
/// How long it then takes to fade away, in seconds.
pub(super) const AFTER_FADE_SECONDS: f32 = 1.0;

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
    /// Keeps the light and the effects that only change colours where cells stand, and leaves out
    /// whatever moves: the lens, ripples, pop and flow.
    pub(super) calm: bool,
}

/// A quick pick of the effects, or the controls one by one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum EffectMode {
    /// Every effect off.
    None,
    /// Calm, with every effect it keeps switched on.
    Calm,
    /// Every effect on.
    All,
    /// Each control as it is set.
    Custom,
}

impl EffectMode {
    pub(super) const ALL: [Self; 4] = [Self::None, Self::Calm, Self::All, Self::Custom];

    pub(super) fn name(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Calm => "Calm",
            Self::All => "All",
            Self::Custom => "Custom",
        }
    }

    /// What the mode does, in a few words.
    pub(super) fn summary(self) -> &'static str {
        match self {
            Self::None => "Every effect off.",
            Self::Calm => "Only effects that change colours; the lens, ripples, pop and flow, which move, are off.",
            Self::All => "Every effect on; any can be turned off.",
            Self::Custom => "Each effect as you set it.",
        }
    }

    /// Which controls the mode leaves enabled.
    pub(super) fn allows(self) -> Allowed {
        match self {
            Self::None => Allowed::default(),
            Self::Calm => Allowed {
                light: true,
                colours: true,
                moving: false,
            },
            Self::All | Self::Custom => Allowed {
                light: true,
                colours: true,
                moving: true,
            },
        }
    }

    /// The mode a preset's effects open in: Calm if they say so, None if nothing is on, All if
    /// everything is, Custom otherwise.
    pub(super) fn of(effects: &Effects) -> Self {
        if effects.calm {
            Self::Calm
        } else if effects.names().is_empty() {
            Self::None
        } else if Effects::of_mode(Self::All) == Some(*effects) {
            Self::All
        } else {
            Self::Custom
        }
    }
}

/// The controls an effect mode leaves enabled.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Allowed {
    /// The Light control.
    pub(super) light: bool,
    /// The effects along the run that only change colours.
    pub(super) colours: bool,
    /// The lens, ripples, pop and flow, which move cells.
    pub(super) moving: bool,
}

impl Along {
    /// Every effect along the run on, or every one off.
    pub(super) fn every(on: bool) -> Self {
        Self {
            trail: on,
            pop: on,
            reveal: on,
            flow: on,
            frontier: on,
            backtrack: on,
        }
    }

    /// Those on in both.
    pub(super) fn and(self, other: Self) -> Self {
        Self {
            trail: self.trail && other.trail,
            pop: self.pop && other.pop,
            reveal: self.reveal && other.reveal,
            flow: self.flow && other.flow,
            frontier: self.frontier && other.frontier,
            backtrack: self.backtrack && other.backtrack,
        }
    }

    /// These, with those in `which` set to `on`.
    pub(super) fn with(self, which: Self, on: bool) -> Self {
        let set = |was: bool, picked: bool| if picked { on } else { was };
        Self {
            trail: set(self.trail, which.trail),
            pop: set(self.pop, which.pop),
            reveal: set(self.reveal, which.reveal),
            flow: set(self.flow, which.flow),
            frontier: set(self.frontier, which.frontier),
            backtrack: set(self.backtrack, which.backtrack),
        }
    }

    /// How many of the six are on.
    pub(super) fn count(&self) -> usize {
        [self.trail, self.pop, self.reveal, self.flow, self.frontier, self.backtrack]
            .into_iter()
            .filter(|on| *on)
            .count()
    }
}

impl Effects {
    /// The effects a quick pick sets; none for Custom, which keeps them as they are.
    pub(super) fn of_mode(mode: EffectMode) -> Option<Self> {
        match mode {
            EffectMode::None => Some(Self::default()),
            EffectMode::Calm => Some(Self {
                light: Lamp::Torch,
                along: Along {
                    pop: false,
                    flow: false,
                    ..Along::every(true)
                },
                calm: true,
                ..Self::default()
            }),
            EffectMode::All => Some(Self {
                light: Lamp::Torch,
                lens: Lens::Magnify,
                ripple: Ripple::Colour,
                along: Along::every(true),
                calm: false,
            }),
            EffectMode::Custom => None,
        }
    }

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
                ArgEffect::Calm => effects.calm = true,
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
        let calm = self.calm.then_some(ArgEffect::Calm);
        [light, lens, ripple].into_iter().chain(along).chain([calm]).flatten().collect()
    }

    /// The effects that show: all those chosen, or with Calm only those that move nothing.
    pub(super) fn shown(&self) -> Self {
        if !self.calm {
            return *self;
        }
        let Along {
            trail,
            reveal,
            frontier,
            backtrack,
            ..
        } = self.along;
        Self {
            light: self.light,
            along: Along {
                trail,
                reveal,
                frontier,
                backtrack,
                ..Along::default()
            },
            ..Self::default()
        }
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

    /// Whether any effect shows.
    pub(super) fn any(&self) -> bool {
        self.shown() != Self::default()
    }

    /// Without Reveal, which has nothing to show once a run's marks are gone.
    pub(super) fn without_reveal(mut self) -> Self {
        self.along.reveal = false;
        self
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

/// The band that runs once along the route when a watched solve ends.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Finale {
    /// From the goal back along the route, when a solve reaches the goal; started at this time.
    Burst(f32),
}

impl Finale {
    /// How long ago it started, at `time`.
    pub(super) fn age(&self, time: f32) -> f32 {
        let Finale::Burst(born) = *self;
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
    /// How much the effects that end with the run show, from 0 to 1, as it starts and ends. The
    /// band along the route, the ripples and the band at the end keep their own time.
    pub(super) fade: f32,
    /// How much the band along the route shows, from 0 to 1: it fades away a while after the run.
    pub(super) after: f32,
}

/// How far the effects that end with a run show as it starts and ends, and where their light
/// stays while they go.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(super) struct Fade {
    /// From 0, hidden, to 1, fully shown.
    pub(super) level: f32,
    /// The newest cell when the run was last seen.
    pub(super) cell: Option<Node>,
    /// Whether that run was a solve.
    pub(super) solving: bool,
    /// Seconds since the run last showed a newest cell, or since a new route appeared.
    pub(super) ended: f32,
    /// How far the effects showed when the run ended, and seconds since: they go from there
    /// over [`FADE_OUT_SECONDS`], however far they had come in.
    out: (f32, f32),
}

impl Fade {
    /// Comes in while a run shows its newest cell `focus`, and goes once it shows none, by
    /// `advance` seconds of the run.
    pub(super) fn follow(&mut self, focus: Option<Node>, solving: bool, advance: f32) {
        if let Some(cell) = focus {
            (self.cell, self.solving, self.ended) = (Some(cell), solving, 0.0);
            self.level = (self.level + advance / FADE_SECONDS).min(1.0);
            self.out = (self.level, 0.0);
        } else {
            self.ended += advance;
            let (from, gone) = &mut self.out;
            *gone += advance;
            self.level = (*from * (1.0 - *gone / FADE_OUT_SECONDS)).clamp(0.0, self.level);
            if self.level == 0.0 {
                self.cell = None;
            }
        }
    }

    /// Starts the band along the route over, for a route that has just appeared.
    pub(super) fn restart_after(&mut self) {
        self.ended = 0.0;
    }

    /// How much the band along the route shows: fully for a while after the run, then fading to nothing.
    pub(super) fn after(&self) -> f32 {
        1.0 - ((self.ended - AFTER_HOLD_SECONDS) / AFTER_FADE_SECONDS).clamp(0.0, 1.0)
    }

    /// Where the light stays while the effects go, once the run shows no newest cell.
    pub(super) fn fading(&self) -> Option<Node> {
        self.cell.filter(|_| self.level > 0.0)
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
        if self.effects.torch() {
            1.0 - self.light.fade * (1.0 - ambient(&self.sizes))
        } else {
            1.0
        }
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
            let scale = 1.0 + (lens_scale(self.distance(centre), &self.sizes) - 1.0) * self.light.fade;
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
        self.colour(centre, fill)
    }

    /// The colour the light and the ripples give something of colour `fill` at `centre`.
    pub(super) fn colour(&self, centre: Point, fill: Color32) -> Color32 {
        let effects = self.effects;
        if !(effects.torch() || effects.glow() || effects.colour_ripple()) {
            return fill;
        }
        let ripple = if effects.colour_ripple() { self.ripples(centre).0 } else { 0.0 };
        let rgb = |colour: Color32| [colour.r(), colour.g(), colour.b()];
        let lit = |tints| {
            color_effect(
                fill.to_array(),
                rgb(self.light.glow),
                rgb(self.light.background),
                self.distance(centre),
                ripple,
                &self.sizes,
                tints,
            )
        };
        let tints = Tints {
            torch: effects.torch(),
            glow: effects.glow(),
        };
        let mut drawn = lit(tints);
        let fade = self.light.fade;
        if fade < 1.0 {
            // The light comes and goes with the run; the ripples keep their own time.
            let plain = if ripple > 0.0 { lit(Tints::default()) } else { fill.to_array() };
            drawn = mix(plain, [drawn[0], drawn[1], drawn[2]], fade);
        }
        let [r, g, b, _] = drawn;
        Color32::from_rgb(r, g, b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_mode_opens_again_as_itself_and_enables_only_what_it_switches_on() {
        for mode in [EffectMode::None, EffectMode::Calm, EffectMode::All] {
            let effects = Effects::of_mode(mode).unwrap();
            assert_eq!(EffectMode::of(&effects), mode);
            // A preset's names give the same effects back.
            assert_eq!(Effects::from_names(&effects.names()), effects);
        }
        let calm = Effects::of_mode(EffectMode::Calm).unwrap();
        assert_eq!(calm.shown(), Effects { calm: false, ..calm }, "Calm switches on only what it keeps");
        let allowed = EffectMode::Calm.allows();
        assert!(allowed.light && allowed.colours && !allowed.moving);
        assert_eq!(EffectMode::None.allows(), Allowed::default());
        let all = Effects::of_mode(EffectMode::All).unwrap();
        assert!(all.along.count() == 6 && all.lens == Lens::Magnify && all.ripple != Ripple::Off);
        assert_eq!(EffectMode::of(&Effects { light: Lamp::Glow, ..all }), EffectMode::Custom);
        // All along the run touches only the enabled ones.
        let open = Along {
            pop: false,
            flow: false,
            ..Along::every(true)
        };
        let some = Along { pop: true, ..Along::default() };
        assert_eq!(
            some.with(open, true),
            Along {
                pop: true,
                flow: false,
                ..Along::every(true)
            }
        );
        assert_eq!(
            Along::every(true).with(open, false),
            Along {
                pop: true,
                flow: true,
                ..Along::default()
            }
        );
    }

    #[test]
    fn calm_keeps_the_light_and_leaves_out_what_moves() {
        let names = [
            ArgEffect::Glow,
            ArgEffect::Magnify,
            ArgEffect::RippleShape,
            ArgEffect::Trail,
            ArgEffect::Pop,
            ArgEffect::Flow,
            ArgEffect::Reveal,
            ArgEffect::Calm,
        ];
        let effects = Effects::from_names(&names);
        assert_eq!(Effects::from_names(&effects.names()), effects);
        let shown = effects.shown();
        assert_eq!((shown.light, shown.lens, shown.ripple), (Lamp::Glow, Lens::Off, Ripple::Off));
        assert!(shown.along.trail && shown.along.reveal && !shown.along.pop && !shown.along.flow);
        assert!(!shown.options(1.0).bends());
        assert!(!Effects::from_names(&[ArgEffect::Calm, ArgEffect::Magnify]).any(), "nothing left to show");
    }

    #[test]
    fn a_fade_comes_in_quickly_and_goes_slowly() {
        let cell = crate::maze::NodeFactory::new(3, 3).at(1, 2).unwrap();
        let mut fade = Fade::default();
        fade.follow(Some(cell), true, FADE_SECONDS / 2.0);
        assert!((fade.level - 0.5).abs() < 1e-6);
        fade.follow(Some(cell), true, FADE_SECONDS);
        assert_eq!(fade.level, 1.0);
        fade.follow(None, true, 0.0);
        assert_eq!(fade.fading(), Some(cell), "paused, it holds");
        fade.follow(None, true, FADE_OUT_SECONDS * 0.75);
        assert_eq!(fade.fading(), Some(cell), "the light stays where the run ended while it goes");
        fade.follow(None, true, FADE_OUT_SECONDS * 0.75);
        assert_eq!((fade.level, fade.fading()), (0.0, None));
    }

    #[test]
    fn a_short_run_still_fades_out_over_the_whole_second() {
        let cell = crate::maze::NodeFactory::new(3, 3).at(1, 2).unwrap();
        let mut fade = Fade::default();
        fade.follow(Some(cell), true, FADE_SECONDS / 4.0);
        let from = fade.level;
        assert!(from < 0.5);
        fade.follow(None, true, FADE_OUT_SECONDS / 2.0);
        assert!((fade.level - from / 2.0).abs() < 1e-6, "halfway down at half the time");
        fade.follow(None, true, FADE_OUT_SECONDS * 0.4);
        assert!(fade.fading().is_some(), "still going just before the second is up");
        fade.follow(None, true, FADE_OUT_SECONDS * 0.1);
        assert_eq!((fade.level, fade.fading()), (0.0, None));
    }

    #[test]
    fn the_band_along_the_route_holds_then_fades_and_a_new_route_restarts_it() {
        let mut fade = Fade::default();
        fade.follow(None, true, AFTER_HOLD_SECONDS);
        assert_eq!(fade.after(), 1.0, "full while it holds");
        fade.follow(None, true, AFTER_FADE_SECONDS / 2.0);
        assert!((fade.after() - 0.5).abs() < 1e-6);
        fade.follow(None, true, AFTER_FADE_SECONDS);
        assert_eq!(fade.after(), 0.0);
        fade.restart_after();
        assert_eq!(fade.after(), 1.0);
    }
}
