//! Derives every built-in theme's colours from one formula, in OKLCH.
//!
//! Usage: `cargo colours [--write | --check] [THEME...]`
//!
//! The formula, in short:
//! - `assets/rule/theme-input.toml` says what each theme sets out to look like: its family, how colourful its ground
//!   and marks are, and the hue of each colour. The theme files are written from it and never read back, so the same
//!   input always gives the same colours.
//! - Large areas (background, walls, passages, visited cells, perimeter) are near-neutral: a theme's own tint at
//!   low chroma, so the marks on them stand out (saturated marks on a desaturated ground).
//! - Marks share one lightness and one chroma per family, so they read as one set, and differ by hue.
//! - A theme's colours are chosen together: many part-finished palettes are kept side by side, and the one that ends
//!   nearest the look asked for wins. None may break a rule of `assets/rule/theme.toml` (the same file the tests
//!   read), and one that misses a wish of `[generator.prefer]` there counts as further off.
//!
//! Prints each theme's colours and the wishes it misses, or the rules that leave it no palette. Writes nothing unless
//! every theme asked for has one. --write saves the theme files; --check fails if they are not what it would save.

use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

// ---- colour maths ---------------------------------------------------------------------------------------------

fn lin(v: u32) -> f64 {
    let v = v as f64 / 255.0;
    if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
}

fn rgb(c: u32) -> [f64; 3] {
    [lin((c >> 16) & 255), lin((c >> 8) & 255), lin(c & 255)]
}

