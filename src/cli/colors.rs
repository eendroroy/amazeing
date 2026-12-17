use serde::Deserialize;
use std::fs;
use std::path::Path;

/// Deserialised representation of an `assets/theme/*.toml` color-scheme file.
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
    /// The snake of the Snake tab and its food; schemes may leave them out.
    #[serde(default = "default_snake_head")]
    pub(crate) color_snake_head: u32,
    #[serde(default = "default_snake_body")]
    pub(crate) color_snake_body: u32,
    #[serde(default = "default_snake_tail")]
    pub(crate) color_snake_tail: u32,
    #[serde(default = "default_food")]
    pub(crate) color_food: u32,
}

fn default_snake_head() -> u32 {
    0x3cd895
}

fn default_snake_body() -> u32 {
    0xeaecba
}

fn default_snake_tail() -> u32 {
    0xeb8f13
}

fn default_food() -> u32 {
    0xebaafa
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
            color_bg: 0x010306,
            color_block: 0x101d2a,
            color_open: 0x7e95ad,
            color_visiting: 0xfeabea,
            color_path: 0xffb964,
            color_visiting_peak: 0xffffff,
            color_source: 0x93e195,
            color_destination: 0x146a7b,
            color_traversed: 0x384c62,
            color_perimeter: 0x677d95,
            color_heat_low: 0x725a9c,
            color_heat_high: 0x86e7c7,
            color_mud: 0x9a6425,
            color_water: 0x3e75ac,
            color_snake_head: default_snake_head(),
            color_snake_body: default_snake_body(),
            color_snake_tail: default_snake_tail(),
            color_food: default_food(),
        }
    }
}

/// Relative luminance of a `0xRRGGBB` colour, from 0 (black) to 1 (white), as WCAG defines it.
pub(crate) fn luminance(rgb: u32) -> f64 {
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

/// WCAG contrast ratio between two colours, from 1 (the same) to 21 (black on white).
pub(crate) fn contrast(a: u32, b: u32) -> f64 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// Distance between two colours in OKLab, where 0.1 is a plainly visible difference.
pub(crate) fn apart(a: u32, b: u32) -> f64 {
    let (x, y) = (oklab(a), oklab(b));
    x.iter().zip(y).map(|(x, y)| (x - y).powi(2)).sum::<f64>().sqrt()
}

/// A `0xRRGGBB` colour in OKLab: perceived lightness from 0 to 1, then the green–red and blue–yellow axes.
pub(crate) fn oklab(rgb: u32) -> [f64; 3] {
    let channel = |shift: u32| {
        let value = ((rgb >> shift) & 0xff) as f64 / 255.0;
        if value <= 0.04045 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    };
    let (r, g, b) = (channel(16), channel(8), channel(0));
    let l = (0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b).cbrt();
    let m = (0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b).cbrt();
    let s = (0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b).cbrt();
    [
        0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s,
        1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s,
        0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s,
    ]
}

/// The `0xRRGGBB` colour nearest an OKLab one, each channel clipped to what a screen shows.
pub(crate) fn from_oklab([lightness, a, b]: [f64; 3]) -> u32 {
    let l = (lightness + 0.3963377774 * a + 0.2158037573 * b).powi(3);
    let m = (lightness - 0.1055613458 * a - 0.0638541728 * b).powi(3);
    let s = (lightness - 0.0894841775 * a - 1.291485548 * b).powi(3);
    let encode = |value: f64| {
        let value = value.clamp(0.0, 1.0);
        let gamma = if value <= 0.0031308 {
            12.92 * value
        } else {
            1.055 * value.powf(1.0 / 2.4) - 0.055
        };
        (gamma * 255.0).round() as u32
    };
    let r = encode(4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s);
    let g = encode(-1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s);
    let b = encode(-0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s);
    (r << 16) | (g << 8) | b
}

#[cfg(test)]
/// How colourful a colour is: its OKLCH chroma, 0 for grey, about 0.3 for the most vivid screen colours.
pub(crate) fn chroma(rgb: u32) -> f64 {
    let [_, a, b] = oklab(rgb);
    a.hypot(b)
}

/// A light custom scheme, for tests of how light schemes are drawn apart from the bundled `paper-day` and `linen-day`.
#[cfg(test)]
pub(crate) fn light_example() -> ColorScheme {
    toml::from_str(
        "color_bg = 0xc3bbaa\ncolor_block = 0x3f2611\ncolor_open = 0xf4eee2\ncolor_visiting = 0x66b7b2\n\
         color_visiting_peak = 0x84437f\ncolor_path = 0x59915b\ncolor_source = 0xa5a3e9\n\
         color_destination = 0xefa464\ncolor_traversed = 0xd6be8d\ncolor_perimeter = 0x6a4f39\n",
    )
    .unwrap()
}

impl ColorScheme {
    /// Load a `ColorScheme` from a TOML file.
    pub(crate) fn load(path: &Path) -> Result<Self, String> {
        let content = fs::read_to_string(path)
            .map_err(|e| format!("could not read color scheme file '{}': {e}", path.display()))?;
        toml::from_str(&content).map_err(|e| format!("invalid color scheme file '{}': {e}", path.display()))
    }

    /// Whether the scheme is drawn on a light background, which wants light panels around it.
    pub(crate) fn is_light(&self) -> bool {
        luminance(self.color_bg) >= 0.4
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::path::PathBuf;

    fn example_scheme(name: &str) -> ColorScheme {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("assets/theme")
            .join(format!("{name}.toml"));
        ColorScheme::load(&path).unwrap()
    }

    /// The ten fields every scheme file needs.
    const PLAIN: &str = "color_bg = 0x050608\ncolor_block = 0x162028\ncolor_open = 0x658ea9\n\
        color_visiting = 0xeca6c3\ncolor_visiting_peak = 0xfff9b1\ncolor_path = 0xfcb980\n\
        color_source = 0x66c322\ncolor_destination = 0x1dbfce\ncolor_traversed = 0x2d485c\n\
        color_perimeter = 0x588992\n";

    #[test]
    fn terrain_and_heat_colors_are_optional() {
        let plain: ColorScheme = toml::from_str(PLAIN).unwrap();
        assert_eq!((plain.color_heat_low, plain.color_heat_high), (default_heat_low(), default_heat_high()));
        assert_eq!((plain.color_mud, plain.color_water), (default_mud(), default_water()));
        let own: ColorScheme = toml::from_str(&format!("{PLAIN}color_heat_low = 0x010203\n")).unwrap();
        assert_eq!(own.color_heat_low, 0x010203);
    }

    #[test]
    fn schemes_are_light_by_their_background() {
        assert!(!ColorScheme::default().is_light());
        assert!(light_example().is_light());
        assert!(luminance(0xffffff) > 0.999 && luminance(0x000000) == 0.0);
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
