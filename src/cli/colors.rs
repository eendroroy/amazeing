use crate::maze::Rank;
use crate::render::helper::gradient;
use macroquad::color::Color;
use serde::Deserialize;
use std::fs;
use std::path::Path;

fn lighten(color: Color, amount: f32) -> Color {
    Color::new(
        color.r + (1.0 - color.r) * amount,
        color.g + (1.0 - color.g) * amount,
        color.b + (1.0 - color.b) * amount,
        color.a,
    )
}

/// A resolved color palette used by the UI when rendering a maze.
#[derive(Debug, Clone)]
pub struct Colors {
    pub(crate) color_bg: Color,
    pub(crate) color_block: Color,
    pub(crate) color_open: Color,
    pub(crate) color_visiting: Color,
    pub(crate) color_visiting_gradient: Vec<Color>,
    pub(crate) color_path: Color,
    /// Highlight for the shortest route when alternative paths are shown.
    pub(crate) color_best_path: Color,
    pub(crate) color_source: Color,
    pub(crate) color_destination: Color,
    pub(crate) color_traversed: Color,
    pub(crate) color_perimeter: Color,
}

impl Colors {
    /// Default Twilight Aurora palette with `steps` gradient shades for the visiting animation.
    pub fn new(steps: usize) -> Self {
        Self {
            color_bg: Color::from_hex(0x070a0d),
            color_block: Color::from_hex(0x162128),
            color_open: Color::from_hex(0x547083),
            color_visiting: Color::from_hex(0xdd9aa5),
            color_visiting_gradient: gradient(Color::from_hex(0xfff8cc), Color::from_hex(0xdd9aa5), steps),
            color_path: Color::from_hex(0xbd8e6c),
            color_best_path: lighten(Color::from_hex(0xbd8e6c), 0.55),
            color_source: Color::from_hex(0x9b954b),
            color_destination: Color::from_hex(0x4d9f99),
            color_traversed: Color::from_hex(0x283946),
            color_perimeter: Color::from_hex(0x53838a),
        }
    }

    /// Build a palette from a user-supplied `ColorScheme` TOML with `steps` gradient shades.
    pub fn from(scheme: ColorScheme, steps: usize) -> Self {
        Self {
            color_bg: Color::from_hex(scheme.color_bg),
            color_block: Color::from_hex(scheme.color_block),
            color_open: Color::from_hex(scheme.color_open),
            color_visiting: Color::from_hex(scheme.color_visiting),
            color_visiting_gradient: gradient(
                Color::from_hex(scheme.color_visiting_peak),
                Color::from_hex(scheme.color_visiting),
                steps,
            ),
            color_path: Color::from_hex(scheme.color_path),
            color_best_path: lighten(Color::from_hex(scheme.color_path), 0.55),
            color_source: Color::from_hex(scheme.color_source),
            color_destination: Color::from_hex(scheme.color_destination),
            color_traversed: Color::from_hex(scheme.color_traversed),
            color_perimeter: Color::from_hex(scheme.color_perimeter),
        }
    }

    /// Returns the gradient color corresponding to the given rank value.
    pub fn shed_color(&self, rank: &Rank) -> &Color {
        self.color_visiting_gradient
            .get((Rank::MAX - rank) as usize)
            .unwrap_or(&self.color_visiting)
    }
}

/// Deserialised representation of an `assets/scheme/*.toml` color-scheme file.
#[derive(Debug, Clone, Deserialize)]
pub(crate) struct ColorScheme {
    pub(crate) color_bg: u32,
    pub(crate) color_block: u32,
    pub(crate) color_open: u32,
    pub(crate) color_visiting: u32,
    pub(crate) color_path: u32,
    pub(crate) color_visiting_peak: u32,
    pub(crate) color_source: u32,
    pub(crate) color_destination: u32,
    pub(crate) color_traversed: u32,
    pub(crate) color_perimeter: u32,
}

