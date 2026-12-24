//! The visual effects around the newest visited cell of an animation.

use std::cell::Cell;

use super::text;
use crate::cli::ArgEffect;
use crate::geometry::Point;
use crate::geometry::centres::Seam;
use crate::gui::effects::{
    FINALE_SECONDS, Sizes, Tints, ambient, bright, color_effect, mix, ring, ring_span, torchlight, unreached,
};
use crate::gui::work::{Work, note};
use crate::maze::{Node, Terrain};
use eframe::egui::Color32;

/// With more cells than this in reach, the effects that move cells are left out and only the
/// colours change, so a fine maze stays smooth.
pub(super) const MOST_BENT_CELLS: usize = 20_000;

/// How long the effects that end with a run take to come in as it starts, in seconds of the run.
pub(super) const FADE_SECONDS: f32 = 0.2;
/// How long they take to go once it ends, in seconds.
pub(super) const FADE_OUT_SECONDS: f32 = 1.0;
/// How long the paused newest cell keeps pulsing after a watched run is paused, in seconds: it
/// keeps starting ripples, popping and breathing the torch, then everything settles.
pub(super) const PAUSED_PULSE_SECONDS: f32 = 12.0;
/// How often the paused newest cell pops again, in seconds: slow, well under three a second.
pub(super) const PAUSED_POP_SECONDS: f32 = 1.0;
/// How often the torch breathes around the paused newest cell, in times a second.
const PAUSED_BREATH_HERTZ: f32 = 0.5;
/// How far the torch eases off between breaths, as a share of its reach into the dark.
const PAUSED_BREATH_DIP: f32 = 0.25;

/// How strongly the torch shows `since` seconds after a run was paused: breathing gently while
/// the newest cell pulses, then steady.
pub(super) fn paused_breath(since: f32) -> f32 {
    if !(0.0..PAUSED_PULSE_SECONDS).contains(&since) {
        return 1.0;
    }
    let wave = 0.5 - 0.5 * (std::f32::consts::TAU * PAUSED_BREATH_HERTZ * since).cos();
    1.0 - PAUSED_BREATH_DIP * wave
}

/// How long a recording goes on after a run for the band along the route, in seconds: the band
/// itself runs for as long as the route shows.
pub(super) const FLOW_TAIL_SECONDS: f32 = 3.0;

/// The effects that follow the run rather than its newest cell, each on or off.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Along {
    /// Newly reached cells keep a fading glow in the accent.
    pub(super) trail: bool,
    /// Fade between consecutive cell colours on the motion clock.
    pub(super) transitions: bool,
    /// Newly reached cells grow to full size.
    pub(super) pop: bool,
    /// Cells not reached yet sit sunk toward the background.
    pub(super) reveal: bool,
    /// A bright band travels along the found route.
    pub(super) flow: bool,
    /// Cells a solve is done with that still have unreached open ground beside them glow softly.
    pub(super) frontier: bool,
    /// Cells the run stepped back past turn a muted grey.
    pub(super) backtrack: bool,
    /// A soft halo in the accent around the start and the goal.
    pub(super) beacon: bool,
}

/// The two effects around the newest cell, and the effects along the run.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Effects {
    /// Cells fade toward the background away from the newest cell.
    pub(super) torch: bool,
    /// Rings of light and shade travel out from newly reached cells, pushing cells gently aside where cells
    /// may move.
    pub(super) ripple: bool,
    pub(super) along: Along,
    /// Keeps the torch and the effects that only change colours where cells stand, and leaves out
    /// whatever moves: ripples, pop and flow.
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
            Self::None => text::effects_none(),
            Self::Calm => text::effects_calm(),
            Self::All => text::effects_all(),
            Self::Custom => text::effects_custom(),
        }
    }

    /// What the mode does, in a few words.
    pub(super) fn summary(self) -> &'static str {
        match self {
            Self::None => text::effects_none_about(),
            Self::Calm => text::effects_calm_about(),
            Self::All => text::effects_all_about(),
            Self::Custom => text::effects_custom_about(),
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
    /// The torch.
    pub(super) light: bool,
    /// The effects along the run that only change colours.
    pub(super) colours: bool,
    /// Ripples, pop and flow, which move cells.
    pub(super) moving: bool,
}

