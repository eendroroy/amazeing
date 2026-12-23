//! The line around the snake, the mouse and the food that keeps them clear of whatever they cross.

use super::*;

/// The least contrast that makes an edge stand out, as WCAG asks of shapes.
pub(super) const EDGE: f64 = 3.0;

/// Who walks the maze, and so which colours lie around them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Walker {
    Mouse,
    Snake,
}

/// How much of a walker its size on screen has room for, by the physical pixels a cell takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Detail {
    /// Only where it is and which way it looks.
    Locator,
    /// A bold shape without eyes or highlights.
    Bold,
    /// Every feature, drawn plainly.
    Plain,
    /// Every feature at its true size.
    Full,
}

impl Detail {
    const STARTS: [(Self, f32); 3] = [(Self::Full, 24.0), (Self::Plain, 12.0), (Self::Bold, 6.0)];

    /// The detail for cells of this many pixels; `was` holds on a pixel past its bounds, so that a zoom that rests on
    /// one does not flicker.
    pub(super) fn of(pixels: f32, was: Option<Self>) -> Self {
        let at = |pixels: f32| {
            Self::STARTS
                .into_iter()
                .find(|&(_, from)| pixels >= from)
                .map_or(Self::Locator, |(detail, _)| detail)
        };
        match was {
            Some(was) if at(pixels - 1.0) <= was && was <= at(pixels + 1.0) => was,
            _ => at(pixels),
        }
    }

    /// The width of a rim's inner line, in physical pixels: it has ground, or an outer line, on one side and the fill
    /// on the other, so it needs a pixel that neither blends with. The outer line only has to meet the ground.
    const fn inner(self) -> f32 {
        match self {
            Self::Full | Self::Plain => 2.0,
            Self::Bold | Self::Locator => 1.5,
        }
    }

    /// Wide enough to fill three quarters of some pixel wherever it falls.
    const fn outer(self) -> f32 {
        match self {
            Self::Full | Self::Plain => 1.5,
            Self::Bold | Self::Locator => 1.25,
        }
    }
}

/// Lines around a shape, the innermost first.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(super) struct Rim(Vec<Color32>);

impl Rim {
    /// The plainest rim that keeps every one of `fills` clear of every one of `grounds`: none, one line, or a dark and
    /// a light one. Lines take the darkest or lightest of the theme's neutral colours, or black or white where those fall short. It
    /// depends on nothing that changes from frame to frame, so it never flickers.
    pub(super) fn around(fills: &[Color32], grounds: &[Color32], scheme: &ColorScheme) -> Self {
        // Neutral colours only: the ground's, and the peak of a search, white in dark themes.
        let inks = [
            scheme.color_bg,
            scheme.color_block,
            scheme.color_open,
            scheme.color_perimeter,
            scheme.color_visiting_peak,
        ];
        let by_light = |a: &u32, b: &u32| cli::luminance(*a).total_cmp(&cli::luminance(*b));
        let theme = [inks.into_iter().min_by(by_light), inks.into_iter().max_by(by_light)];
        let [dark, light] = theme.map(|ink| color(ink.expect("there are inks")));
        let mut best = (Self::default(), 0.0);
        for (dark, light) in [(dark, light), (Color32::BLACK, Color32::WHITE)] {
            let (near, far) = if Self::contrast(dark, fills) >= Self::contrast(light, fills) {
                (dark, light)
            } else {
                (light, dark)
            };
            for lines in [vec![], vec![near], vec![far], vec![near, far]] {
                let rim = Self(lines);
                let clear = rim.clearance(fills, grounds);
                if clear > best.1 + 0.01 && best.1 < EDGE {
                    best = (rim, clear);
                }
            }
        }
        best.0
    }

    /// The least contrast of `ink` with any of `fills`.
    fn contrast(ink: Color32, fills: &[Color32]) -> f64 {
        let hex = crate::gui::look::packed;
        fills
            .iter()
            .map(|&fill| cli::contrast(hex(ink), hex(fill)))
            .fold(f64::INFINITY, f64::min)
    }

