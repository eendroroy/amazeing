//! The colour schemes built into the interface.

use crate::cli::ColorScheme;

/// Name used for the scheme passed with `--colors`.
pub(super) const CUSTOM: &str = "custom";
pub(super) const DEFAULT: &str = "twilight-aurora";

macro_rules! bundled {
    ($($name:literal),*) => {
        [$(($name, include_str!(concat!("../../assets/scheme/", $name, ".toml")))),*]
    };
}

/// In the order the theme menu lists them: the dark themes, then high contrast, e-ink and light.
const BUNDLED: [(&str, &str); 21] = bundled!(
    "twilight-aurora",
    "ocean-night",
    "ember-night",
    "parchment-night",
    "sage-night",
    "mocha-pastel",
    "rose-dusk",
    "wave-ink",
    "city-night",
    "evergreen-night",
    "fjord",
    "safe-night",
    "high-contrast",
    "contrast-ember",
    "contrast-aurora",
    "contrast-neon",
    "ink-night",
    "slate-ink",
    "kaleido-night",
    "paper-day",
    "linen-day"
);

/// The built-in themes drawn on a light background.
#[cfg(test)]
const LIGHT: [&str; 2] = ["paper-day", "linen-day"];

pub(super) fn names() -> impl Iterator<Item = &'static str> {
    BUNDLED.iter().map(|(name, _)| *name)
}