impl Along {
    /// Every effect along the run on, or every one off.
    pub(super) fn every(on: bool) -> Self {
        Self {
            trail: on,
            transitions: on,
            pop: on,
            reveal: on,
            flow: on,
            frontier: on,
            backtrack: on,
            beacon: on,
        }
    }

    /// The effects along the run that have something to show in a build: not Reveal, whose fog
    /// barely differs from uncarved ground, nor Frontier or Beacon, which need a solve's ends.
    pub(super) fn for_build() -> Self {
        Self {
            reveal: false,
            frontier: false,
            beacon: false,
            ..Self::every(true)
        }
    }

    /// The effects along the run that show around the snake or the mouse: the trail alone. Reveal, Frontier, Backtrack and
    /// Beacon need a search and its ends; Pop and Flow are left out by choice.
    pub(super) fn for_snake() -> Self {
        Self {
            trail: true,
            ..Self::every(false)
        }
    }

    /// The effects along the run that show in a race's lanes: not Frontier, which would cost each lane its own search for
    /// open ground every frame, nor Flow, as no lane shows its route alone.
    pub(super) fn for_race() -> Self {
        Self {
            flow: false,
            frontier: false,
            ..Self::every(true)
        }
    }

    /// Those on in both.
    pub(super) fn and(self, other: Self) -> Self {
        Self {
            trail: self.trail && other.trail,
            transitions: self.transitions && other.transitions,
            pop: self.pop && other.pop,
            reveal: self.reveal && other.reveal,
            flow: self.flow && other.flow,
            frontier: self.frontier && other.frontier,
            backtrack: self.backtrack && other.backtrack,
            beacon: self.beacon && other.beacon,
        }
    }

    /// These, with those in `which` set to `on`.
    pub(super) fn with(self, which: Self, on: bool) -> Self {
        let set = |was: bool, picked: bool| if picked { on } else { was };
        Self {
            trail: set(self.trail, which.trail),
            transitions: set(self.transitions, which.transitions),
            pop: set(self.pop, which.pop),
            reveal: set(self.reveal, which.reveal),
            flow: set(self.flow, which.flow),
            frontier: set(self.frontier, which.frontier),
            backtrack: set(self.backtrack, which.backtrack),
            beacon: set(self.beacon, which.beacon),
        }
    }