fn luminance(c: u32) -> f64 {
    let [r, g, b] = rgb(c);
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

fn contrast(a: u32, b: u32) -> f64 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

fn oklab(c: u32) -> [f64; 3] {
    oklab_linear(rgb(c))
}

fn oklab_linear([r, g, b]: [f64; 3]) -> [f64; 3] {
    let l = (0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b).cbrt();
    let m = (0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b).cbrt();
    let s = (0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b).cbrt();
    [
        0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * s,
        1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s,
        0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s,
    ]
}

/// Machado, Oliveira and Fernandes (2009), full strength, on linear sRGB: how protanopia, deuteranopia and
/// tritanopia see a colour.
const DEFICIENCIES: [[[f64; 3]; 3]; 3] = [
    [[0.152286, 1.052583, -0.204868], [0.114503, 0.786281, 0.099216], [-0.003882, -0.048116, 1.051998]],
    [[0.367322, 0.860646, -0.227968], [0.280085, 0.672501, 0.047413], [-0.011820, 0.042940, 0.968881]],
    [[1.255528, -0.076749, -0.178779], [-0.078411, 0.930809, 0.147602], [0.004733, 0.691367, 0.303900]],
];

/// The colour in OKLab as each colour-vision deficiency sees it.
fn oklab_deficient(c: u32) -> [[f64; 3]; 3] {
    let rgb = rgb(c);
    DEFICIENCIES
        .map(|m| oklab_linear(m.map(|row| (row[0] * rgb[0] + row[1] * rgb[1] + row[2] * rgb[2]).clamp(0.0, 1.0))))
}

fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// How far apart `a` and `b` stay for the colour-vision deficiency that brings them closest.
fn apart_deficient(a: &[[f64; 3]; 3], b: &[[f64; 3]; 3]) -> f64 {
    (0..3).map(|i| distance(a[i], b[i])).fold(f64::MAX, f64::min)
}

fn apart(a: u32, b: u32) -> f64 {
    let (a, b) = (oklab(a), oklab(b));
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

fn chroma(c: u32) -> f64 {
    let [_, a, b] = oklab(c);
    a.hypot(b)
}

/// The sRGB colour, or None when it is out of gamut.
fn oklch(lightness: f64, chroma: f64, hue: f64) -> Option<u32> {
    let (a, b) = (chroma * hue.to_radians().cos(), chroma * hue.to_radians().sin());
    let l = (lightness + 0.3963377774 * a + 0.2158037573 * b).powi(3);
    let m = (lightness - 0.1055613458 * a - 0.0638541728 * b).powi(3);
    let s = (lightness - 0.0894841775 * a - 1.2914855480 * b).powi(3);
    let mut out = 0;
    for v in [
        4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
        -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
        -0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s,
    ] {
        if !(-1e-4..=1.0 + 1e-4).contains(&v) {
            return None;
        }
        let v = v.clamp(0.0, 1.0);
        let v = if v <= 0.0031308 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 };
        out = out << 8 | (v * 255.0).round_ties_even() as u32;
    }
    Some(out)
}

// ---- the rules, from assets/rule/theme.toml (the tests read the same file) ---------------------------------

/// How many colours a theme has.
const ROLES: usize = 21;
/// Their keys, as `roles` in `assets/rule/theme.toml` lists them.
const KEYS: [&str; ROLES] = [
    "bg",
    "block",
    "open",
    "visiting",
    "visiting_peak",
    "path",
    "source",
    "destination",
    "traversed",
    "perimeter",
    "mud",
    "water",
    "heat_low",
    "heat_high",
    "snake_head",
    "snake_body",
    "snake_tail",
    "food",
    "mouse_coat",
    "mouse_accent",
    "mouse_tail",
];
/// The order colours are chosen in: those that others are measured against first, then those with least room.
const ORDER: [&str; ROLES] = [
    "open",
    "block",
    "bg",
    "visiting_peak",
    "visiting",
    "traversed",
    "path",
    "source",
    "destination",
    "snake_head",
    "snake_body",
    "snake_tail",
    "food",
    "mouse_coat",
    "mouse_accent",
    "mouse_tail",
    "perimeter",
    "mud",
    "water",
    "heat_low",
    "heat_high",
];
/// Colours that settle each other, chosen again together when a palette is refined.
const GROUPS: [&[&str]; 8] = [
    &["snake_head", "snake_body", "snake_tail", "food"],
    &["mouse_coat", "mouse_accent", "mouse_tail"],
    &["path", "snake_head", "snake_body", "snake_tail", "food"],
    &["path", "mouse_coat", "mouse_tail"],
    &["visiting", "visiting_peak", "traversed", "path"],
    &["path", "source", "destination"],
    &["visiting", "visiting_peak", "source", "destination"],
    &["mud", "water", "heat_low", "heat_high"],
];

#[derive(Deserialize)]
struct RulesFile {
    roles: Vec<String>,
    large: Vec<String>,
    dark: Dark,
    light: Light,
    open_block_ratio_max: f64,
    chroma: Chroma,
    ratio: BTreeMap<String, f64>,
    apart: BTreeMap<String, f64>,
    either: BTreeMap<String, (f64, f64)>,
    generator: Generator,
}
#[derive(Deserialize)]
struct Dark {
    bg_max: f64,
    block_max: f64,
    block_bg_ratio_min: f64,
    large_lightness_max: f64,
}
#[derive(Deserialize)]
struct Light {
    open_min: f64,
    block_max: f64,
    large_lightness_min: f64,
}
#[derive(Deserialize)]
struct Chroma {
    large_max: f64,
    marks_max: f64,
}
#[derive(Deserialize)]
struct Generator {
    margin_ratio: f64,
    margin_apart: f64,
    /// Rules only this program holds the themes to.
    #[serde(default)]
    require: BTreeMap<String, f64>,
    /// How far apart two colours are wished to be, and how much that weighs.
    prefer: BTreeMap<String, (f64, f64)>,
}

/// Colours are indexed by their place in `KEYS`.
type Pair = (usize, usize, f64);

/// Two colours that should stand further apart than the rules ask, when the rest of the theme lets them.
#[derive(Clone, Copy)]
struct Wish {
    a: usize,
    b: usize,
    /// A contrast ratio, or else a distance in OKLab as the most colour-blind eye sees it.
    ratio: bool,
    goal: f64,
    weight: f64,
}

struct Rules {
    large: Vec<usize>,
    ratio: Vec<Pair>,
    apart: Vec<Pair>,
    either: Vec<(usize, usize, f64, f64)>,
    wishes: Vec<Wish>,
    max_chroma: [f64; ROLES],
    dark: Dark,
    light: Light,
    open_block_ratio_max: f64,
    margin_ratio: f64,
    margin_apart: f64,
}

fn key(name: &str) -> usize {
    KEYS.iter()
        .position(|k| *k == name)
        .unwrap_or_else(|| panic!("no colour {name}"))
}

fn split(pair: &str, sep: char) -> (usize, usize) {
    let (a, b) = pair.split_once(sep).unwrap_or_else(|| panic!("{pair}: not a{sep}b"));
    (key(a), key(b))
}

impl Rules {
    /// The rules but for `waived` ones of `generator.require`.
    fn load(root: &Path, waived: &[String]) -> Self {
        let text = std::fs::read_to_string(root.join("assets/rule/theme.toml")).expect("assets/rule/theme.toml");
        let f: RulesFile = toml::from_str(&text).expect("assets/rule/theme.toml parses");
        assert_eq!(f.roles, KEYS, "`roles` in assets/rule/theme.toml and `KEYS` here name the same colours");
        let large: Vec<usize> = f.large.iter().map(|k| key(k)).collect();
        let pairs = |map: &BTreeMap<String, f64>, sep| {
            map.iter()
                .map(|(p, &v)| {
                    let (a, b) = split(p, sep);
                    (a, b, v)
                })
                .collect()
        };
        let mut max_chroma = [f.chroma.marks_max; ROLES];
        for &k in &large {
            max_chroma[k] = f.chroma.large_max;
        }
        if let Some(unknown) = waived.iter().find(|pair| !f.generator.require.contains_key(*pair)) {
            panic!("waive: no {unknown} in generator.require");
        }
        let own = |sep: char| {
            f.generator
                .require
                .iter()
                .filter(move |(p, _)| p.contains(sep) && !waived.contains(p))
                .map(|(p, v)| (p.clone(), *v))
        };
        let ratio = f.ratio.clone().into_iter().chain(own('/')).collect();
        let distance = f.apart.clone().into_iter().chain(own('~')).collect();
        Rules {
            ratio: pairs(&ratio, '/'),
            apart: pairs(&distance, '~'),
            either: f
                .either
                .iter()
                .map(|(p, &(r, d))| {
                    let (a, b) = split(p, '/');
                    (a, b, r, d)
                })
                .collect(),
            wishes: f
                .generator
                .prefer
                .iter()
                .map(|(p, &(goal, weight))| {
                    let ratio = p.contains('/');
                    let (a, b) = split(p, if ratio { '/' } else { '~' });
                    Wish { a, b, ratio, goal, weight }
                })
                .collect(),
            large,
            max_chroma,
            dark: f.dark,
            light: f.light,
            open_block_ratio_max: f.open_block_ratio_max,
            margin_ratio: f.generator.margin_ratio,
            margin_apart: f.generator.margin_apart,
        }
    }

    /// The rules broken by the colours placed so far, without the margins or goals the search adds.
    fn failures(&self, colours: &[Option<u32>; ROLES], light: bool) -> Vec<String> {
        let (mr, ma) = (1.0, 0.0);
        let mut out = Vec::new();
        let both = |a: usize, b: usize| Some((colours[a]?, colours[b]?));
        for &(a, b, least) in &self.ratio {
            if let Some((x, y)) = both(a, b)
                && contrast(x, y) < least * mr
            {
                out.push(format!("{}/{} {:.2} < {least}", KEYS[a], KEYS[b], contrast(x, y)));
            }
        }
        for &(a, b, least) in &self.apart {
            if let Some((x, y)) = both(a, b)
                && apart(x, y) < least + ma
            {
                out.push(format!("{}~{} {:.3} < {least}", KEYS[a], KEYS[b], apart(x, y)));
            }
        }
        for &(a, b, ratio, far) in &self.either {
            if let Some((x, y)) = both(a, b)
                && contrast(x, y) < ratio * mr
                && apart(x, y) < far + ma
            {
                out.push(format!("{}/{} {:.2} < {ratio} and close", KEYS[a], KEYS[b], contrast(x, y)));
            }
        }
        for (k, &most) in self.max_chroma.iter().enumerate() {
            if let Some(c) = colours[k]
                && chroma(c) > most
            {
                out.push(format!("{} chroma {:.3}", KEYS[k], chroma(c)));
            }
        }
        let (bg, block, open) = (colours[key("bg")], colours[key("block")], colours[key("open")]);
        if let Some(bg) = bg
            && !light
            && luminance(bg) > self.dark.bg_max
        {
            out.push("bg luminance".into());
        }
        if let Some(block) = block {
            if luminance(block) > if light { self.light.block_max } else { self.dark.block_max } {
                out.push("block luminance".into());
            }
            if let Some(bg) = bg
                && !light
                && contrast(block, bg) < self.dark.block_bg_ratio_min * mr
            {
                out.push("block/bg".into());
            }
        }
        if let Some(open) = open
            && light
            && luminance(open) < self.light.open_min
        {
            out.push("open luminance".into());
        }
        if let (Some(open), Some(block)) = (open, block)
            && contrast(open, block) > self.open_block_ratio_max
        {
            out.push("open/block ceiling".into());
        }
        let large: Vec<f64> = self.large.iter().filter_map(|&k| colours[k]).map(|c| oklab(c)[0]).collect();
        if !large.is_empty() {
            let broken = if light {
                large.iter().cloned().fold(f64::MAX, f64::min) < self.light.large_lightness_min
            } else {
                large.iter().cloned().fold(f64::MIN, f64::max) > self.dark.large_lightness_max
            };
            if broken {
                out.push("large lightness".into());
            }
        }
        out
    }
}

// ---- the families ----------------------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Family {
    Night,
    Contrast,
    Neon,
    Light,
    Single,
}

