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
const BUNDLED: [(&str, &str); 21] = bundled!(
    "twilight-aurora",
    "ocean-night",
    "ember-night",
    "parchment-night",
    "fjord",
    "safe-night",
    "grayscale",
    "red-biased",
    "green-biased",
    "blue-biased",
    "yellow-biased",
    "cyan-biased",
    "purple-biased",
    "pink-biased",
    "high-contrast",
    "contrast-ember",
    "contrast-neon",
    "ink-night",
    "slate-ink",
    "paper-day",
    "linen-day"
);

pub(super) fn names() -> impl Iterator<Item = &'static str> {
    BUNDLED.iter().map(|(name, _)| *name)
}

/// The group a theme sits in: `custom` its own, a built-in one its category.
pub(super) fn category(name: &str) -> Option<Category> {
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
pub(super) fn roles(scheme: &ColorScheme) -> [(u32, &'static str, &'static str); 21] {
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
        (scheme.color_mouse_coat, text::colour_mouse_coat(), text::colour_mouse_coat_about()),
        (scheme.color_mouse_accent, text::colour_mouse_accent(), text::colour_mouse_accent_about()),
        (scheme.color_mouse_tail, text::colour_mouse_tail(), text::colour_mouse_tail_about()),
    ]
}

/// The contrast rules `docs/reference/themes.md` lists, as measurements that tests assert and the theme report prints.
#[cfg(test)]
pub(super) mod rules {
    use crate::cli::{ColorScheme, apart, chroma, contrast, luminance, oklab};
    use std::collections::BTreeMap;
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

    /// The hand-editable rules in `assets/rule/theme.toml`, which `cargo colours`
    /// (`tools/xtask/src/bin/theme-colours.rs`) reads too.
    /// Pairs are keyed `"a/b"` (contrast ratio) or `"a~b"` (OKLab distance).
    #[derive(serde::Deserialize)]
    struct Rules {
        roles: Vec<String>,
        large: Vec<String>,
        dark: Dark,
        light: Light,
        open_block_ratio_max: f64,
        chroma: Chroma,
        ratio: BTreeMap<String, f64>,
        apart: BTreeMap<String, f64>,
        either: BTreeMap<String, (f64, f64)>,
    }
    #[derive(serde::Deserialize)]
    struct Dark {
        bg_max: f64,
        block_max: f64,
        block_bg_ratio_min: f64,
        large_lightness_max: f64,
    }
    #[derive(serde::Deserialize)]
    struct Light {
        open_min: f64,
        block_max: f64,
        large_lightness_min: f64,
    }
    #[derive(serde::Deserialize)]
    struct Chroma {
        large_max: f64,
        marks_max: f64,
    }

    fn rules() -> Rules {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/rule/theme.toml");
        toml::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap()
    }

    /// The rules `assets/rule/theme-input.toml` lets the theme `name` off.
    fn waived(name: &str) -> Vec<String> {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/rule/theme-input.toml");
        let inputs: toml::Table = toml::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        let list = inputs.get(name).and_then(|input| input.get("waive")).cloned();
        list.map_or_else(Vec::new, |list| list.try_into().unwrap())
    }

    /// Every maze colour rule of `assets/rule/theme.toml` that holds for the theme `name`, measured on `s`.
    pub(in crate::gui) fn maze_checks(name: &str, s: &ColorScheme) -> Vec<Check> {
        let mut r = rules();
        for rule in waived(name) {
            let known = r.ratio.remove(&rule).or(r.apart.remove(&rule));
            assert!(known.is_some(), "{name} waives {rule}, which is no rule");
        }
        let colours = s.keyed();
        let mut keys: Vec<&str> = colours.iter().map(|(key, _)| *key).collect();
        let mut roles: Vec<&str> = r.roles.iter().map(String::as_str).collect();
        keys.sort_unstable();
        roles.sort_unstable();
        assert_eq!(keys, roles, "`roles` in assets/rule/theme.toml lists every colour once");
        let c = |key: &str| {
            colours
                .iter()
                .find(|(k, _)| *k == key)
                .map_or_else(|| panic!("no colour {key}"), |(_, c)| *c)
        };
        let pair = |key: &str, sep: char| {
            let (a, b) = key.split_once(sep).unwrap_or_else(|| panic!("{key}: not a{sep}b"));
            (c(a), c(b))
        };
        let mut checks = Vec::new();
        if s.is_light() {
            checks.push(Check::min("open luminance (light)", luminance(s.color_open), r.light.open_min));
            checks.push(Check::max("block luminance (light)", luminance(s.color_block), r.light.block_max));
        } else {
            checks.push(Check::max("background luminance (dark)", luminance(s.color_bg), r.dark.bg_max));
            checks.push(Check::max("block luminance (dark)", luminance(s.color_block), r.dark.block_max));
            let ratio = contrast(s.color_block, s.color_bg);
            checks.push(Check::min("block/bg", ratio, r.dark.block_bg_ratio_min));
        }
        for (key, &min) in &r.ratio {
            let (a, b) = pair(key, '/');
            checks.push(Check::min(key, contrast(a, b), min));
        }
        let ceiling = contrast(s.color_open, s.color_block);
        checks.push(Check::max("open/block ceiling", ceiling, r.open_block_ratio_max));
        for (key, &min) in &r.apart {
            let (a, b) = pair(key, '~');
            checks.push(Check::min(key, apart(a, b), min));
        }
        for (key, &(min, distance)) in &r.either {
            let (a, b) = pair(key, '/');
            checks.push(Check::either(key, a, b, min, distance));
        }
        // Large areas only: small marks may be brighter, which keeps a search bright against the passages.
        let lightness = r.large.iter().map(|key| (oklab(c(key))[0], key.as_str()));
        if s.is_light() {
            let (darkest, what) = lightness.fold((f64::MAX, ""), |m, x| if x.0 < m.0 { x } else { m });
            let what = format!("{what} lightness (darkest large area)");
            checks.push(Check::min(&what, darkest, r.light.large_lightness_min));
        } else {
            let (lightest, what) = lightness.fold((f64::MIN, ""), |m, x| if x.0 > m.0 { x } else { m });
            let what = format!("{what} lightness (lightest large area)");
            checks.push(Check::max(&what, lightest, r.dark.large_lightness_max));
        }
        for (key, colour) in colours {
            let most = if r.large.iter().any(|k| k == key) {
                r.chroma.large_max
            } else {
                r.chroma.marks_max
            };
            checks.push(Check::max(&format!("{key} chroma"), chroma(colour), most));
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
    fn every_bundled_theme_has_an_input_with_its_category() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/rule/theme-input.toml");
        let inputs: toml::Table = toml::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        for (name, scheme) in all() {
            let category = inputs
                .get(*name)
                .and_then(|input| input.get("category"))
                .and_then(toml::Value::as_str);
            assert_eq!(category, Some(scheme.category().key()), "{name}");
        }
        assert_eq!(inputs.len(), all().len(), "no input without its theme");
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

    /// The contrast rules that `docs/reference/themes.md` lists, over every shipped scheme file.
    #[test]
    fn bundled_schemes_pass_the_contrast_rules() {
        for (name, scheme) in rules::every_scheme_file() {
            for check in rules::maze_checks(&name, &scheme) {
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
            let checks: Vec<_> = rules::maze_checks(&name, &scheme)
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
