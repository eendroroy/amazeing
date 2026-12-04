use serde::Deserialize;
use std::fs;
use std::path::Path;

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
    /// Ends of the heatmap gradient; schemes may leave them out.
    #[serde(default = "default_heat_low")]
    pub(crate) color_heat_low: u32,
    #[serde(default = "default_heat_high")]
    pub(crate) color_heat_high: u32,
    #[serde(default = "default_mud")]
    pub(crate) color_mud: u32,
    #[serde(default = "default_water")]
    pub(crate) color_water: u32,
}

fn default_mud() -> u32 {
    0x8a6a3f
}

fn default_water() -> u32 {
    0x2f6fb0
}

fn default_heat_low() -> u32 {
    0x4b2e83
}

fn default_heat_high() -> u32 {
    0x4fd1a5
}

/// Twilight Aurora.
impl Default for ColorScheme {
    fn default() -> Self {
        Self {
            color_bg: 0x070a0d,
            color_block: 0x162128,
            color_open: 0x547083,
            color_visiting: 0xdd9aa5,
            color_path: 0xbd8e6c,
            color_visiting_peak: 0xfff8cc,
            color_source: 0x9b954b,
            color_destination: 0x4d9f99,
            color_traversed: 0x283946,
            color_perimeter: 0x53838a,
            color_heat_low: default_heat_low(),
            color_heat_high: default_heat_high(),
            color_mud: default_mud(),
            color_water: default_water(),
        }
    }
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

    const EXAMPLE_SCHEMES: [&str; 15] = [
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
        "safe-contrast",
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
    fn heat_colors_are_optional() {
        let plain = example_scheme("parchment");
        assert_eq!((plain.color_heat_low, plain.color_heat_high), (default_heat_low(), default_heat_high()));
        let text = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/scheme/parchment.toml"));
        let own: ColorScheme = toml::from_str(&(text.unwrap() + "\ncolor_heat_low = 0x010203\n")).unwrap();
        assert_eq!(own.color_heat_low, 0x010203);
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
        assert_eq!(format!("{:?}", ColorScheme::default()), format!("{:?}", example_scheme("twilight-aurora")));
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
    fn color_scheme_loads_from_file() {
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

        assert_eq!(ColorScheme::load(&path).unwrap().color_perimeter, 0x999999);

        let _ = std::fs::remove_file(path);
    }
}