/// Every built-in theme with its colours, read once.
pub(super) fn all() -> &'static [(&'static str, ColorScheme)] {
    static ALL: std::sync::OnceLock<Vec<(&'static str, ColorScheme)>> = std::sync::OnceLock::new();
    ALL.get_or_init(|| names().filter_map(|name| Some((name, bundled(name)?))).collect())
}

pub(super) fn bundled(name: &str) -> Option<ColorScheme> {
    let (_, text) = BUNDLED.iter().find(|(bundled, _)| *bundled == name)?;
    Some(toml::from_str(text).expect("bundled schemes are valid"))
}

/// Every colour of `scheme`, with its name and what it paints, in the order the colours window lists them.
pub(super) fn roles(scheme: &ColorScheme) -> [(u32, &'static str, &'static str); 14] {
    [
        (scheme.color_bg, "Background", "Behind the maze and around it."),
        (scheme.color_open, "Open", "Passages: cells a run can enter."),
        (scheme.color_block, "Wall", "Walls: cells no run can enter."),
        (scheme.color_perimeter, "Perimeter", "The outline around the maze, when Perimeter is on."),
        (scheme.color_source, "Start", "Where a run starts."),
        (scheme.color_destination, "Goal", "Where a solve heads for."),
        (scheme.color_visiting_peak, "Newest", "Cells a run has just reached; they fade toward Visiting."),
        (scheme.color_visiting, "Visiting", "Cells a run has reached and still works from."),
        (scheme.color_traversed, "Traversed", "Cells a run is done with."),
        (scheme.color_path, "Route", "The route found from start to goal."),
        (scheme.color_heat_low, "Heat low", "The low end of the heatmap: reached first or near."),
        (scheme.color_heat_high, "Heat high", "The high end of the heatmap: reached last or far."),
        (scheme.color_mud, "Mud", "Ground that costs 5 to cross."),
        (scheme.color_water, "Water", "Ground that costs 10 to cross."),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::{apart, contrast, luminance};

    #[test]
    fn the_colours_window_names_and_describes_each_colour_once() {
        let roles = roles(&bundled(DEFAULT).unwrap());
        let mut names: Vec<_> = roles.iter().map(|(_, name, _)| *name).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), roles.len());
        assert!(roles.iter().all(|(_, _, what)| what.ends_with('.')));
    }

    #[test]
    fn every_bundled_theme_parses() {
        for name in names() {
            assert!(bundled(name).is_some(), "{name}");
        }
        assert!(bundled(DEFAULT).is_some());
        assert!(bundled(CUSTOM).is_none());
    }

    #[test]
    fn only_the_light_themes_are_light() {
        for name in names() {
            assert_eq!(bundled(name).unwrap().is_light(), LIGHT.contains(&name), "{name}");
        }
    }

    /// The contrast rules that `docs/themes.md` lists.
    #[test]
    fn bundled_schemes_pass_the_contrast_rules() {
        for name in names() {
            let s = bundled(name).unwrap();
            let fail = |what: &str| format!("{name}: {what}");
            let bg = luminance(s.color_bg);
            if s.is_light() {
                assert!(luminance(s.color_open) >= 0.75, "{}", fail("open is too dark for a light scheme"));
                assert!(luminance(s.color_block) <= 0.15, "{}", fail("block is too light for a light scheme"));
            } else {
                assert!(bg <= 0.006, "{}", fail("background is neither dark nor light"));
                assert!(luminance(s.color_block) <= 0.02, "{}", fail("block is too light for a dark scheme"));
                assert!(contrast(s.color_block, s.color_bg) >= 1.2, "{}", fail("block/background"));
            }
            for (a, b, min, what) in [
                (s.color_open, s.color_block, 4.5, "open/block"),
                (s.color_open, s.color_bg, 1.2, "open/background"),
                (s.color_perimeter, s.color_bg, 3.0, "perimeter/background"),
                (s.color_traversed, s.color_block, 1.5, "traversed/block"),
                (s.color_traversed, s.color_open, 1.5, "traversed/open"),
                (s.color_visiting, s.color_open, 1.8, "visiting/open"),
                (s.color_visiting, s.color_block, 3.0, "visiting/block"),
                (s.color_visiting_peak, s.color_open, 3.0, "peak/open"),
                (s.color_visiting_peak, s.color_traversed, 2.0, "peak/traversed"),
                (s.color_visiting_peak, s.color_visiting, 1.6, "peak/visiting"),
                (s.color_path, s.color_open, 2.0, "path/open"),
                (s.color_path, s.color_traversed, 2.0, "path/traversed"),
                (s.color_source, s.color_open, 1.4, "source/open"),
                (s.color_destination, s.color_open, 1.4, "destination/open"),
                (s.color_mud, s.color_open, 1.25, "mud/open"),
                (s.color_water, s.color_open, 1.25, "water/open"),
                (s.color_mud, s.color_block, 3.0, "mud/block"),
                (s.color_water, s.color_block, 3.0, "water/block"),
                (s.color_heat_low, s.color_block, 2.5, "heat low/block"),
                (s.color_heat_high, s.color_heat_low, 3.0, "heat high/heat low"),
            ] {
                let ratio = contrast(a, b);
                assert!(ratio >= min, "{}", fail(&format!("{what} is {ratio:.2}, below {min}")));
            }
            for (a, b, min, what) in [
                (s.color_visiting_peak, s.color_visiting, 0.15, "peak~visiting"),
                (s.color_visiting, s.color_open, 0.1, "visiting~open"),
                (s.color_visiting, s.color_path, 0.1, "visiting~path"),
                (s.color_visiting, s.color_source, 0.1, "visiting~source"),
                (s.color_visiting, s.color_destination, 0.1, "visiting~destination"),
                (s.color_visiting_peak, s.color_path, 0.15, "peak~path"),
                (s.color_source, s.color_destination, 0.15, "source~destination"),
                (s.color_mud, s.color_open, 0.1, "mud~open"),
                (s.color_water, s.color_open, 0.1, "water~open"),
                (s.color_mud, s.color_water, 0.15, "mud~water"),
            ] {
                let distance = apart(a, b);
                assert!(distance >= min, "{}", fail(&format!("{what} is {distance:.3}, below {min}")));
            }
            for (a, b, min, distance, what) in [
                (s.color_visiting_peak, s.color_block, 2.0, 0.25, "peak/block"),
                (s.color_visiting_peak, s.color_source, 1.5, 0.2, "peak/source"),
                (s.color_visiting_peak, s.color_destination, 1.5, 0.2, "peak/destination"),
            ] {
                assert!(contrast(a, b) >= min || apart(a, b) >= distance, "{}", fail(what));
            }
        }
    }
}
