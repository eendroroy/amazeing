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

const BUNDLED: [(&str, &str); 15] = bundled!(
    "twilight-aurora",
    "ocean-night",
    "ember-night",
    "violet-night",
    "forest-night",
    "parchment",
    "mist-blue",
    "rose-day",
    "sage-day",
    "neon-grid",
    "lava",
    "deep-reef",
    "aurora-pop",
    "mono-amber",
    "safe-contrast"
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

    #[test]
    fn every_bundled_theme_parses() {
        for name in names() {
            assert!(bundled(name).is_some(), "{name}");
        }
        assert!(bundled(DEFAULT).is_some());
        assert!(bundled(CUSTOM).is_none());
    }
}