/// Target lightness of each colour, in `KEYS` order, by family. Marks share one lightness, apart from the ones
/// whose rules pull them away from it (the newest cells, the heatmap's ends, mud and water, which tint the
/// passages).
fn lightness(family: Family) -> [f64; ROLES] {
    //                 bg    block  open   visit  peak  path  source dest  trav  perim mud   water hlow  hhigh
    //                 shead sbody  stail  food  coat  accent mtail
    match family {
        Family::Night => [
            0.09, 0.22, 0.645, 0.84, 1.0, 0.84, 0.84, 0.84, 0.41, 0.58, 0.55, 0.55, 0.52, 0.86, 0.78, 0.93, 0.80, 0.80,
            0.95, 0.60, 0.68,
        ],
        Family::Contrast => [
            0.15, 0.25, 0.90, 0.70, 0.52, 0.52, 0.64, 0.72, 0.75, 0.70, 0.60, 0.60, 0.54, 0.92, 0.46, 0.60, 0.38, 0.50,
            0.27, 0.86, 0.45,
        ],
        Family::Neon => [
            0.09, 0.22, 0.66, 0.82, 1.0, 0.88, 0.86, 0.80, 0.37, 0.88, 0.55, 0.55, 0.52, 0.86, 0.82, 0.95, 0.80, 0.84,
            0.95, 0.60, 0.68,
        ],
        Family::Light => [
            0.86, 0.25, 0.97, 0.68, 0.46, 0.50, 0.54, 0.54, 0.81, 0.46, 0.68, 0.70, 0.88, 0.50, 0.44, 0.58, 0.36, 0.52,
            0.30, 0.60, 0.42,
        ],
        Family::Single => [
            0.15, 0.25, 0.90, 0.68, 0.44, 0.34, 0.58, 0.26, 0.62, 0.69, 0.81, 0.58, 0.52, 0.97, 0.44, 0.62, 0.30, 0.50,
            0.30, 0.88, 0.40,
        ],
    }
}

/// Chroma of the large areas, as a share of the theme's ground chroma.
fn ground(k: usize) -> Option<f64> {
    match KEYS[k] {
        "bg" => Some(0.4),
        "block" => Some(0.7),
        "open" | "perimeter" => Some(1.0),
        _ => None,
    }
}

/// What a theme sets out to look like, from `assets/rule/theme-input.toml`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Input {
    category: String,
    family: Family,
    /// OKLCH chroma of the ground and of the marks, before each colour's own share of it.
    ground_chroma: f64,
    mark_chroma: f64,
    /// The one hue of a single-hue theme.
    single_hue: Option<f64>,
    /// Rules of `generator.require` this theme has no room for.
    #[serde(default)]
    waive: Vec<String>,
    /// OKLCH hue by colour, in degrees; the ground takes that of `open`.
    #[serde(default)]
    hue: BTreeMap<String, f64>,
    /// Lightness and chroma of the colours that part from their family's.
    #[serde(default)]
    lightness: BTreeMap<String, f64>,
    #[serde(default)]
    chroma: BTreeMap<String, f64>,
}

/// The inputs by theme id. A colour without a hue is reported by name.
fn inputs(root: &Path) -> BTreeMap<String, Input> {
    let text =
        std::fs::read_to_string(root.join("assets/rule/theme-input.toml")).expect("assets/rule/theme-input.toml");
    let inputs: BTreeMap<String, Input> = toml::from_str(&text).expect("assets/rule/theme-input.toml parses");
    let mut missing = vec![];
    for (name, input) in &inputs {
        [&input.hue, &input.lightness, &input.chroma]
            .iter()
            .flat_map(|map| map.keys())
            .for_each(|k| assert!(KEYS.contains(&k.as_str()), "{name}: no colour {k}"));
        for (k, role) in KEYS.iter().enumerate() {
            let own = if ground(k).is_some() { "open" } else { role };
            if input.single_hue.is_none() && input.mark_chroma > 0.0 && !input.hue.contains_key(own) {
                missing.push(format!("{name}: no hue for {own}"));
            }
        }
    }
    missing.dedup();
    assert!(missing.is_empty(), "assets/rule/theme-input.toml: {}", missing.join("; "));
    inputs
}

