//! The colour schemes built into the interface.

use super::text;
use crate::cli::ColorScheme;

/// Name used for the scheme passed with `--colors`.
pub(super) const CUSTOM: &str = "custom";
pub(super) const DEFAULT: &str = "twilight-aurora";

macro_rules! bundled {
    ($($name:literal),*) => {
        [$(($name, include_str!(concat!("../../assets/theme/", $name, ".toml")))),*]
    };
}

pub(crate) use crate::cli::Category;

/// In the order the theme menu lists them, grouped by category.
const BUNDLED: [(&str, &str); 30] = bundled!(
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
    "grayscale",
    "red-biased",
    "green-biased",
    "blue-biased",
    "yellow-biased",
    "orange-biased",
    "cyan-biased",
    "purple-biased",
    "pink-biased",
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

pub(super) fn names() -> impl Iterator<Item = &'static str> {
    BUNDLED.iter().map(|(name, _)| *name)
}

/// The group a theme sits in: `custom` its own, a built-in one its category.
pub(crate) fn category(name: &str) -> Option<Category> {
    if name == CUSTOM {
        return Some(Category::Custom);
    }
    all().iter().find(|(id, _)| *id == name).map(|(_, scheme)| scheme.category())
}

/// Every built-in theme with its colours, read once.
pub(crate) fn all() -> &'static [(&'static str, ColorScheme)] {
    static ALL: std::sync::OnceLock<Vec<(&'static str, ColorScheme)>> = std::sync::OnceLock::new();
    ALL.get_or_init(|| names().filter_map(|name| Some((name, bundled(name)?))).collect())
}

pub(super) fn bundled(name: &str) -> Option<ColorScheme> {
    let (_, text) = BUNDLED.iter().find(|(bundled, _)| *bundled == name)?;
    Some(toml::from_str(text).expect("bundled schemes are valid"))
}

/// Every colour of `scheme`, with its name and what it paints, in the order the colours window lists them.
pub(super) fn roles(scheme: &ColorScheme) -> [(u32, &'static str, &'static str); 18] {
    [
        (scheme.color_bg, text::colour_background(), text::colour_background_about()),
        (scheme.color_open, text::colour_open(), text::colour_open_about()),
        (scheme.color_block, text::colour_wall(), text::colour_wall_about()),
        (scheme.color_perimeter, text::colour_perimeter(), text::colour_perimeter_about()),
        (scheme.color_source, text::colour_start(), text::colour_start_about()),
        (scheme.color_destination, text::colour_goal(), text::colour_goal_about()),
        (scheme.color_visiting_peak, text::colour_newest(), text::colour_newest_about()),
        (scheme.color_visiting, text::colour_visiting(), text::colour_visiting_about()),
        (scheme.color_traversed, text::colour_traversed(), text::colour_traversed_about()),
        (scheme.color_path, text::colour_route(), text::colour_route_about()),
        (scheme.color_heat_low, text::colour_heat_low(), text::colour_heat_low_about()),
        (scheme.color_heat_high, text::colour_heat_high(), text::colour_heat_high_about()),
        (scheme.color_mud, text::colour_mud(), text::colour_mud_about()),
        (scheme.color_water, text::colour_water(), text::colour_water_about()),
        (scheme.color_snake_head, text::colour_snake_head(), text::colour_snake_head_about()),
        (scheme.color_snake_body, text::colour_snake_body(), text::colour_snake_body_about()),
        (scheme.color_snake_tail, text::colour_snake_tail(), text::colour_snake_tail_about()),
        (scheme.color_food, text::colour_food(), text::colour_food_about()),
    ]
}

/// The contrast rules `docs/themes.md` lists, as measurements that tests assert and the theme report prints.
#[cfg(test)]
pub(super) mod rules {
    use crate::cli::{ColorScheme, apart, chroma, contrast, luminance, oklab};
    use std::fmt;

    /// One measured rule: what was measured, its value, the bound, and whether it passes.
    pub(in crate::gui) struct Check {
        pub(in crate::gui) what: String,
        pub(in crate::gui) value: f64,
        pub(in crate::gui) bound: String,
        pub(in crate::gui) pass: bool,
    }

    impl Check {
        pub(in crate::gui) fn min(what: &str, value: f64, min: f64) -> Self {
            Self {
                what: what.into(),
                value,
                bound: format!(">= {min}"),
                pass: value >= min,
            }
        }
        pub(in crate::gui) fn max(what: &str, value: f64, max: f64) -> Self {
            Self {
                what: what.into(),
                value,
                bound: format!("<= {max}"),
                pass: value <= max,
            }
        }
        /// A ratio of at least `min`, or failing that, colours at least `distance` apart in OKLab.
        fn either(what: &str, a: u32, b: u32, min: f64, distance: f64) -> Self {
            let (ratio, apart) = (contrast(a, b), apart(a, b));
            Self {
                what: what.into(),
                value: ratio,
                bound: format!(">= {min} or {distance} apart (is {apart:.3})"),
                pass: ratio >= min || apart >= distance,
            }
        }
    }

    impl fmt::Display for Check {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "{} is {:.3}, wants {}", self.what, self.value, self.bound)
        }
    }

    /// Every scheme file shipped, each a built-in theme.
    pub(in crate::gui) fn every_scheme_file() -> Vec<(String, ColorScheme)> {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/theme");
        let mut files: Vec<_> = std::fs::read_dir(&dir).unwrap().map(|entry| entry.unwrap().path()).collect();
        files.retain(|path| path.extension().is_some_and(|ext| ext == "toml"));
        files.sort();
        files
            .into_iter()
            .map(|path| (path.file_stem().unwrap().to_string_lossy().into_owned(), ColorScheme::load(&path).unwrap()))
            .collect()
    }

    /// Every maze colour rule, measured on `s`.
    pub(in crate::gui) fn maze_checks(s: &ColorScheme) -> Vec<Check> {
        let mut checks = Vec::new();
        let bg = luminance(s.color_bg);
        if s.is_light() {
            checks.push(Check::min("open luminance (light)", luminance(s.color_open), 0.75));
            checks.push(Check::max("block luminance (light)", luminance(s.color_block), 0.15));
        } else {
            checks.push(Check::max("background luminance (dark)", bg, 0.006));
            checks.push(Check::max("block luminance (dark)", luminance(s.color_block), 0.02));
            checks.push(Check::min("block/background", contrast(s.color_block, s.color_bg), 1.2));
        }
        for (a, b, min, what) in [
            (s.color_open, s.color_block, 5.5, "open/block"),
            (s.color_open, s.color_bg, 1.2, "open/background"),
            (s.color_perimeter, s.color_bg, 3.0, "perimeter/background"),
            (s.color_traversed, s.color_block, 1.5, "traversed/block"),
            (s.color_traversed, s.color_open, 1.5, "traversed/open"),
            (s.color_visiting, s.color_open, 1.8, "visiting/open"),
            (s.color_visiting, s.color_block, 3.0, "visiting/block"),
            (s.color_visiting_peak, s.color_open, 3.0, "peak/open"),
            (s.color_visiting_peak, s.color_traversed, 2.0, "peak/traversed"),
            (s.color_visiting_peak, s.color_visiting, 1.6, "peak/visiting"),
            (s.color_path, s.color_traversed, 2.0, "path/traversed"),
            (s.color_mud, s.color_open, 1.25, "mud/open"),
            (s.color_water, s.color_open, 1.25, "water/open"),
            (s.color_mud, s.color_block, 3.0, "mud/block"),
            (s.color_water, s.color_block, 3.0, "water/block"),
            (s.color_heat_low, s.color_block, 2.5, "heat low/block"),
            (s.color_heat_high, s.color_heat_low, 3.0, "heat high/heat low"),
        ] {
            checks.push(Check::min(what, contrast(a, b), min));
        }
        checks.push(Check::max("open/block ceiling", contrast(s.color_open, s.color_block), 15.0));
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
            checks.push(Check::min(what, apart(a, b), min));
        }
        for (a, b, min, distance, what) in [
            (s.color_path, s.color_open, 2.5, 0.2, "path/open"),
            (s.color_source, s.color_open, 2.0, 0.2, "source/open"),
            (s.color_destination, s.color_open, 2.0, 0.2, "destination/open"),
            (s.color_visiting_peak, s.color_block, 2.0, 0.25, "peak/block"),
            (s.color_visiting_peak, s.color_source, 1.5, 0.2, "peak/source"),
            (s.color_visiting_peak, s.color_destination, 1.5, 0.2, "peak/destination"),
        ] {
            checks.push(Check::either(what, a, b, min, distance));
        }
        // Large areas only: small marks may be brighter, which keeps a search bright against the passages.
        let large = [
            (s.color_bg, "background"),
            (s.color_open, "open"),
            (s.color_block, "block"),
            (s.color_traversed, "traversed"),
            (s.color_perimeter, "perimeter"),
        ];
        let lightness = large.iter().map(|(c, what)| (oklab(*c)[0], *what));
        if s.is_light() {
            let (darkest, what) = lightness.fold((f64::MAX, ""), |m, x| if x.0 < m.0 { x } else { m });
            checks.push(Check::min(&format!("{what} lightness (darkest large area)"), darkest, 0.20));
        } else {
            let (lightest, what) = lightness.fold((f64::MIN, ""), |m, x| if x.0 > m.0 { x } else { m });
            checks.push(Check::max(&format!("{what} lightness (lightest large area)"), lightest, 0.90));
        }
        for (c, what) in large {
            checks.push(Check::max(&format!("{what} chroma"), chroma(c), 0.12));
        }
        // The snake and its food, apart from each other, the passages and the path they walk.
        for (c, what) in [
            (s.color_snake_head, "snake head"),
            (s.color_snake_body, "snake body"),
            (s.color_snake_tail, "snake tail"),
            (s.color_food, "food"),
        ] {
            checks.push(Check::either(&format!("{what}/open"), c, s.color_open, 2.0, 0.2));
            checks.push(Check::min(&format!("{what}/block"), contrast(c, s.color_block), 2.0));
            checks.push(Check::min(&format!("{what}~path"), apart(c, s.color_path), 0.1));
        }
        for (a, b, what) in [
            (s.color_snake_head, s.color_snake_body, "snake head~snake body"),
            (s.color_food, s.color_snake_head, "food~snake head"),
            (s.color_food, s.color_snake_body, "food~snake body"),
            (s.color_snake_head, s.color_snake_tail, "snake head~snake tail"),
            (s.color_food, s.color_snake_tail, "food~snake tail"),
        ] {
            checks.push(Check::min(what, apart(a, b), 0.1));
        }
        for (c, what) in [
            (s.color_snake_head, "snake head"),
            (s.color_snake_body, "snake body"),
            (s.color_snake_tail, "snake tail"),
            (s.color_food, "food"),
            (s.color_path, "path"),
            (s.color_source, "source"),
            (s.color_destination, "destination"),
            (s.color_visiting, "visiting"),
            (s.color_visiting_peak, "peak"),
            (s.color_mud, "mud"),
            (s.color_water, "water"),
            (s.color_heat_low, "heat low"),
            (s.color_heat_high, "heat high"),
        ] {
            checks.push(Check::max(&format!("{what} chroma"), chroma(c), 0.20));
        }
        checks
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
            let light = category(name) == Some(Category::Light);
            assert_eq!(bundled(name).unwrap().is_light(), light, "{name}");
        }
    }

    #[test]
    fn every_bundled_file_is_in_metadata_and_colors_sections() {
        for (id, text) in BUNDLED {
            let table: toml::Table = toml::from_str(text).unwrap();
            let keys: Vec<_> = table.keys().map(String::as_str).collect();
            assert_eq!(keys, ["colors", "metadata"], "{id}");
            assert!(table["colors"].as_table().unwrap().keys().all(|key| key.starts_with("color_")), "{id}");
        }
    }

    #[test]
    fn every_bundled_file_names_itself_and_its_category() {
        for (id, scheme) in all() {
            assert_eq!(scheme.name.as_deref(), Some(id.replace('-', "_").as_str()), "{id}");
            assert!(scheme.category.is_some(), "{id} names no category");
        }
        let mut keys: Vec<_> = all().iter().map(|(_, scheme)| scheme.name_key()).collect();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), BUNDLED.len());
    }

    #[test]
    fn the_categories_come_in_menu_order_and_custom_is_its_own() {
        let order: Vec<_> = all().iter().map(|(_, scheme)| scheme.category()).collect();
        let mut seen = vec![order[0]];
        for pair in order.windows(2) {
            if pair[0] != pair[1] {
                assert!(!seen.contains(&pair[1]), "{:?} shows up twice", pair[1]);
                seen.push(pair[1]);
            }
        }
        let rank = |category| Category::ALL.iter().position(|c| *c == category);
        assert!(seen.windows(2).all(|pair| rank(pair[0]) < rank(pair[1])));
        assert!(!seen.contains(&Category::Custom));
        assert_eq!(category(CUSTOM), Some(Category::Custom));
        assert_eq!(category("nope"), None);
    }

    /// The contrast rules that `docs/themes.md` lists, over every shipped scheme file.
    #[test]
    fn bundled_schemes_pass_the_contrast_rules() {
        for (name, scheme) in rules::every_scheme_file() {
            for check in rules::maze_checks(&scheme) {
                assert!(check.pass, "{name}: {check}");
            }
        }
    }

    /// Prints every measured rule for every scheme file, failures marked. Run it while making a theme:
    /// `cargo test -q theme_report -- --ignored --nocapture`.
    #[test]
    #[ignore = "a report, not a check"]
    fn theme_report() {
        for (name, scheme) in rules::every_scheme_file() {
            let checks: Vec<_> = rules::maze_checks(&scheme)
                .into_iter()
                .chain(super::super::look::palette_checks(&scheme))
                .collect();
            let failed = checks.iter().filter(|check| !check.pass).count();
            println!("{name}: {failed} failing");
            for check in &checks {
                println!("  {} {check}", if check.pass { " " } else { "x" });
            }
        }
    }
}
