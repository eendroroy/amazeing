use serde::{Deserialize, Deserializer, de::Error as _};
use std::fs;
use std::path::Path;

/// The groups themes sit in, in the order the theme menu shows them. A theme file names its group by key.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Category {
    /// The scheme passed with `--colors`; no file may name it.
    #[serde(skip_deserializing)]
    Custom,
    Night,
    SingleHue,
    HighContrast,
    #[serde(rename = "e_ink")]
    Eink,
    Light,
}

impl Category {
    /// Every group, in the order the theme menu shows them.
    pub(crate) const ALL: [Self; 6] =
        [Self::Custom, Self::Night, Self::SingleHue, Self::HighContrast, Self::Eink, Self::Light];

    /// The group's key, in snake case: its name in theme files, on the command line and in the language files.
    pub(crate) const fn key(self) -> &'static str {
        match self {
            Self::Custom => "custom",
            Self::Night => "night",
            Self::SingleHue => "single_hue",
            Self::HighContrast => "high_contrast",
            Self::Eink => "e_ink",
            Self::Light => "light",
        }
    }
}

/// Deserialised representation of an `assets/theme/*.toml` color-scheme file: `[metadata]` with its name and
/// category, `[colors]` with its colours.
#[derive(Debug, Clone, Deserialize)]
#[serde(remote = "Self")]
pub(crate) struct ColorScheme {
    /// The theme's name key, in snake case, which the language files translate; a file without one takes its file name.
    #[serde(default)]
    pub(crate) name: Option<String>,
    /// The theme's group; a file without one is Night when dark and Light when light.
    #[serde(default)]
    pub(crate) category: Option<Category>,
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
    /// The mouse of the Mouse tab; a scheme that leaves one out takes the snake's.
    #[serde(default)]
    pub(crate) color_mouse_coat: u32,
    #[serde(default)]
    pub(crate) color_mouse_accent: u32,
    #[serde(default)]
    pub(crate) color_mouse_tail: u32,
}

fn default_snake_head() -> u32 {
    0x3cd895
}

fn default_snake_body() -> u32 {
    0xb4f3fe
}

fn default_snake_tail() -> u32 {
    0x0560ba
}

fn default_food() -> u32 {
    0xf6c2c4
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

/// The sections the theme files are written in.
const SECTIONS: [&str; 2] = ["metadata", "colors"];

impl<'de> Deserialize<'de> for ColorScheme {
    /// Reads `[metadata]` (optional, `name` and `category`) and `[colors]` (the `color_*` keys) as one table.
    /// Anything outside them, or a key in the wrong one, is refused.
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let mut file = toml::Table::deserialize(deserializer)?;
        let mut table = toml::Table::new();
        for section in SECTIONS {
            let keys = match file.remove(section) {
                Some(toml::Value::Table(keys)) => keys,
                Some(_) => return Err(D::Error::custom(format!("`{section}` must be a section, `[{section}]`"))),
                None if section == "metadata" => toml::Table::new(),
                None => return Err(D::Error::custom(format!("missing section `[{section}]`"))),
            };
            let belongs = |key: &str| match section {
                "metadata" => matches!(key, "name" | "category"),
                _ => key.starts_with("color_"),
            };
            if let Some(key) = keys.keys().find(|key| !belongs(key)) {
                return Err(D::Error::custom(format!("unknown key `{key}` in `[{section}]`")));
            }
            table.extend(keys);
        }
        if let Some(key) = file.keys().next() {
            return Err(D::Error::custom(format!("`{key}` is outside `[metadata]` and `[colors]`")));
        }
        let [coat, accent, tail] =
            ["color_mouse_coat", "color_mouse_accent", "color_mouse_tail"].map(|key| table.contains_key(key));
        let mut scheme = Self::deserialize(toml::Value::Table(table)).map_err(D::Error::custom)?;
        // The mouse was drawn in the snake's colours before it had its own.
        if !coat {
            scheme.color_mouse_coat = scheme.color_snake_head;
        }
        if !accent {
            scheme.color_mouse_accent = scheme.color_snake_body;
        }
        if !tail {
            scheme.color_mouse_tail = scheme.color_snake_body;
        }
        Ok(scheme)
    }
}

