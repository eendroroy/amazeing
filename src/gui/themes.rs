//! The colour schemes built into the interface.

use crate::cli::ColorScheme;

/// Name used for the scheme passed with `--colors`.
pub(super) const CUSTOM: &str = "custom";
pub(super) const DEFAULT: &str = "twilight-aurora";
/// The first light theme in [`BUNDLED`]; the theme menu draws a line above it.
pub(super) const FIRST_LIGHT: &str = "parchment";

macro_rules! bundled {
    ($($name:literal),*) => {
        [$(($name, include_str!(concat!("../../assets/scheme/", $name, ".toml")))),*]
    };
}

/// Dark themes first, then light ones, as the theme menu lists them. `tests/scheme_generator.test.cjs`
/// reads this list too.
const BUNDLED: [(&str, &str); 16] = bundled!(
    "twilight-aurora",
    "ocean-night",
    "ember-night",
    "forest-night",
    "neon-grid",
    "lava",
    "deep-reef",
    "aurora-pop",
    "mono-amber",
    "safe-night",
    "high-contrast",
    "parchment",
    "mist-blue",
    "sage-day",
    "safe-day",
    "ink"
);

pub(super) fn names() -> impl Iterator<Item = &'static str> {
    BUNDLED.iter().map(|(name, _)| *name)
}

pub(super) fn bundled(name: &str) -> Option<ColorScheme> {
    let (_, text) = BUNDLED.iter().find(|(bundled, _)| *bundled == name)?;
    Some(toml::from_str(text).expect("bundled schemes are valid"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::{apart, contrast, luminance};
    use crate::gui::canvas::ENEMY;

    #[test]
    fn every_bundled_theme_parses() {
        for name in names() {
            assert!(bundled(name).is_some(), "{name}");
        }
        assert!(bundled(DEFAULT).is_some());
        assert!(bundled(CUSTOM).is_none());
    }

    #[test]
    fn dark_themes_come_before_light_ones() {
        let light: Vec<bool> = names().map(|name| bundled(name).unwrap().is_light()).collect();
        assert_eq!(light.iter().filter(|&&light| light).count(), 5);
        assert!(light.windows(2).all(|pair| pair[0] <= pair[1]), "{light:?}");
        assert_eq!(names().position(|name| name == FIRST_LIGHT), light.iter().position(|&light| light));
    }

    /// The rules of `paletteError` in `assets/scheme-generator.html`, kept apart from it so that
    /// each checks the other.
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
                (ENEMY, s.color_open, 1.5, 0.2, "chaser/open"),
            ] {
                assert!(contrast(a, b) >= min || apart(a, b) >= distance, "{}", fail(what));
            }
        }
    }
}