/// Each colour's wanted lightness, chroma and hue.
fn targets(input: &Input) -> [(f64, f64, f64); ROLES] {
    let lightness = lightness(input.family);
    std::array::from_fn(|k| {
        let role = KEYS[k];
        let share = match (ground(k), role) {
            _ if input.mark_chroma == 0.0 => 0.0,
            (Some(share), _) => input.ground_chroma * share,
            (_, "visiting_peak") if matches!(input.family, Family::Night | Family::Neon) => 0.0,
            (_, "traversed") => input.ground_chroma.max(input.mark_chroma * 0.55),
            (_, "mud" | "water" | "heat_low" | "heat_high") => input.mark_chroma * 0.8,
            (_, "snake_head" | "snake_tail") => (input.mark_chroma + 0.03).min(0.19),
            (_, "snake_body") => input.mark_chroma * 0.5,
            _ => input.mark_chroma,
        };
        let hue = input.hue.get(if ground(k).is_some() { "open" } else { role });
        (
            input.lightness.get(role).copied().unwrap_or(lightness[k]),
            input.chroma.get(role).copied().unwrap_or(share),
            input.single_hue.or(hue.copied()).unwrap_or(0.0),
        )
    })
}

// ---- the search ------------------------------------------------------------------------------------------------

/// A colour measured once: every rule reads these instead of converting again.
#[derive(Clone, Copy)]
struct Measure {
    luminance: f64,
    lab: [f64; 3],
    deficient: [[f64; 3]; 3],
}

impl Measure {
    fn of(c: u32) -> Self {
        Self {
            luminance: luminance(c),
            lab: oklab(c),
            deficient: oklab_deficient(c),
        }
    }
    fn chroma(&self) -> f64 {
        self.lab[1].hypot(self.lab[2])
    }
}

fn ratio_of(a: &Measure, b: &Measure) -> f64 {
    (a.luminance.max(b.luminance) + 0.05) / (a.luminance.min(b.luminance) + 0.05)
}

fn apart_of(a: &Measure, b: &Measure) -> f64 {
    let (a, b) = (a.lab, b.lab);
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// One rule as the search checks it, with the strict margins already applied. Each is the same test
/// `Rules::failures` makes; the aggregate "large lightness" test is split into one test per large area.
#[derive(Clone)]
enum Check {
    RatioMin(usize, usize, f64),
    RatioMax(usize, usize, f64),
    Apart(usize, usize, f64),
    Either(usize, usize, f64, f64),
    ChromaMax(usize, f64),
    LuminanceMax(usize, f64),
    LuminanceMin(usize, f64),
    LightnessMax(usize, f64),
    LightnessMin(usize, f64),
}

impl Check {
    fn keys(&self) -> (usize, Option<usize>) {
        match *self {
            Check::RatioMin(a, b, _) | Check::RatioMax(a, b, _) | Check::Apart(a, b, _) | Check::Either(a, b, ..) => {
                (a, Some(b))
            }
            Check::ChromaMax(k, _)
            | Check::LuminanceMax(k, _)
            | Check::LuminanceMin(k, _)
            | Check::LightnessMax(k, _)
            | Check::LightnessMin(k, _) => (k, None),
        }
    }

    /// Whether the rule holds; `m` gives each colour's measure.
    fn holds<'a>(&self, m: &impl Fn(usize) -> &'a Measure) -> bool {
        match *self {
            Check::RatioMin(a, b, min) => ratio_of(m(a), m(b)) >= min,
            Check::RatioMax(a, b, max) => ratio_of(m(a), m(b)) <= max,
            Check::Apart(a, b, min) => apart_of(m(a), m(b)) >= min,
            Check::Either(a, b, min, far) => {
                let (x, y) = (m(a), m(b));
                ratio_of(x, y) >= min || apart_of(x, y) >= far
            }
            Check::ChromaMax(k, max) => m(k).chroma() <= max,
            Check::LuminanceMax(k, max) => m(k).luminance <= max,
            Check::LuminanceMin(k, min) => m(k).luminance >= min,
            Check::LightnessMax(k, max) => m(k).lab[0] <= max,
            Check::LightnessMin(k, min) => m(k).lab[0] >= min,
        }
    }
}

/// Every rule of `rules` for a dark or light theme, with the margins that keep a colour off a rule's edge.
fn strict_checks(rules: &Rules, light: bool) -> Vec<Check> {
    let (mr, ma) = (rules.margin_ratio, rules.margin_apart);
    let mut out = Vec::new();
    for &(a, b, least) in &rules.ratio {
        out.push(Check::RatioMin(a, b, least * mr));
    }
    for &(a, b, least) in &rules.apart {
        out.push(Check::Apart(a, b, least + ma));
    }
    for &(a, b, ratio, far) in &rules.either {
        out.push(Check::Either(a, b, ratio * mr, far + ma));
    }
    for (k, &most) in rules.max_chroma.iter().enumerate() {
        out.push(Check::ChromaMax(k, most));
    }
    let (bg, block, open) = (key("bg"), key("block"), key("open"));
    if light {
        out.push(Check::LuminanceMax(block, rules.light.block_max));
        out.push(Check::LuminanceMin(open, rules.light.open_min));
    } else {
        out.push(Check::LuminanceMax(bg, rules.dark.bg_max));
        out.push(Check::LuminanceMax(block, rules.dark.block_max));
        out.push(Check::RatioMin(block, bg, rules.dark.block_bg_ratio_min * mr));
    }
    out.push(Check::RatioMax(open, block, rules.open_block_ratio_max));
    for &k in &rules.large {
        out.push(if light {
            Check::LightnessMin(k, rules.light.large_lightness_min)
        } else {
            Check::LightnessMax(k, rules.dark.large_lightness_max)
        });
    }
    out
}

/// A colour `k` might take.
#[derive(Clone, Copy)]
struct Candidate {
    colour: u32,
    measure: Measure,
    /// How far it is from the look asked for.
    cost: f64,
}

/// Lightness step of the search: fine enough to land in the narrow luminance band a white peak leaves the
/// search colour of a night theme (visiting/open against visiting_peak/visiting).
const STEP_L: f64 = 0.0025;
/// A distance in OKLab that costs a colour of weight 1 one point.
const UNIT: f64 = 0.05;
/// What keeping the look weighs: the ground and the route make a theme known.
fn keeps(k: usize) -> f64 {
    if ground(k).is_some() || KEYS[k] == "path" { 3.0 } else { 1.0 }
}

