//! The app icon's colours, taken from a theme.

use crate::cli::{ColorScheme, apart, from_oklab, oklab};

/// How far, in OKLab, the route keeps from the walls beside it.
const CLEAR: f64 = 0.25;

/// What an icon is painted with.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Palette {
    pub(super) outline: u32,
    pub(super) wall: u32,
    /// The colours the route runs through, evenly spaced; two at least.
    stops: Vec<u32>,
}

impl Palette {
    /// The bundled icon's own colours: a route from blue to amber on navy.
    pub(super) fn bundled() -> Self {
        Self {
            outline: 0x010306,
            wall: 0x14243a,
            stops: vec![0x4cc9f0, 0x4fd1b5, 0x93e195, 0xd6d36a, 0xffb964],
        }
    }

    /// The colours of `scheme`, shown under the name `theme`.
    pub(super) fn of(theme: &str, scheme: &ColorScheme) -> Self {
        // Light walls keep a dark edge, so that the icon shows on white too.
        let (outline, wall) = if scheme.is_light() {
            (scheme.color_block, scheme.color_open)
        } else {
            (scheme.color_bg, scheme.color_block)
        };
        let stops = picked(theme, scheme).unwrap_or_else(|| route_stops(scheme, wall));
        Self { outline, wall, stops }
    }

    /// `count` colours from the start of the route to its end.
    pub(super) fn route(&self, count: usize) -> Vec<u32> {
        let last = self.stops.len() - 1;
        (0..count)
            .map(|cell| {
                let along = (cell * last) as f64 / (count - 1).max(1) as f64;
                let from = (along as usize).min(last - 1);
                mix(self.stops[from], self.stops[from + 1], along - from as f64)
            })
            .collect()
    }
}

/// The colour `part` of the way from `from` to `to`; each end comes back as it is.
fn mix(from: u32, to: u32, part: f64) -> u32 {
    const NOTHING: f64 = 1e-9;
    if part < NOTHING {
        return from;
    }
    if part > 1.0 - NOTHING {
        return to;
    }
    let (from, to) = (oklab(from), oklab(to));
    from_oklab(std::array::from_fn(|i| from[i] + (to[i] - from[i]) * part))
}

/// Routes chosen by eye for the built-in themes whose colours run together badly in the usual order.
fn picked(theme: &str, scheme: &ColorScheme) -> Option<Vec<u32>> {
    let ColorScheme {
        color_heat_low: low,
        color_heat_high: high,
        color_visiting: visiting,
        color_source: source,
        color_destination: destination,
        color_path: path,
        ..
    } = *scheme;
    Some(match theme {
        "contrast-ember" | "ocean-night" => vec![low, visiting, destination, path],
        "high-contrast" => vec![path, visiting, source, destination],
        "safe-night" => vec![low, path, destination],
        "ink-night" => vec![low, path, visiting],
        "linen-day" => vec![visiting, high, destination],
        "paper-day" => vec![visiting, destination, path],
        _ => return None,
    })
}

/// From the heatmap's low end through the search to the path, leaving out what the walls would swallow.
fn route_stops(scheme: &ColorScheme, wall: u32) -> Vec<u32> {
    let clear = |color: &u32| apart(*color, wall) >= CLEAR;
    let end = if clear(&scheme.color_path) {
        scheme.color_path
    } else {
        scheme.color_heat_high
    };
    let wanted = [scheme.color_heat_low, scheme.color_visiting, end];
    let stops: Vec<u32> = wanted.into_iter().filter(clear).collect();
    if stops.len() > 1 {
        return stops;
    }
    wanted.map(|color| cleared(color, wall)).to_vec()
}

/// `color` made lighter against dark walls, or darker against light ones, until it stands clear of them.
fn cleared(color: u32, wall: u32) -> u32 {
    let step = if oklab(wall)[0] < 0.5 { 0.01 } else { -0.01 };
    let [lightness, a, b] = oklab(color);
    (0..=100)
        .map(|steps| {
            if steps == 0 {
                color
            } else {
                from_oklab([(lightness + step * f64::from(steps)).clamp(0.0, 1.0), a, b])
            }
        })
        .find(|&color| apart(color, wall) >= CLEAR)
        .unwrap_or(if step > 0.0 { 0xffffff } else { 0 })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gui::themes;

    #[test]
    fn every_built_in_route_stands_clear_of_its_walls() {
        for (name, scheme) in themes::all() {
            let palette = Palette::of(name, scheme);
            for stop in &palette.stops {
                assert!(apart(*stop, palette.wall) >= CLEAR, "{name}: {stop:06x}");
            }
        }
    }

    #[test]
    fn a_theme_of_nearly_one_colour_still_shows_a_route() {
        for grey in [0x000000, 0x202020, 0x707070, 0x909090, 0xf0f0f0, 0xffffff] {
            let scheme = ColorScheme {
                color_bg: grey,
                color_block: grey,
                color_open: grey,
                color_heat_low: grey,
                color_heat_high: grey,
                color_visiting: grey,
                color_path: grey,
                ..ColorScheme::default()
            };
            let palette = Palette::of(themes::CUSTOM, &scheme);
            assert!(palette.stops.len() > 1);
            for stop in palette.route(7) {
                assert!(apart(stop, palette.wall) >= CLEAR, "{grey:06x}: {stop:06x}");
            }
        }
    }

    #[test]
    fn a_route_starts_and_ends_on_its_stops() {
        let palette = Palette::bundled();
        assert_eq!(palette.route(5), palette.stops);
        let longer = palette.route(8);
        assert_eq!((longer[0], longer[7]), (0x4cc9f0, 0xffb964));
        assert_eq!(palette.route(1), [0x4cc9f0]);
    }
}