    /// How many are on.
    pub(super) fn count(&self) -> usize {
        [
            self.trail,
            self.transitions,
            self.pop,
            self.reveal,
            self.flow,
            self.frontier,
            self.backtrack,
            self.beacon,
        ]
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
                torch: true,
                along: Along {
                    pop: false,
                    flow: false,
                    ..Along::every(true)
                },
                calm: true,
                ..Self::default()
            }),
            EffectMode::All => Some(Self {
                torch: true,
                ripple: true,
                along: Along::every(true),
                calm: false,
            }),
            EffectMode::Custom => None,
        }
    }

    /// From effect names, as presets keep them.
    pub(super) fn from_names(names: &[ArgEffect]) -> Self {
        names.iter().fold(Self::default(), |mut effects, name| {
            match name {
                ArgEffect::Torch => effects.torch = true,
                ArgEffect::Ripple => effects.ripple = true,
                ArgEffect::Trail => effects.along.trail = true,
                ArgEffect::CellTransitions => effects.along.transitions = true,
                ArgEffect::Pop => effects.along.pop = true,
                ArgEffect::Reveal => effects.along.reveal = true,
                ArgEffect::Flow => effects.along.flow = true,
                ArgEffect::Frontier => effects.along.frontier = true,
                ArgEffect::Backtrack => effects.along.backtrack = true,
                ArgEffect::Beacon => effects.along.beacon = true,
                ArgEffect::Calm => effects.calm = true,
            }
            effects
        })
    }

    /// The names of the effects switched on, for a preset.
    pub(super) fn names(&self) -> Vec<ArgEffect> {
        let torch = self.torch.then_some(ArgEffect::Torch);
        let ripple = self.ripple.then_some(ArgEffect::Ripple);
        let Along {
            trail,
            transitions,
            pop,
            reveal,
            flow,
            frontier,
            backtrack,
            beacon,
        } = self.along;
        let along = [
            (trail, ArgEffect::Trail),
            (transitions, ArgEffect::CellTransitions),
            (pop, ArgEffect::Pop),
            (reveal, ArgEffect::Reveal),
            (flow, ArgEffect::Flow),
            (frontier, ArgEffect::Frontier),
            (backtrack, ArgEffect::Backtrack),
            (beacon, ArgEffect::Beacon),
        ];
        let along = along.into_iter().filter(|(on, _)| *on).map(|(_, name)| Some(name));
        let calm = self.calm.then_some(ArgEffect::Calm);
        [torch, ripple].into_iter().chain(along).chain([calm]).flatten().collect()
    }

    /// The effects that show: all those chosen, or with Calm only those that move nothing, still
    /// marked Calm so that the beacon holds still.
    pub(super) fn shown(&self) -> Self {
        if !self.calm {
            return *self;
        }
        let Along {
            trail,
            transitions,
            reveal,
            frontier,
            backtrack,
            beacon,
            ..
        } = self.along;
        Self {
            torch: self.torch,
            along: Along {
                trail,
                transitions,
                reveal,
                frontier,
                backtrack,
                beacon,
                ..Along::default()
            },
            calm: true,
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

    /// Only the effects that show in a build, as [`Along::for_build`] names them.
    pub(super) fn for_build(mut self) -> Self {
        self.along = self.along.and(Along::for_build());
        self
    }

    pub(super) fn for_snake(mut self) -> Self {
        self.along = self.along.and(Along::for_snake());
        self
    }

    /// Only the effects that show in a race's lanes, as [`Along::for_race`] names them.
    pub(super) fn for_race(mut self) -> Self {
        self.along = self.along.and(Along::for_race());
        self
    }

    /// Cell transitions update the cached mesh directly, even outside the light.
    pub(super) fn needs_light(mut self) -> bool {
        self.along.transitions = false;
        self.any()
    }

    /// Whether any effect shows.
    pub(super) fn any(&self) -> bool {
        Self { calm: false, ..self.shown() } != Self::default()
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

    pub(super) fn torch(&self) -> bool {
        self.effects.torch
    }

    fn ripple(&self) -> bool {
        self.effects.ripple
    }

    /// Whether any effect moves cells: the ripples push them.
    pub(super) fn bends(&self) -> bool {
        self.ripple()
    }

    /// How far from the lit cell the effects around it reach, in points. Beyond it the torch
    /// changes cells, all by the same amount, and ripples reach from where they started.
    pub(super) fn reach(&self, sizes: &Sizes) -> f32 {
        if self.torch() { sizes.torch } else { 0.0 }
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
    /// Seconds of the run: they stand still while it is paused. The trail keeps this time.
    pub(super) time: f32,
    /// Seconds of the motion clock, which runs on while the run is paused: ripples, pop, the
    /// bands, the beacon and the fades keep this time.
    pub(super) motion: f32,
    /// The theme accent, which the effects along the run tint toward.
    pub(super) accent: Color32,
    /// What the trail tints toward instead of the bright accent: the snake's colour on Snake.
    pub(super) trail: Option<Color32>,
    /// The theme background, which the torch fades toward.
    pub(super) background: Color32,
    /// The band crossing the maze because a watched run just ended.
    pub(super) finale: Option<Finale>,
    /// How much the effects that end with the run show, from 0 to 1, as it starts and ends. The
    /// band along the route, the ripples and the band at the end keep their own time.
    pub(super) fade: f32,
    /// How strongly the torch shows, from 0 to 1: it breathes for a while after a run is paused.
    pub(super) breath: f32,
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
    /// How far the effects showed when the run ended, and seconds since: they go from there
    /// over [`FADE_OUT_SECONDS`], however far they had come in.
    out: (f32, f32),
}

impl Fade {
    /// Comes in while a run shows its newest cell `focus`, and goes once it shows none, by
    /// `advance` seconds of the motion clock, so a fade finishes while the run is paused.
    pub(super) fn follow(&mut self, focus: Option<Node>, solving: bool, advance: f32) {
        if let Some(cell) = focus {
            (self.cell, self.solving) = (Some(cell), solving);
            self.level = (self.level + advance / FADE_SECONDS).min(1.0);
            self.out = (self.level, 0.0);
        } else {
            let (from, gone) = &mut self.out;
            *gone += advance;
            self.level = (*from * (1.0 - *gone / FADE_OUT_SECONDS)).clamp(0.0, self.level);
            if self.level == 0.0 {
                self.cell = None;
            }
        }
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
    /// The joined edges of the grid, which the light and the ripples cross.
    pub(super) seam: Seam,
    /// The least of its own colour a cell not reached yet keeps under Reveal and Torch together, by its terrain.
    pub(super) least_kept: [f32; Terrain::ALL.len()],
    /// The last colour the fog was worked out for beyond the torch's reach, and what it came to, by the cells' terrain and
    /// for walls: most of a large maze is one of those few colours.
    pub(super) fog: [Cell<(Color32, [u8; 4])>; Terrain::ALL.len() + 1],
}

impl Lit<'_> {
    /// How far a point in maze coordinates is from the lit cell, in points on screen.
    pub(super) fn distance(&self, at: Point) -> f32 {
        self.seam.distance(self.focus, at) * self.scale
    }

    /// How far the effects around the lit cell reach, in maze units.
    #[cfg(test)]
    pub(super) fn reach(&self) -> f32 {
        self.effects.reach(&self.sizes) / self.scale.max(f32::EPSILON)
    }

    /// Whether an effect around the lit cell, or a ripple, reaches the cell centred at `centre`.
    /// Asked of every cell of a lit frame: left as a call, such a frame takes half as long again.
    #[inline]
    pub(super) fn touches(&self, centre: Point) -> bool {
        let near = self.effects.torch() && self.distance(centre) <= self.effects.reach(&self.sizes);
        near || self
            .rings()
            .any(|(pulse, span)| span.contains(&(self.seam.distance(pulse.at, centre) * self.scale)))
    }

    /// The ripples running, each with how near to its start and how far from it its ring shows.
    fn rings(&self) -> impl Iterator<Item = (&Pulse, std::ops::Range<f32>)> {
        self.pulses.iter().map(|pulse| (pulse, ring_span(pulse.age, &self.sizes)))
    }

    /// Whether the band crossing the maze at a run's end shows this frame.
    pub(super) fn finale(&self) -> Option<Finale> {
        self.light
            .finale
            .filter(|finale| self.effects.effects.ripple && finale.running(self.light.motion))
    }

    /// How much of their own colour the torch leaves cells beyond its reach, the rest being the
    /// background; 1 without the torch.
    pub(super) fn ambient(&self) -> f32 {
        if self.effects.torch() {
            1.0 - self.light.fade * self.light.breath * (1.0 - ambient(&self.sizes))
        } else {
            1.0
        }
    }

    /// How much of its own colour the torch leaves the cell centred at `centre`.
    pub(super) fn kept_at(&self, centre: Point) -> f32 {
        if !self.effects.torch() {
            return 1.0;
        }
        torchlight(self.distance(centre), &self.sizes)
    }

    /// The colour `base` takes under the fog at `centre`, on open ground of `terrain` or on a wall.
    pub(super) fn fogged(
        &self,
        centre: Point,
        base: [u8; 4],
        terrain: Option<Terrain>,
        background: [u8; 3],
    ) -> [u8; 4] {
        let least = self.least_kept[terrain.unwrap_or_default() as usize];
        let torch = self.effects.torch();
        let fog = |kept| unreached(kept, least, base, background, &self.sizes);
        if torch && self.distance(centre) <= self.sizes.torch {
            return fog(self.kept_at(centre));
        }
        let last = &self.fog[terrain.map_or(Terrain::ALL.len(), |terrain| terrain as usize)];
        let [r, g, b, a] = base;
        let key = Color32::from_rgba_premultiplied(r, g, b, a);
        if last.get().0 != key {
            last.set((key, fog(if torch { ambient(&self.sizes) } else { 1.0 })));
        }
        last.get().1
    }

    /// How strongly the ripples' rings show on the cell centred at `centre`, and how far they push
    /// it, in maze units.
    fn ripples(&self, centre: Point) -> (f32, (f32, f32)) {
        let (mut strength, mut push) = (0.0, (0.0, 0.0));
        for (pulse, span) in self.rings() {
            let (dx, dy) = self.seam.fold(pulse.at, centre);
            let length = dx.hypot(dy);
            if !span.contains(&(length * self.scale)) {
                continue;
            }
            note(Work::Rings, 1);
            let ring = ring(length * self.scale, pulse.age, &self.sizes);
            strength += ring;
            if length > 0.001 {
                let left = self.seam.meeting((dx, dy));
                push = (push.0 + ring * left.0 * dx / length, push.1 + ring * left.1 * dy / length);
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
        if !self.moves() {
            return;
        }
        if self.effects.ripple() {
            let (_, (dx, dy)) = self.ripples(centre);
            for point in points.iter_mut() {
                *point = (point.0 + dx, point.1 + dy);
            }
        }
    }

    /// Whether the ripples move cells this frame.
    pub(super) fn moves(&self) -> bool {
        self.bends && self.effects.bends() && !self.pulses.is_empty()
    }

    /// The colour the light and the ripples give something of colour `fill` at `centre`.
    pub(super) fn colour(&self, centre: Point, fill: Color32) -> Color32 {
        let effects = self.effects;
        if !(effects.torch() || effects.ripple()) {
            return fill;
        }
        let ripple = if effects.ripple() { self.ripples(centre).0 } else { 0.0 };
        let rgb = |colour: Color32| [colour.r(), colour.g(), colour.b()];
        let lit = |tints| {
            color_effect(
                fill.to_array(),
                rgb(self.light.background),
                bright(rgb(self.light.accent), rgb(self.light.background)),
                self.distance(centre),
                ripple,
                &self.sizes,
                tints,
            )
        };
        let mut drawn = lit(Tints { torch: effects.torch() });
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
        assert_eq!(calm.shown(), calm, "Calm switches on only what it keeps");
        let allowed = EffectMode::Calm.allows();
        assert!(allowed.light && allowed.colours && !allowed.moving);
        assert_eq!(EffectMode::None.allows(), Allowed::default());
        let all = Effects::of_mode(EffectMode::All).unwrap();
        assert!(all.along.count() == 8 && all.torch && all.ripple);
        assert_eq!(EffectMode::of(&Effects { torch: false, ..all }), EffectMode::Custom);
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
            ArgEffect::Torch,
            ArgEffect::Ripple,
            ArgEffect::Trail,
            ArgEffect::CellTransitions,
            ArgEffect::Pop,
            ArgEffect::Flow,
            ArgEffect::Reveal,
            ArgEffect::Calm,
        ];
        let effects = Effects::from_names(&names);
        assert_eq!(Effects::from_names(&effects.names()), effects);
        let shown = effects.shown();
        assert_eq!((shown.torch, shown.ripple), (true, false));
        assert!(
            shown.along.transitions && shown.along.trail && shown.along.reveal && !shown.along.pop && !shown.along.flow
        );
        assert!(!shown.options(1.0).bends());
        assert!(!Effects::from_names(&[ArgEffect::Calm, ArgEffect::Ripple]).any(), "nothing left to show");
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
}