    /// How well the edge shows where it shows least: the strongest contrast a ground has with the fill or a line, for
    /// the worst pair of them.
    pub(super) fn clearance(&self, fills: &[Color32], grounds: &[Color32]) -> f64 {
        let hex = crate::gui::look::packed;
        let mut worst = f64::INFINITY;
        for &ground in grounds {
            for &fill in fills {
                let bands = self.0.iter().chain([&fill]);
                let shows = bands.map(|&band| cli::contrast(hex(band), hex(ground))).fold(1.0, f64::max);
                worst = worst.min(shows);
            }
        }
        worst
    }

    /// How far the outermost line reaches beyond the shape, in points.
    pub(super) fn reach(&self, detail: Detail, density: f32) -> f32 {
        self.lines(detail, density).next().map_or(0.0, |(grow, _)| grow)
    }

    /// Each line with how far it reaches beyond the shape, in points, the outermost first: drawn in this order under
    /// the shape, they lie around it.
    pub(super) fn lines(&self, detail: Detail, density: f32) -> impl Iterator<Item = (f32, Color32)> + '_ {
        let reach =
            move |(at, &colour): (usize, &Color32)| ((detail.inner() + at as f32 * detail.outer()) / density, colour);
        self.0.iter().enumerate().rev().map(reach)
    }
}

/// The lines that suit a scheme, worked out once when it is chosen.
pub(super) struct Dress {
    /// Around the mouse's coat and tail.
    pub(super) mouse: Rim,
    /// Around the snake, all of it alike.
    pub(super) snake: Rim,
    pub(super) food: Rim,
    /// The body from behind the head to the tail's tip.
    pub(super) ramp: [Color32; 256],
}

impl Dress {
    pub(super) fn new(scheme: &ColorScheme) -> Self {
        let mouse = [scheme.color_mouse_coat, scheme.color_mouse_tail].map(color);
        let ramp = std::array::from_fn(|level| body_shade(scheme, level as u8));
        let snake = [color(scheme.color_snake_head), ramp[0], ramp[64], ramp[128], ramp[192], ramp[255]];
        let ways = grounds(Walker::Snake, scheme);
        Self {
            mouse: Rim::around(&mouse, &grounds(Walker::Mouse, scheme), scheme),
            snake: Rim::around(&snake, &ways, scheme),
            food: Rim::around(&[color(scheme.color_food)], &ways, scheme),
            ramp,
        }
    }
}

/// The ink, dark or light, that reads best on `fill`: the theme's background or passages, or black or white where
/// neither reaches 4.5:1.
pub(super) fn ink(fill: Color32, scheme: &ColorScheme) -> Color32 {
    let hex = crate::gui::look::packed;
    let reads = |ink: &Color32| cli::contrast(hex(*ink), hex(fill));
    let best = |inks: [Color32; 2]| if reads(&inks[0]) >= reads(&inks[1]) { inks[0] } else { inks[1] };
    let own = best([color(scheme.color_bg), color(scheme.color_open)]);
    if reads(&own) >= 4.5 {
        own
    } else {
        best([Color32::BLACK, Color32::WHITE])
    }
}