/// Every colour within `reach` of the wanted lightness, less or a little more colourful, and turned a little on the
/// wheel; the nearest to what is wanted first. Ground and single-hue themes keep their hue, and a grey stays grey.
fn candidates(k: usize, want: (f64, f64, f64), family: Family, reach: f64) -> Vec<Candidate> {
    let (l0, c0, h0) = want;
    let (a0, b0) = (c0 * h0.to_radians().cos(), c0 * h0.to_radians().sin());
    let turns: &[f64] = match () {
        () if c0 == 0.0 => &[0.0],
        () if ground(k).is_some() || family == Family::Single => &[0.0],
        () => &[0.0, 5.0, -5.0, 10.0, -10.0, 20.0, -20.0],
    };
    let shares: &[f64] = if c0 == 0.0 { &[0.0] } else { &[1.0, 1.2, 0.8, 0.6, 0.4, 0.2] };
    let steps = (reach / STEP_L).round() as i32;
    let mut found = BTreeMap::new();
    for step in -steps..=steps {
        let l = l0 + f64::from(step) * STEP_L;
        if !(0.0..=1.0).contains(&l) {
            continue;
        }
        for turn in turns {
            for share in shares {
                // Too colourful for the screen at this lightness: as colourful as it can be.
                let mut c = c0 * share;
                let colour = loop {
                    match oklch(l, c, h0 + turn) {
                        Some(colour) => break Some(colour),
                        None if c > 0.0 => c = (c - 0.005).max(0.0),
                        None => break None,
                    }
                };
                let Some(colour) = colour else { continue };
                // Judged by the colour as it is stored.
                found.entry(colour).or_insert_with(|| {
                    let measure = Measure::of(colour);
                    let [l, a, b] = measure.lab;
                    let off = ((l - l0).powi(2) + (a - a0).powi(2) + (b - b0).powi(2)).sqrt();
                    Candidate {
                        colour,
                        measure,
                        cost: keeps(k) * (off / UNIT).powi(2),
                    }
                });
            }
        }
    }
    let mut all: Vec<Candidate> = found.into_values().collect();
    all.sort_by(|a, b| a.cost.total_cmp(&b.cost).then(a.colour.cmp(&b.colour)));
    all
}

/// Whose eyes tell these two apart least, for a note.
fn weakest_eye(a: &Measure, b: &Measure) -> &'static str {
    let eyes = [", protanopia", ", deuteranopia", ", tritanopia"];
    let deficient = eyes
        .iter()
        .zip(a.deficient.iter().zip(&b.deficient))
        .map(|(eye, (a, b))| (*eye, distance(*a, *b)));
    std::iter::once(("", apart_of(a, b)))
        .chain(deficient)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .expect("four eyes")
        .0
}

/// Whether `rules`, all between `k` and one other colour, leave these two alone.
fn agree(rules: &[Check], k: usize, one: &Candidate, other: &Candidate) -> bool {
    rules
        .iter()
        .all(|check| check.holds(&|i| if i == k { &one.measure } else { &other.measure }))
}

/// Colours chosen so far, by their place in `KEYS`.
#[derive(Clone)]
struct Palette {
    chosen: [Option<Candidate>; ROLES],
    cost: f64,
}

impl Palette {
    const EMPTY: Self = Palette {
        chosen: [None; ROLES],
        cost: 0.0,
    };

    fn colours(&self) -> [Option<u32>; ROLES] {
        self.chosen.map(|chosen| Some(chosen?.colour))
    }

    /// Cheapest first; the same cost by colour, so the order never depends on how the search went.
    fn order(&self, other: &Self) -> std::cmp::Ordering {
        self.cost
            .total_cmp(&other.cost)
            .then_with(|| self.colours().cmp(&other.colours()))
    }
}

/// Partial palettes kept at each colour.
const KEPT: usize = 32;
/// The best colours of each partial palette that go on.
const SPREAD: usize = 24;
/// The lightest a colour can be and still look coloured: a goal past what this reaches is not worth turning white for.
const COLOURED: f64 = 0.90;

/// The search for the palette that costs least: each colour's distance from its look, and what its wishes miss.
struct Search<'a> {
    checks: Vec<Check>,
    wishes: &'a [Wish],
    pool: [Vec<Candidate>; ROLES],
    order: Vec<usize>,
}