/// Twilight Aurora.
impl Default for ColorScheme {
    fn default() -> Self {
        Self {
            name: Some("twilight_aurora".to_owned()),
            category: Some(Category::Night),
            color_bg: 0x010306,
            color_block: 0x101d2a,
            color_open: 0x7e95ad,
            color_visiting: 0xfcb2fe,
            color_path: 0xfbb460,
            color_visiting_peak: 0xffffff,
            color_source: 0x93e195,
            color_destination: 0x056374,
            color_traversed: 0x5e3c5f,
            color_perimeter: 0x667d94,
            color_heat_low: 0x735b9d,
            color_heat_high: 0x86e7c7,
            color_mud: 0x9a6425,
            color_water: 0x3e75ac,
            color_snake_head: default_snake_head(),
            color_snake_body: default_snake_body(),
            color_snake_tail: default_snake_tail(),
            color_food: default_food(),
            color_mouse_coat: default_snake_head(),
            color_mouse_accent: default_snake_body(),
            color_mouse_tail: default_snake_body(),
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
        "[colors]\ncolor_bg = 0xc3bbaa\ncolor_block = 0x3f2611\ncolor_open = 0xf4eee2\ncolor_visiting = 0x66b7b2\n\
         color_visiting_peak = 0x84437f\ncolor_path = 0x59915b\ncolor_source = 0xa5a3e9\n\
         color_destination = 0xefa464\ncolor_traversed = 0xd6be8d\ncolor_perimeter = 0x6a4f39\n",
    )
    .unwrap()
}

/// Why a colour scheme file given on the command line cannot be used; in English, as the command line is.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum SchemeError {
    /// The file could not be read.
    Read { path: std::path::PathBuf, error: String },
    /// The file is not a colour scheme.
    Invalid { path: std::path::PathBuf, error: String },
}

impl std::fmt::Display for SchemeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Read { path, error } => write!(f, "could not read color scheme file '{}': {error}", path.display()),
            Self::Invalid { path, error } => write!(f, "invalid color scheme file '{}': {error}", path.display()),
        }
    }
}

impl ColorScheme {
    /// Load a `ColorScheme` from a TOML file.
    pub(crate) fn load(path: &Path) -> Result<Self, SchemeError> {
        let content = fs::read_to_string(path).map_err(|e| SchemeError::Read {
            path: path.to_owned(),
            error: e.to_string(),
        })?;
        let mut scheme = Self::parse(&content).map_err(|e| SchemeError::Invalid {
            path: path.to_owned(),
            error: e.to_string(),
        })?;
        if scheme.name.is_none() {
            scheme.name = path.file_stem().map(|stem| stem.to_string_lossy().into_owned());
        }
        Ok(scheme)
    }

    /// Reads a scheme from the text of a TOML file.
    pub(crate) fn parse(text: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(text)
    }