/// Every colour that can lie beside a walker: the cells of its tab, the walls and the gaps between them, and the
/// text of a mouse's map.
pub(super) fn grounds(walker: Walker, scheme: &ColorScheme) -> Vec<Color32> {
    let mut grounds = [scheme.color_bg, scheme.color_block, scheme.color_open, scheme.color_perimeter]
        .map(color)
        .to_vec();
    match walker {
        Walker::Mouse => {
            let marks = [Mark::Source, Mark::Destination, Mark::Path, Mark::Traversed, Mark::Unseen];
            let marks = marks.map(|mark| fill(scheme, OPEN, Some(mark)));
            grounds.extend(marks);
            // The text of the map is on the background, tinted where the mouse was or has yet to look.
            grounds.extend(marks[3..].iter().map(|&mark| mix(color(scheme.color_bg), mark, letters::TINT)));
        }
        Walker::Snake => {
            let legs = (0..=8).map(Mark::Leg);
            let marks = legs.chain([Mark::Food(true), Mark::Food(false)]);
            grounds.extend(marks.map(|mark| fill(scheme, OPEN, Some(mark))));
        }
    }
    grounds
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gui::themes;

    fn walkers(scheme: &ColorScheme) -> [(Walker, Vec<Color32>); 6] {
        let one = |walker, colours: &[u32]| (walker, colours.iter().map(|&c| color(c)).collect());
        [
            one(Walker::Mouse, &[scheme.color_mouse_coat]),
            one(Walker::Mouse, &[scheme.color_mouse_tail]),
            one(Walker::Snake, &[scheme.color_snake_head]),
            one(Walker::Snake, &[scheme.color_snake_body, scheme.color_snake_tail]),
            one(Walker::Snake, &[scheme.color_food]),
            one(Walker::Snake, &[scheme.color_snake_head, scheme.color_snake_body, scheme.color_snake_tail]),
        ]
    }

    #[test]
    fn a_rim_clears_every_ground_in_every_theme() {
        for (name, scheme) in themes::all() {
            for (walker, fills) in walkers(scheme) {
                let grounds = grounds(walker, scheme);
                let rim = Rim::around(&fills, &grounds, scheme);
                assert!(rim.clearance(&fills, &grounds) >= EDGE, "{name} {walker:?} {fills:?}: {rim:?}");
            }
        }
    }

    #[test]
    fn a_rim_clears_every_ground_of_a_scheme_without_contrast() {
        let grey = |level: u32| level * 0x01_01_01;
        for ground in [0x20, 0x60, 0x77, 0x90, 0xd0] {
            let scheme = ColorScheme {
                color_bg: grey(ground),
                color_block: grey(ground + 4),
                color_open: grey(ground + 8),
                color_mouse_coat: grey(ground + 6),
                ..ColorScheme::default()
            };
            let (fills, grounds) = ([color(scheme.color_mouse_coat)], grounds(Walker::Mouse, &scheme));
            let rim = Rim::around(&fills, &grounds, &scheme);
            assert!(rim.clearance(&fills, &grounds) >= EDGE, "{ground:x}: {rim:?}");
        }
    }

    #[test]
    fn a_rim_is_no_heavier_than_it_must_be() {
        let scheme = ColorScheme::default();
        let (black, white, grey) = (Color32::BLACK, Color32::WHITE, Color32::from_gray(0x77));
        assert_eq!(Rim::around(&[white], &[black], &scheme), Rim::default());
        assert_eq!(Rim::around(&[white], &[black, white], &scheme).0.len(), 1);
        assert_eq!(Rim::around(&[grey], &[black, grey, white], &scheme).0.len(), 1);
        // One line around a shape both dark and light loses one end or the other.
        assert_eq!(Rim::around(&[black, white], &[black, white], &scheme).0.len(), 2);
    }

    #[test]
    fn lines_go_from_the_outermost_in() {
        let rim = Rim(vec![Color32::BLACK, Color32::WHITE]);
        let lines: Vec<_> = rim.lines(Detail::Full, 2.0).collect();
        assert_eq!(lines, [(1.75, Color32::WHITE), (1.0, Color32::BLACK)]);
    }

    #[test]
    fn detail_follows_the_size_and_holds_on_at_its_bounds() {
        let sizes = [(30.0, Detail::Full), (16.0, Detail::Plain), (8.0, Detail::Bold), (3.0, Detail::Locator)];
        for (pixels, detail) in sizes {
            assert_eq!(Detail::of(pixels, None), detail);
            assert_eq!(Detail::of(pixels, Some(Detail::Full)), detail);
        }
        assert_eq!(Detail::of(23.5, Some(Detail::Full)), Detail::Full);
        assert_eq!(Detail::of(24.5, Some(Detail::Plain)), Detail::Plain);
        assert_eq!(Detail::of(22.5, Some(Detail::Full)), Detail::Plain);
        assert_eq!(Detail::of(25.5, Some(Detail::Plain)), Detail::Full);
    }

    #[test]
    fn eyes_read_on_every_face() {
        for (name, scheme) in themes::all() {
            for face in [scheme.color_mouse_coat, scheme.color_snake_head] {
                let reads = cli::contrast(crate::gui::look::packed(ink(color(face), scheme)), face);
                assert!(reads >= 4.5, "{name} {face:06x}: {reads:.2}");
            }
        }
    }
}