impl Search<'_> {
    /// The rules between `k` and `other`.
    fn between(&self, k: usize, other: usize) -> Vec<Check> {
        let tie = |check: &&Check| matches!(check.keys(), (a, Some(b)) if (a, b) == (k, other) || (a, b) == (other, k));
        self.checks.iter().filter(tie).cloned().collect()
    }

    /// Drops every candidate that no candidate of some other colour can stand beside, until none is left to drop.
    /// The first colour that runs out, with the other whose rules it fails, is the error.
    fn prune(&mut self) -> Result<(), (usize, Option<usize>)> {
        for k in 0..ROLES {
            let own: Vec<Check> = self.checks.iter().filter(|check| check.keys() == (k, None)).cloned().collect();
            self.pool[k].retain(|c| own.iter().all(|check| check.holds(&|_| &c.measure)));
            if self.pool[k].is_empty() {
                return Err((k, None));
            }
        }
        let ties: Vec<(usize, usize, Vec<Check>)> = (0..ROLES)
            .flat_map(|k| (0..ROLES).map(move |other| (k, other)))
            .map(|(k, other)| (k, other, self.between(k, other)))
            .filter(|(.., rules)| !rules.is_empty())
            .collect();
        let mut changed = true;
        while changed {
            changed = false;
            for (k, other, rules) in &ties {
                let mut pool = std::mem::take(&mut self.pool[*k]);
                let before = pool.len();
                pool.retain(|c| self.pool[*other].iter().any(|o| agree(rules, *k, c, o)));
                changed |= pool.len() < before;
                self.pool[*k] = pool;
                if self.pool[*k].is_empty() {
                    return Err((*k, Some(*other)));
                }
            }
        }
        Ok(())
    }

    /// Whether every colour still to choose has a candidate that the chosen ones allow.
    fn open_ended(&self, palette: &Palette) -> bool {
        (0..ROLES)
            .filter(|&k| palette.chosen[k].is_none() && !self.pool[k].is_empty())
            .all(|k| {
                let near: Vec<(Vec<Check>, &Candidate)> = (0..ROLES)
                    .filter_map(|o| Some((self.between(k, o), palette.chosen[o].as_ref()?)))
                    .filter(|(rules, _)| !rules.is_empty())
                    .collect();
                self.pool[k].iter().any(|c| near.iter().all(|(rules, o)| agree(rules, k, c, o)))
            })
    }

    /// How much of a wish is missed, from 0 to 1, and the goal as far as the ground lets it be met.
    fn miss(wish: &Wish, a: &Measure, b: &Measure) -> (f64, f64) {
        if wish.ratio {
            // `b` is what `a` lies on. No coloured mark is lighter than `COLOURED`.
            let under = b.luminance + 0.05;
            let goal = wish.goal.min(((COLOURED.powi(3) + 0.05) / under).max(under / 0.1));
            ((1.0 - ratio_of(a, b) / goal).max(0.0), goal)
        } else {
            let gap = apart_of(a, b).min(apart_deficient(&a.deficient, &b.deficient));
            ((1.0 - gap / wish.goal).max(0.0), wish.goal)
        }
    }

    /// What `candidate` adds to `palette` as its colour `k`; none if a rule breaks.
    fn price(&self, palette: &Palette, k: usize, candidate: &Candidate) -> Option<f64> {
        let at = |i: usize| {
            if i == k {
                Some(&candidate.measure)
            } else {
                palette.chosen[i].as_ref().map(|c| &c.measure)
            }
        };
        for check in &self.checks {
            let (a, b) = check.keys();
            let names = a == k || b == Some(k);
            let known = at(a).is_some() && b.is_none_or(|b| at(b).is_some());
            if names && known && !check.holds(&|i| at(i).expect("known")) {
                return None;
            }
        }
        let mut cost = candidate.cost;
        for wish in self.wishes.iter().filter(|wish| wish.a == k || wish.b == k) {
            if let (Some(a), Some(b)) = (at(wish.a), at(wish.b)) {
                cost += wish.weight * Self::miss(wish, a, b).0.powi(2);
            }
        }
        if let (true, Some(low), Some(high)) = (
            KEYS[k].starts_with("heat"),
            palette_colour(palette, k, candidate, "heat_low"),
            palette_colour(palette, k, candidate, "heat_high"),
        ) {
            cost += 2.0 * (heat_progression(low, high).0 - 1.0).min(4.0).powi(2);
        }
        Some(cost)
    }

    /// `choose`, starting over with the colour that found no room moved ahead, a few times.
    fn choose_hardest_first(&mut self) -> Result<Vec<Palette>, usize> {
        for _ in 0..12 {
            match self.choose(Palette::EMPTY) {
                Err(k) => {
                    let place = self.order.iter().position(|&o| o == k).expect("in the order");
                    self.order.remove(place);
                    self.order.insert(place / 2, k);
                }
                found => return found,
            }
        }
        self.choose(Palette::EMPTY)
    }

    /// The best ways to complete `from`, colour by colour, cheapest first; or the colour that none has room for.
    fn choose(&self, from: Palette) -> Result<Vec<Palette>, usize> {
        let missing = |k: &usize| from.chosen[*k].is_none() && !self.pool[*k].is_empty();
        let missing: Vec<usize> = self.order.iter().copied().filter(missing).collect();
        let mut kept = vec![from];
        for k in missing {
            let mut next: Vec<Palette> = vec![];
            for palette in &kept {
                next.extend(self.extend(palette, k));
            }
            next.sort_by(Palette::order);
            // Palettes that share a ground and a route are alike; others may leave the walkers more room.
            let shared = ["open", "visiting", "traversed", "path"].map(key);
            let mut alike: BTreeMap<[u8; 4], usize> = BTreeMap::new();
            let mut room = KEPT;
            next.retain(|palette| {
                if room == 0 {
                    return false;
                }
                let band = shared.map(|k| palette.chosen[k].map_or(0, |c| (c.measure.lab[0] * 25.0) as u8));
                let count = alike.entry(band).or_default();
                let keep = *count < KEPT / 4 && self.open_ended(palette);
                *count += usize::from(keep);
                room -= usize::from(keep);
                keep
            });
            if next.is_empty() {
                return Err(k);
            }
            kept = next;
        }
        Ok(kept)
    }

    /// `palette` with each of the best colours for `k`, a few of each lightness.
    fn extend(&self, palette: &Palette, k: usize) -> Vec<Palette> {
        let mut best: Vec<(f64, &Candidate)> = vec![];
        for candidate in &self.pool[k] {
            // The rest cost more by their look alone.
            if best.len() >= 40 * SPREAD {
                break;
            }
            if let Some(cost) = self.price(palette, k, candidate) {
                best.push((cost, candidate));
            }
        }
        best.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.colour.cmp(&b.1.colour)));
        let mut bands: BTreeMap<u8, usize> = BTreeMap::new();
        best.retain(|(_, candidate)| {
            let count = bands.entry((candidate.measure.lab[0] * 40.0) as u8).or_default();
            *count += 1;
            *count <= 3
        });
        best.truncate(SPREAD);
        best.into_iter()
            .map(|(cost, candidate)| {
                let mut next = palette.clone();
                next.chosen[k] = Some(*candidate);
                next.cost += cost;
                next
            })
            .collect()
    }

    fn without(&self, palette: &Palette, k: usize) -> Palette {
        let mut left = palette.clone();
        if let Some(own) = left.chosen[k].take() {
            left.cost -= self.price(&left, k, &own).unwrap_or(0.0);
        }
        left
    }

    /// Changes one colour, or a few that settle each other, for as long as that makes the palette cheaper.
    fn refine(&self, mut palette: Palette) -> Palette {
        let better = |trial: &Palette, palette: &Palette| trial.cost < palette.cost - 1e-6;
        for _ in 0..12 {
            let before = palette.cost;
            for k in (0..ROLES).filter(|&k| !self.pool[k].is_empty()) {
                let left = self.without(&palette, k);
                for candidate in &self.pool[k] {
                    if left.cost + candidate.cost >= palette.cost {
                        break;
                    }
                    if let Some(cost) = self.price(&left, k, candidate) {
                        let mut trial = left.clone();
                        trial.chosen[k] = Some(*candidate);
                        trial.cost += cost;
                        if better(&trial, &palette) {
                            palette = trial;
                        }
                    }
                }
            }
            for group in GROUPS {
                let left = group.iter().fold(palette.clone(), |left, role| self.without(&left, key(role)));
                if let Ok(best) = self.choose(left)
                    && better(&best[0], &palette)
                {
                    palette = best[0].clone();
                }
            }
            if before - palette.cost < 1e-6 {
                break;
            }
        }
        palette
    }

    /// The rules that leave `k` least room, for a theme without a palette: how many of its colours each turns away
    /// beside the best palette of the others.
    fn conflicts(&self, k: usize) -> Vec<String> {
        let others = Search {
            checks: self.checks.clone(),
            wishes: self.wishes,
            pool: std::array::from_fn(|i| {
                let place = |k| self.order.iter().position(|&o| o == k);
                if place(i) < place(k) { self.pool[i].clone() } else { vec![] }
            }),
            order: self.order.clone(),
        };
        let Ok(best) = others.choose(Palette::EMPTY) else { return vec![] };
        let palette = &best[0];
        let mut turned: Vec<(usize, String)> = vec![];
        for check in &self.checks {
            let (a, b) = check.keys();
            let other = if a == k { b } else { Some(a) };
            if a != k && b != Some(k) || other.is_some_and(|o| palette.chosen[o].is_none()) {
                continue;
            }
            let fails = |candidate: &&Candidate| {
                !check.holds(&|i| {
                    if i == k {
                        &candidate.measure
                    } else {
                        &palette.chosen[i].as_ref().expect("chosen").measure
                    }
                })
            };
            let count = self.pool[k].iter().filter(fails).count();
            let name = b.map_or(KEYS[a].to_string(), |b| format!("{} and {}", KEYS[a], KEYS[b]));
            turned.push((count, name));
        }
        turned.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        let all = self.pool[k].len();
        turned
            .into_iter()
            .take(4)
            .map(|(count, name)| format!("{name} turn away {count} of {all}"))
            .collect()
    }
}