    /// Every colour with its key, without `color_`, as `roles` in `assets/rule/theme.toml` lists them.
    pub(crate) const fn keyed(&self) -> [(&'static str, u32); 21] {
        [
            ("bg", self.color_bg),
            ("block", self.color_block),
            ("open", self.color_open),
            ("perimeter", self.color_perimeter),
            ("path", self.color_path),
            ("source", self.color_source),
            ("destination", self.color_destination),
            ("traversed", self.color_traversed),
            ("visiting", self.color_visiting),
            ("visiting_peak", self.color_visiting_peak),
            ("mud", self.color_mud),
            ("water", self.color_water),
            ("heat_low", self.color_heat_low),
            ("heat_high", self.color_heat_high),
            ("snake_head", self.color_snake_head),
            ("snake_body", self.color_snake_body),
            ("snake_tail", self.color_snake_tail),
            ("food", self.color_food),
            ("mouse_coat", self.color_mouse_coat),
            ("mouse_accent", self.color_mouse_accent),
            ("mouse_tail", self.color_mouse_tail),
        ]
    }

    /// The theme's name key: its `name`, else the file name it was loaded from, else nothing.
    pub(crate) fn name_key(&self) -> &str {
        self.name.as_deref().unwrap_or_default()
    }

    /// The theme's group: its `category`, else Night when dark and Light when light.
    pub(crate) fn category(&self) -> Category {
        self.category
            .unwrap_or(if self.is_light() { Category::Light } else { Category::Night })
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
    const PLAIN: &str = "[colors]\ncolor_bg = 0x050608\ncolor_block = 0x162028\ncolor_open = 0x658ea9\n\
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
    fn a_mouse_without_its_own_colours_takes_the_snakes() {
        let mouse = |keys: &str| {
            let s: ColorScheme = toml::from_str(&format!("{PLAIN}{keys}")).unwrap();
            [s.color_mouse_coat, s.color_mouse_accent, s.color_mouse_tail]
        };
        assert_eq!(mouse(""), [default_snake_head(), default_snake_body(), default_snake_body()]);
        let snake = "color_snake_head = 0x010101\ncolor_snake_body = 0x020202\n";
        assert_eq!(mouse(snake), [0x010101, 0x020202, 0x020202], "the scheme's own snake");
        let black = format!("{snake}color_mouse_accent = 0x000000\n");
        assert_eq!(mouse(&black), [0x010101, 0, 0x020202], "one key at a time, black too");
    }

    #[test]
    fn name_and_category_fall_back_to_the_file_name_and_the_tone() {
        let plain: ColorScheme = toml::from_str(PLAIN).unwrap();
        assert_eq!((plain.name_key(), plain.category()), ("", Category::Night));
        assert_eq!(light_example().category(), Category::Light);
        let keyed: ColorScheme =
            toml::from_str(&format!("[metadata]\nname = \"my_theme\"\ncategory = \"e_ink\"\n{PLAIN}")).unwrap();
        assert_eq!((keyed.name_key(), keyed.category()), ("my_theme", Category::Eink));
        let path = std::env::temp_dir().join(format!("amazeing_stem_{}.toml", std::process::id()));
        std::fs::write(&path, PLAIN).unwrap();
        assert_eq!(ColorScheme::load(&path).unwrap().name_key(), path.file_stem().unwrap().to_str().unwrap());
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn keys_outside_their_section_are_refused() {
        let flat = PLAIN.replace("[colors]\n", "");
        let stray = format!("[metadata]\ncolor_bg = 0x000000\n{PLAIN}");
        let unknown = format!("{PLAIN}name = \"A\"\n");
        for (bad, says) in [
            (flat.as_str(), "missing section `[colors]`"),
            (stray.as_str(), "unknown key `color_bg` in `[metadata]`"),
            (unknown.as_str(), "unknown key `name` in `[colors]`"),
            ("colors = 1\n", "must be a section"),
        ] {
            let error = toml::from_str::<ColorScheme>(bad).unwrap_err().to_string();
            assert!(error.contains(says), "{error}");
        }
    }

    #[test]
    fn an_unknown_or_custom_category_is_refused_with_the_valid_keys() {
        for bad in ["custom", "dusk", "Night"] {
            let error = toml::from_str::<ColorScheme>(&format!("[metadata]\ncategory = \"{bad}\"\n{PLAIN}"))
                .unwrap_err()
                .to_string();
            for key in ["night", "single_hue", "high_contrast", "e_ink", "light"] {
                assert!(error.contains(key), "{bad}: {error}");
            }
        }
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
        assert!(matches!(ColorScheme::load(&missing), Err(SchemeError::Read { .. })));
        let incomplete = std::env::temp_dir().join(format!("amazeing_bad_scheme_{}.toml", std::process::id()));
        std::fs::write(&incomplete, "color_bg = 0x000000").unwrap();
        assert!(matches!(ColorScheme::load(&incomplete), Err(SchemeError::Invalid { .. })));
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
        writeln!(f, "[colors]").unwrap();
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