impl ColorScheme {
    /// Load a `ColorScheme` from a TOML file.
    pub(crate) fn load(path: &Path) -> Result<Self, String> {
        let content = fs::read_to_string(path)
            .map_err(|e| format!("could not read color scheme file '{}': {e}", path.display()))?;
        toml::from_str(&content).map_err(|e| format!("invalid color scheme file '{}': {e}", path.display()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::path::PathBuf;

    const EXAMPLE_SCHEMES: [&str; 9] = [
        "twilight-aurora",
        "ocean-night",
        "ember-night",
        "violet-night",
        "forest-night",
        "parchment",
        "mist-blue",
        "rose-day",
        "sage-day",
    ];

    fn example_scheme(name: &str) -> ColorScheme {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("assets/scheme")
            .join(format!("{name}.toml"));
        ColorScheme::load(&path).unwrap()
    }

    fn luminance(rgb: u32) -> f64 {
        let channel = |shift| {
            let value = ((rgb >> shift) & 0xff_u32) as f64 / 255.0;
            if value <= 0.04045 {
                value / 12.92
            } else {
                ((value + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * channel(16) + 0.7152 * channel(8) + 0.0722 * channel(0)
    }

    fn contrast(a: u32, b: u32) -> f64 {
        let a = luminance(a);
        let b = luminance(b);
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn bundled_schemes_have_readable_semantic_colors() {
        for name in EXAMPLE_SCHEMES {
            let scheme = example_scheme(name);
            for value in [
                scheme.color_bg,
                scheme.color_block,
                scheme.color_open,
                scheme.color_visiting,
                scheme.color_visiting_peak,
                scheme.color_path,
                scheme.color_source,
                scheme.color_destination,
                scheme.color_traversed,
                scheme.color_perimeter,
            ] {
                assert!(value <= 0xffffff, "{name}: color exceeds 24-bit RGB");
            }
            for (a, b, min) in [
                (scheme.color_block, scheme.color_bg, 1.2),
                (scheme.color_traversed, scheme.color_block, 1.3),
                (scheme.color_open, scheme.color_block, 3.0),
                (scheme.color_path, scheme.color_open, 1.5),
                (scheme.color_path, scheme.color_traversed, 1.5),
                (scheme.color_visiting, scheme.color_open, 2.0),
                (scheme.color_visiting, scheme.color_block, 3.0),
                (scheme.color_visiting_peak, scheme.color_open, 4.0),
                (scheme.color_visiting_peak, scheme.color_block, 10.0),
            ] {
                assert!(contrast(a, b) >= min, "{name}: contrast of {a:06x}/{b:06x} is below {min}");
            }
            assert!(luminance(scheme.color_bg) <= 0.005, "{name}: background is not sufficiently dark");
            assert!(luminance(scheme.color_block) <= 0.02, "{name}: block is not sufficiently dark");
            assert!(luminance(scheme.color_traversed) <= 0.05, "{name}: traversed is not sufficiently dark");
            let ordered = [
                scheme.color_bg,
                scheme.color_block,
                scheme.color_traversed,
                scheme.color_open,
                scheme.color_visiting,
            ];
            for pair in ordered.windows(2) {
                assert!(
                    luminance(pair[0]) < luminance(pair[1]),
                    "{name}: luminance order violated for {:06x}/{:06x}",
                    pair[0],
                    pair[1]
                );
            }
            for other in [
                scheme.color_bg,
                scheme.color_block,
                scheme.color_open,
                scheme.color_visiting,
                scheme.color_path,
                scheme.color_source,
                scheme.color_destination,
                scheme.color_traversed,
                scheme.color_perimeter,
            ] {
                assert!(
                    luminance(scheme.color_visiting_peak) > luminance(other)
                        && contrast(scheme.color_visiting_peak, other) >= 2.0,
                    "{name}: visiting peak {:06x} has contrast {:.2} against {other:06x}, expected at least 2.0 and greater luminance",
                    scheme.color_visiting_peak,
                    contrast(scheme.color_visiting_peak, other)
                );
            }
            assert_ne!(scheme.color_source, scheme.color_destination, "{name}: endpoints must differ");
        }
    }

    #[test]
    fn default_has_strong_frontier_contrast() {
        let scheme = example_scheme("twilight-aurora");
        assert!(contrast(scheme.color_visiting, scheme.color_open) >= 2.25);
        assert!(contrast(scheme.color_visiting_peak, scheme.color_visiting) >= 2.1);
        assert!(contrast(scheme.color_visiting_peak, scheme.color_open) >= 4.5);
    }

    #[test]
    fn default_matches_twilight_aurora_scheme() {
        for steps in [1, 8, 64] {
            let default = Colors::new(steps);
            let scheme = Colors::from(example_scheme("twilight-aurora"), steps);
            assert_eq!(default.color_bg, scheme.color_bg);
            assert_eq!(default.color_block, scheme.color_block);
            assert_eq!(default.color_open, scheme.color_open);
            assert_eq!(default.color_visiting, scheme.color_visiting);
            assert_eq!(default.color_visiting_gradient, scheme.color_visiting_gradient);
            assert_eq!(default.color_path, scheme.color_path);
            assert_eq!(default.color_source, scheme.color_source);
            assert_eq!(default.color_destination, scheme.color_destination);
            assert_eq!(default.color_traversed, scheme.color_traversed);
            assert_eq!(default.color_perimeter, scheme.color_perimeter);
        }
    }

    #[test]
    fn unusable_color_scheme_files_are_reported() {
        let missing = std::env::temp_dir().join("amazeing_no_such_scheme.toml");
        assert!(
            ColorScheme::load(&missing)
                .unwrap_err()
                .contains("could not read color scheme file")
        );
        let incomplete = std::env::temp_dir().join(format!("amazeing_bad_scheme_{}.toml", std::process::id()));
        std::fs::write(&incomplete, "color_bg = 0x000000").unwrap();
        assert!(
            ColorScheme::load(&incomplete)
                .unwrap_err()
                .contains("invalid color scheme file")
        );
        std::fs::remove_file(incomplete).unwrap();
    }

    #[test]
    fn colors_new_and_shed_color_work() {
        let colors = Colors::new(4);
        assert_eq!(colors.color_visiting_gradient.len(), 4);

        let c = colors.shed_color(&Rank::MAX);
        assert_eq!(c.r, colors.color_visiting_gradient[0].r);

        let fallback = colors.shed_color(&(Rank::MAX - 9999));
        assert_eq!(fallback.r, colors.color_visiting.r);
    }

    #[test]
    fn color_scheme_from_file_and_palette_from_scheme_work() {
        let path = std::env::temp_dir().join(format!(
            "amazeing_scheme_{}.toml",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));

        let mut f = std::fs::File::create(&path).unwrap();
        writeln!(f, "color_bg=0x000000").unwrap();
        writeln!(f, "color_block=0x111111").unwrap();
        writeln!(f, "color_open=0x222222").unwrap();
        writeln!(f, "color_visiting=0x333333").unwrap();
        writeln!(f, "color_path=0x444444").unwrap();
        writeln!(f, "color_visiting_peak=0x555555").unwrap();
        writeln!(f, "color_source=0x666666").unwrap();
        writeln!(f, "color_destination=0x777777").unwrap();
        writeln!(f, "color_traversed=0x888888").unwrap();
        writeln!(f, "color_perimeter=0x999999").unwrap();

        let scheme = ColorScheme::load(&path).unwrap();
        let colors = Colors::from(scheme, 3);
        assert_eq!(colors.color_visiting_gradient.len(), 3);

        let _ = std::fs::remove_file(path);
    }
}