fn palette_colour(palette: &Palette, k: usize, candidate: &Candidate, role: &str) -> Option<u32> {
    if KEYS[k] == role {
        Some(candidate.colour)
    } else {
        palette.chosen[key(role)].map(|c| c.colour)
    }
}

/// The theme's colours, and what to tell the user; no colours when the rules leave none.
fn solve(rules: &Rules, input: &Input) -> (Option<[u32; ROLES]>, Vec<String>) {
    let (family, want) = (input.family, targets(input));
    let mut notes = vec![];
    // Near the look first; further off only when that has no room.
    for reach in [0.2, 0.5] {
        let mut search = Search {
            checks: strict_checks(rules, family == Family::Light),
            wishes: &rules.wishes,
            pool: std::array::from_fn(|k| candidates(k, want[k], family, reach)),
            order: ORDER.map(key).to_vec(),
        };
        if let Err((k, other)) = search.prune() {
            let rules = other.map_or("its own rules".to_string(), |other| format!("any {} left", KEYS[other]));
            notes.push(format!("  no {} within {reach} of its lightness fits {rules}", KEYS[k]));
            continue;
        }
        match search.choose_hardest_first() {
            Ok(best) => {
                let best = best
                    .into_iter()
                    .take(4)
                    .map(|palette| search.refine(palette))
                    .min_by(Palette::order)
                    .expect("a palette");
                for wish in &rules.wishes {
                    let (Some(a), Some(b)) = (&best.chosen[wish.a], &best.chosen[wish.b]) else {
                        continue;
                    };
                    let (miss, goal) = Search::miss(wish, &a.measure, &b.measure);
                    if miss > 0.01 {
                        let sign = if wish.ratio { "/" } else { "~" };
                        let capped = if goal < wish.goal {
                            format!(", {} not in reach", wish.goal)
                        } else {
                            String::new()
                        };
                        let seen = if wish.ratio { "" } else { weakest_eye(&a.measure, &b.measure) };
                        notes.push(format!(
                            "  misses {}{sign}{} by {:.0}% of {goal:.2}{capped}{seen}",
                            KEYS[wish.a],
                            KEYS[wish.b],
                            miss * 100.0
                        ));
                    }
                }
                return (Some(best.colours().map(|colour| colour.expect("every colour is chosen"))), notes);
            }
            Err(k) => {
                notes.push(format!("  no {} within {reach} of its lightness meets the rules", KEYS[k]));
                notes.extend(search.conflicts(k).into_iter().map(|why| format!("    {why}")));
            }
        }
    }
    (None, notes)
}

/// The theme file with these colours.
fn file(name: &str, category: &str, colours: &[u32; ROLES]) -> String {
    let mut text =
        format!("[metadata]\nname = \"{}\"\ncategory = \"{category}\"\n\n[colors]\n", name.replace('-', "_"));
    for (key, colour) in KEYS.iter().zip(colours) {
        text.push_str(&format!("color_{key} = 0x{colour:06x}\n"));
    }
    text
}

/// The most the heatmap's steps may differ, largest over smallest in OKLab, before `cargo colours` says so.
const HEAT_UNEVEN_MAX: f64 = 1.8;

/// The heatmap as the app draws it, a byte blend from `low` to `high` (`svg::blend`): how uneven its steps are,
/// largest over smallest in OKLab, and whether its lightness runs one way throughout.
fn heat_progression(low: u32, high: u32) -> (f64, bool) {
    let blend = |level: u32| {
        let channel = |shift: u32| (((low >> shift) & 0xff) * (255 - level) + ((high >> shift) & 0xff) * level) / 255;
        channel(16) << 16 | channel(8) << 8 | channel(0)
    };
    let points: Vec<[f64; 3]> = (0..=255).step_by(15).map(|level| oklab(blend(level))).collect();
    let steps: Vec<f64> = points.windows(2).map(|w| distance(w[0], w[1])).collect();
    let rising = points[points.len() - 1][0] >= points[0][0];
    let steady = points
        .windows(2)
        .all(|w| (w[1][0] >= w[0][0]) == rising || (w[1][0] - w[0][0]).abs() < 1e-3);
    let (most, least) = steps.iter().fold((0.0f64, f64::MAX), |(a, b), &s| (a.max(s), b.min(s)));
    (most / least.max(1e-9), steady)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (save, check) = (args.iter().any(|a| a == "--write"), args.iter().any(|a| a == "--check"));
    let only: Vec<&String> = args.iter().filter(|a| !a.starts_with("--")).collect();
    // The xtask package sits in tools/xtask/ of the repository.
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let inputs = inputs(&root);
    if let Some(unknown) = only.iter().find(|name| !inputs.contains_key(**name)) {
        eprintln!("assets/rule/theme-input.toml has no {unknown}");
        std::process::exit(1);
    }
    let wanted: Vec<(&String, &Input)> = inputs
        .iter()
        .filter(|(name, _)| only.is_empty() || only.contains(name))
        .collect();
    // Each theme on its own thread; the results print in order of name.
    #[expect(clippy::needless_collect, reason = "every thread starts before the first is waited for")]
    let results: Vec<_> = std::thread::scope(|scope| {
        let root = &root;
        let handles: Vec<_> = wanted
            .iter()
            .map(|&(_, input)| {
                scope.spawn(move || {
                    let rules = Rules::load(root, &input.waive);
                    let (colours, notes) = solve(&rules, input);
                    (rules, colours, notes)
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let (mut done, mut stale) = (vec![], 0);
    for (&(name, input), (rules, colours, notes)) in wanted.iter().zip(results) {
        let file_of = root.join("assets/theme").join(format!("{name}.toml"));
        let Some(colours) = colours else {
            println!("{name}: no palette");
            notes.iter().for_each(|note| println!("{note}"));
            continue;
        };
        let (uneven, steady) = heat_progression(colours[key("heat_low")], colours[key("heat_high")]);
        let broken = rules.failures(&colours.map(Some), input.family == Family::Light);
        let list: Vec<String> = KEYS
            .iter()
            .zip(colours)
            .map(|(key, colour)| format!("{key}={colour:06x}"))
            .collect();
        println!("{name:16} {}", list.join(" "));
        notes.iter().for_each(|note| println!("{note}"));
        if uneven > HEAT_UNEVEN_MAX || !steady {
            println!("  heatmap steps {uneven:.2}× uneven{}", if steady { "" } else { ", lightness turns back" });
        }
        if !broken.is_empty() {
            println!("  BROKEN {broken:?}");
            continue;
        }
        let text = file(name, &input.category, &colours);
        if check && std::fs::read_to_string(&file_of).ok().as_ref() != Some(&text) {
            println!("  assets/theme/{name}.toml differs");
            stale += 1;
        }
        done.push((file_of, text));
    }
    if done.len() < wanted.len() {
        eprintln!("nothing written: {} of {} themes meet the rules", done.len(), wanted.len());
        std::process::exit(1);
    }
    if check && stale > 0 {
        eprintln!("{stale} theme files are not what `cargo colours --write` gives");
        std::process::exit(1);
    }
    if save {
        // Every file beside its own first, so that a full disk leaves the old ones whole.
        for (path, text) in &done {
            std::fs::write(path.with_extension("new"), text).expect("the theme is written");
        }
        for (path, _) in &done {
            std::fs::rename(path.with_extension("new"), path).expect("the theme takes its place");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    #[test]
    fn a_palette_meets_the_rules_the_same_way_each_time() {
        let inputs = inputs(&root());
        for name in ["twilight-aurora", "grayscale"] {
            let input = &inputs[name];
            let rules = Rules::load(&root(), &input.waive);
            let (colours, notes) = solve(&rules, input);
            let colours = colours.unwrap_or_else(|| panic!("{name}: {notes:?}"));
            assert_eq!(
                rules.failures(&colours.map(Some), input.family == Family::Light),
                Vec::<String>::new(),
                "{name}"
            );
            assert_eq!((Some(colours), notes), solve(&rules, input), "{name}");
        }
    }

    #[test]
    fn colours_on_either_side_of_the_lightness_asked_for_are_tried_and_greys_stay_grey() {
        let marks = candidates(key("food"), (0.6, 0.1, 30.0), Family::Night, 0.2);
        assert!(marks.iter().any(|c| c.measure.lab[0] < 0.45) && marks.iter().any(|c| c.measure.lab[0] > 0.75));
        assert!(
            marks
                .windows(2)
                .all(|pair| pair[0].cost <= pair[1].cost && pair[0].colour != pair[1].colour)
        );
        let greys = candidates(key("food"), (0.6, 0.0, 30.0), Family::Single, 0.2);
        assert!(greys.iter().all(|c| rgb(c.colour).iter().all(|v| *v == rgb(c.colour)[0])));
    }

    #[test]
    fn rules_that_leave_no_palette_are_named() {
        let mut rules = Rules::load(&root(), &[]);
        rules.apart.push((key("snake_head"), key("snake_body"), 0.9));
        let (colours, notes) = solve(&rules, &inputs(&root())["twilight-aurora"]);
        assert!(colours.is_none());
        assert!(
            notes
                .iter()
                .any(|note| note.contains("snake_head") || note.contains("snake_body")),
            "{notes:?}"
        );
    }

    #[test]
    fn a_theme_file_holds_every_colour_in_order() {
        let text = file("ink-night", "night", &std::array::from_fn(|k| k as u32));
        let keys: Vec<&str> = text
            .lines()
            .filter_map(|line| line.strip_prefix("color_")?.split(' ').next())
            .collect();
        assert_eq!(keys, KEYS);
        assert!(text.starts_with("[metadata]\nname = \"ink_night\"\ncategory = \"night\"\n"));
    }
}
