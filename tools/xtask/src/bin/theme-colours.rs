//! Derives every built-in theme's colours from one formula, in OKLCH.
//!
//! Usage: `cargo colours [--write] [THEME...]`
//!
//! The formula, in short:
//! - Large areas (background, walls, passages, visited cells, perimeter) are near-neutral: a theme's own tint at
//!   low chroma, so the marks on them stand out (saturated marks on a desaturated ground).
//! - Marks share one lightness and one chroma per family, so they read as one set, and differ by hue; each theme
//!   keeps the hues of its own identity (its path, ends, search, mud and water).
//! - The snake and the food take the two hues furthest from the path, the search and the passages, across the
//!   wheel from each other. The body, pale, turns 50° from the head and the tail, vivid, 95°, away from the food;
//!   the head stands apart from both.
//! - Every colour is placed in order, as close to its target lightness and chroma as the rules in
//!   `assets/rule/theme.toml` allow (the same file the tests read).
//!
//! Without --write it prints each theme's colours and any rule it could not meet.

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

fn hue(c: u32) -> f64 {
    let [_, a, b] = oklab(c);
    b.atan2(a).to_degrees().rem_euclid(360.0)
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

fn hue_gap(a: f64, b: f64) -> f64 {
    let d = (a - b).abs() % 360.0;
    d.min(360.0 - d)
}

// ---- the rules, from assets/rule/theme.toml (the tests read the same file) ---------------------------------

const KEYS: [&str; 18] = [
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
];
/// Placed after the colours they are measured against, so each rule is checked as soon as both ends are known.
const ORDER: [&str; 18] = [
    "bg",
    "block",
    "visiting_peak",
    "open",
    "visiting",
    "traversed",
    "perimeter",
    "path",
    "source",
    "destination",
    "mud",
    "water",
    "heat_low",
    "heat_high",
    "snake_head",
    "snake_body",
    "snake_tail",
    "food",
];

#[derive(Deserialize)]
struct RulesFile {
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
    goals: BTreeMap<String, f64>,
    #[serde(default)]
    colour_blind: BTreeMap<String, f64>,
}

/// Colours are indexed by their place in `KEYS`.
type Pair = (usize, usize, f64);

struct Rules {
    large: Vec<usize>,
    ratio: Vec<Pair>,
    apart: Vec<Pair>,
    either: Vec<(usize, usize, f64, f64)>,
    goals: Vec<Pair>,
    colour_blind: Vec<Pair>,
    max_chroma: [f64; 18],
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
    fn load(root: &Path) -> Self {
        let text = std::fs::read_to_string(root.join("assets/rule/theme.toml")).expect("assets/rule/theme.toml");
        let f: RulesFile = toml::from_str(&text).expect("assets/rule/theme.toml parses");
        let large: Vec<usize> = f.large.iter().map(|k| key(k)).collect();
        let pairs = |map: &BTreeMap<String, f64>, sep| {
            map.iter()
                .map(|(p, &v)| {
                    let (a, b) = split(p, sep);
                    (a, b, v)
                })
                .collect()
        };
        let mut max_chroma = [f.chroma.marks_max; 18];
        for &k in &large {
            max_chroma[k] = f.chroma.large_max;
        }
        Rules {
            ratio: pairs(&f.ratio, '/'),
            apart: pairs(&f.apart, '~'),
            either: f
                .either
                .iter()
                .map(|(p, &(r, d))| {
                    let (a, b) = split(p, '/');
                    (a, b, r, d)
                })
                .collect(),
            goals: pairs(&f.generator.goals, '~'),
            colour_blind: pairs(&f.generator.colour_blind, '~'),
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
    fn failures(&self, colours: &[Option<u32>; 18], light: bool) -> Vec<String> {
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

#[derive(Clone, Copy, PartialEq)]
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
fn lightness(family: Family) -> [f64; 18] {
    //                 bg    block  open   visit  peak  path  source dest  trav  perim mud   water hlow  hhigh
    //                 shead sbody  stail  food
    match family {
        Family::Night => [
            0.09, 0.22, 0.645, 0.84, 1.0, 0.84, 0.84, 0.84, 0.41, 0.58, 0.55, 0.55, 0.52, 0.86, 0.78, 0.93, 0.80, 0.80,
        ],
        Family::Contrast => [
            0.15, 0.25, 0.90, 0.70, 0.52, 0.52, 0.64, 0.72, 0.75, 0.70, 0.60, 0.60, 0.54, 0.92, 0.46, 0.60, 0.38, 0.50,
        ],
        Family::Neon => [
            0.09, 0.22, 0.66, 0.82, 1.0, 0.88, 0.86, 0.80, 0.37, 0.88, 0.55, 0.55, 0.52, 0.86, 0.82, 0.95, 0.80, 0.84,
        ],
        Family::Light => [
            0.86, 0.25, 0.97, 0.68, 0.46, 0.50, 0.54, 0.54, 0.81, 0.46, 0.68, 0.70, 0.88, 0.50, 0.44, 0.58, 0.36, 0.52,
        ],
        Family::Single => [
            0.15, 0.25, 0.90, 0.68, 0.44, 0.34, 0.58, 0.26, 0.62, 0.69, 0.81, 0.58, 0.52, 0.97, 0.44, 0.62, 0.30, 0.50,
        ],
    }
}

/// Family, mark chroma, ground chroma.
fn family(name: &str) -> (Family, f64, f64) {
    match name {
        "twilight-aurora" | "ocean-night" | "ember-night" => (Family::Night, 0.13, 0.045),
        "parchment-night" => (Family::Night, 0.12, 0.025),
        "fjord" => (Family::Night, 0.10, 0.045),
        "safe-night" => (Family::Night, 0.13, 0.03),
        "high-contrast" => (Family::Contrast, 0.15, 0.0),
        "contrast-ember" => (Family::Contrast, 0.18, 0.0),
        "contrast-neon" => (Family::Neon, 0.19, 0.0),
        "ink-night" => (Family::Night, 0.10, 0.0),
        "slate-ink" => (Family::Night, 0.10, 0.015),
        "paper-day" => (Family::Light, 0.16, 0.012),
        "linen-day" => (Family::Light, 0.17, 0.012),
        "grayscale" => (Family::Single, 0.0, 0.0),
        _ if name.ends_with("-biased") => (Family::Single, 0.14, 0.03),
        _ => panic!("{name}: add it to `family` in tools/xtask/src/bin/theme-colours.rs"),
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

fn load(path: &Path) -> [u32; 18] {
    let text = std::fs::read_to_string(path).unwrap();
    let mut old = [None; 18];
    for line in text.lines() {
        let Some((k, v)) = line.split_once('=') else { continue };
        let Some(k) = k.trim().strip_prefix("color_") else { continue };
        let Some(hex) = v.split('#').next().unwrap().trim().strip_prefix("0x") else {
            continue;
        };
        if let Some(i) = KEYS.iter().position(|key| *key == k) {
            old[i] = Some(u32::from_str_radix(hex, 16).unwrap());
        }
    }
    if old[key("snake_tail")].is_none() {
        old[key("snake_tail")] = old[key("snake_body")];
    }
    old.map(|c| c.unwrap_or_else(|| panic!("{}: a colour is missing", path.display())))
}

/// The two hues furthest from both the path and the passages: the snake takes one, the food the other, so they
/// face each other across the wheel. Body and tail turn away from the food.
fn snake_hues(old: &[u32; 18]) -> [f64; 4] {
    let mut taken = vec![hue(old[key("path")]), hue(old[key("visiting")])];
    if chroma(old[key("open")]) > 0.01 {
        taken.push(hue(old[key("open")]));
    }
    let gap = |h: f64| taken.iter().map(|&t| hue_gap(h, t)).fold(f64::MAX, f64::min);
    // The first of equals, as Python's max() keeps.
    let best = |hues: &mut dyn Iterator<Item = f64>| {
        hues.fold(None, |m: Option<f64>, h| match m {
            Some(m) if gap(h) <= gap(m) => Some(m),
            _ => Some(h),
        })
        .unwrap()
    };
    let wheel = || (0..360).step_by(5).map(f64::from);
    let first = best(&mut wheel());
    let second = best(&mut wheel().filter(|&h| hue_gap(h, first) >= 90.0));
    // The snake takes the cooler of the two, for calm motion over warm food; ties go to the first.
    let (head, food) = if hue_gap(second, 230.0) < hue_gap(first, 230.0) {
        (second, first)
    } else {
        (first, second)
    };
    let turn = if hue_gap(head + 50.0, food) > hue_gap(head - 50.0, food) {
        1.0
    } else {
        -1.0
    };
    [head, (head + turn * 50.0).rem_euclid(360.0), (head + turn * 95.0).rem_euclid(360.0), food]
}

/// Each colour's wanted lightness, chroma and hue.
fn targets(name: &str, old: &[u32; 18]) -> (Family, [(f64, f64, f64); 18]) {
    let (family, mark_c, ground_c) = family(name);
    let lightness = lightness(family);
    let mut hues = old.map(hue);
    let snake = [key("snake_head"), key("snake_body"), key("snake_tail"), key("food")];
    // Neutral ground: every large area takes the passages' hue.
    for k in 0..18 {
        if ground(k).is_some() {
            hues[k] = hues[key("open")];
        }
    }
    if family == Family::Single && name != "grayscale" {
        let block = old[key("block")];
        let theme_hue = if chroma(block) > 0.03 { hue(block) } else { hues[key("open")] };
        hues = [theme_hue; 18];
    } else {
        for (k, h) in snake.into_iter().zip(snake_hues(old)) {
            hues[k] = h;
        }
    }
    if name == "safe-night" {
        // Red-green safe: blue and orange snake, yellow food.
        for (k, h) in snake.into_iter().zip([250.0, 215.0, 285.0, 85.0]) {
            hues[k] = h;
        }
    }
    // Cells a search has finished take a tint of the theme's search colour, so each theme's search looks its own.
    let traversed = key("traversed");
    if family != Family::Single {
        hues[traversed] = hues[key("visiting")];
    }
    let mut out = [(0.0, 0.0, 0.0); 18];
    for k in 0..18 {
        let mut c = match (ground(k), KEYS[k]) {
            (Some(share), _) => ground_c * share,
            (_, "visiting_peak") => {
                if matches!(family, Family::Night | Family::Neon) {
                    0.0
                } else {
                    mark_c
                }
            }
            // Ink keeps its grey ground for finished cells too; that grey is its own look.
            (_, "traversed") if name == "ink-night" => 0.0,
            (_, "traversed") => ground_c.max(mark_c * 0.55),
            (_, "mud" | "water" | "heat_low" | "heat_high") => mark_c * 0.8,
            (_, "snake_head" | "snake_tail") => (mark_c + 0.03).min(0.19),
            (_, "snake_body") => mark_c * 0.5,
            _ => mark_c,
        };
        if family == Family::Single && ground(k).is_none() {
            c = chroma(old[k]); // single-hue themes tell their marks apart by lightness and chroma, as before
        }
        out[k] = (lightness[k], c, hues[k]);
    }
    (family, out)
}

/// Python's `round(x, 3)`, near enough for steps of 0.005.
fn round3(x: f64) -> f64 {
    (x * 1000.0).round_ties_even() / 1000.0
}

/// The lightnesses `dl` steps either side of `l0`, darker first.
/// Lightness step of the search: fine enough to land in the narrow luminance band a white peak leaves the
/// search colour of a night theme (visiting/open against visiting_peak/visiting).
const STEP_L: f64 = 0.0025;

fn lightness_pair(l0: f64, dl: u32) -> Vec<f64> {
    let (lo, hi) = (l0 - dl as f64 * STEP_L, l0 + dl as f64 * STEP_L);
    if lo == hi { vec![lo] } else { vec![lo, hi] }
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
enum Check {
    RatioMin(usize, usize, f64),
    RatioMax(usize, usize, f64),
    Apart(usize, usize, f64, bool),
    /// A goal: apart by this much however colour-blind the viewer.
    ApartDeficient(usize, usize, f64),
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
            Check::RatioMin(a, b, _)
            | Check::RatioMax(a, b, _)
            | Check::Apart(a, b, ..)
            | Check::ApartDeficient(a, b, _)
            | Check::Either(a, b, ..) => (a, Some(b)),
            Check::ChromaMax(k, _)
            | Check::LuminanceMax(k, _)
            | Check::LuminanceMin(k, _)
            | Check::LightnessMax(k, _)
            | Check::LightnessMin(k, _) => (k, None),
        }
    }

    /// Whether the rule holds; `m` gives each colour's measure.
    fn holds(&self, m: &impl Fn(usize) -> Measure, goals: bool) -> bool {
        match *self {
            Check::RatioMin(a, b, min) => ratio_of(&m(a), &m(b)) >= min,
            Check::RatioMax(a, b, max) => ratio_of(&m(a), &m(b)) <= max,
            Check::Apart(a, b, min, goal) => (goal && !goals) || apart_of(&m(a), &m(b)) >= min,
            Check::ApartDeficient(a, b, min) => !goals || apart_deficient(&m(a).deficient, &m(b).deficient) >= min,
            Check::Either(a, b, min, far) => {
                let (x, y) = (m(a), m(b));
                ratio_of(&x, &y) >= min || apart_of(&x, &y) >= far
            }
            Check::ChromaMax(k, max) => m(k).chroma() <= max,
            Check::LuminanceMax(k, max) => m(k).luminance <= max,
            Check::LuminanceMin(k, min) => m(k).luminance >= min,
            Check::LightnessMax(k, max) => m(k).lab[0] <= max,
            Check::LightnessMin(k, min) => m(k).lab[0] >= min,
        }
    }
}

/// Every rule of `rules` for a dark or light theme, with the strict margins, as `failures(strict=true)` has them.
fn strict_checks(rules: &Rules, light: bool) -> Vec<Check> {
    let (mr, ma) = (rules.margin_ratio, rules.margin_apart);
    let mut out = Vec::new();
    for &(a, b, least) in &rules.ratio {
        out.push(Check::RatioMin(a, b, least * mr));
    }
    for &(a, b, least) in &rules.apart {
        out.push(Check::Apart(a, b, least + ma, false));
    }
    for &(a, b, least) in &rules.goals {
        out.push(Check::Apart(a, b, least + ma, true));
    }
    for &(a, b, least) in &rules.colour_blind {
        out.push(Check::ApartDeficient(a, b, least + ma));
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

/// The luminances `k` may take beside the colours already placed, as a union of ranges, from the rules that
/// depend on luminance alone. Empty when no colour of any hue can be placed. Widened by a hair, so a range that
/// is really empty is never reported as open, and an open one never as empty.
fn luminance_room(checks: &[Check], k: usize, placed: &[Option<Measure>; 18]) -> (Vec<(f64, f64)>, Vec<String>) {
    const HAIR: f64 = 1e-9;
    let mut room = vec![(0.0, 1.0)];
    let mut why = Vec::new();
    let intersect = |room: &[(f64, f64)], allowed: &[(f64, f64)]| -> Vec<(f64, f64)> {
        let mut out = Vec::new();
        for &(a, b) in room {
            for &(c, d) in allowed {
                let (lo, hi) = (a.max(c - HAIR), b.min(d + HAIR));
                if lo <= hi {
                    out.push((lo, hi));
                }
            }
        }
        out
    };
    for check in checks {
        let (a, b) = check.keys();
        let other = match b {
            Some(b) if a == k => placed[b],
            Some(b) if b == k => placed[a],
            None if a == k => None,
            _ => continue,
        };
        let allowed: Vec<(f64, f64)> = match (check, other) {
            (Check::RatioMin(.., min), Some(o)) => {
                let y = o.luminance + 0.05;
                vec![(0.0, y / min - 0.05), (min * y - 0.05, 1.0)]
            }
            (Check::RatioMax(.., max), Some(o)) => {
                let y = o.luminance + 0.05;
                vec![(y / max - 0.05, max * y - 0.05)]
            }
            (Check::LuminanceMax(_, max), None) => vec![(0.0, *max)],
            (Check::LuminanceMin(_, min), None) => vec![(*min, 1.0)],
            _ => continue,
        };
        let narrowed = intersect(&room, &allowed);
        if narrowed.len() < room.len() || narrowed.iter().zip(&room).any(|(n, r)| n != r) {
            let ranges: Vec<String> = allowed
                .iter()
                .filter(|(lo, hi)| lo <= hi)
                .map(|(lo, hi)| format!("{lo:.3}–{hi:.3}"))
                .collect();
            let rule = match (b, check) {
                (Some(b), Check::RatioMax(..)) => format!("{}/{} at most", KEYS[a], KEYS[b]),
                (Some(b), _) => format!("{}/{}", KEYS[a], KEYS[b]),
                (None, _) => format!("{} luminance", KEYS[a]),
            };
            why.push(format!("{rule} allows {}", ranges.join(" or ")));
        }
        room = narrowed;
    }
    (room, why)
}

/// The colour for `k` nearest its target that keeps every rule with the colours already placed.
fn place(
    checks: &[Check],
    placed: &[Option<Measure>; 18],
    k: usize,
    want: (f64, f64, f64),
    family: Family,
    goals: bool,
) -> Option<u32> {
    // Rules among the colours already placed hold or fail whatever `k` is; when one fails, nothing passes.
    let present = |i: usize| placed[i].is_some();
    let others_hold = checks
        .iter()
        .filter(|c| {
            let (a, b) = c.keys();
            a != k && b != Some(k) && present(a) && b.is_none_or(present)
        })
        .all(|c| c.holds(&|i| placed[i].unwrap(), goals));
    if !others_hold {
        return None;
    }
    // Only the rules that name `k`, with every other colour they name placed, can still fail.
    let mine: Vec<&Check> = checks
        .iter()
        .filter(|c| {
            let (a, b) = c.keys();
            (a == k && b.is_none_or(present)) || (b == Some(k) && present(a))
        })
        .collect();
    let (l0, c0, h0) = want;
    let mut best: Option<(f64, u32)> = None;
    // Marks may turn a little on the wheel before they give up lightness or chroma.
    let turns: &[f64] = if ground(k).is_some() || family == Family::Single {
        &[0.0]
    } else {
        &[0.0, 5.0, -5.0, 10.0, -10.0, 15.0, -15.0, 20.0, -20.0]
    };
    for &turn in turns {
        let h = (h0 + turn).rem_euclid(360.0);
        for dl in 0..=(0.5 / STEP_L) as u32 {
            let cost_l = dl as f64 * STEP_L + turn.abs() * 0.002;
            if best.is_some_and(|(b, _)| cost_l >= b) {
                break;
            }
            for l in lightness_pair(l0, dl) {
                if !(0.0..=1.0).contains(&l) {
                    continue;
                }
                let mut c = c0;
                while c >= 0.0 {
                    let cost = cost_l + 1.5 * (c0 - c);
                    if best.is_some_and(|(b, _)| cost >= b) {
                        break;
                    }
                    if let Some(col) = oklch(l, c, h) {
                        let trial = Measure::of(col);
                        let m = |i: usize| if i == k { trial } else { placed[i].unwrap() };
                        if mine.iter().all(|check| check.holds(&m, goals)) {
                            best = Some((cost, col));
                            break;
                        }
                    }
                    c = round3(c - 0.005);
                }
            }
        }
    }
    best.map(|(_, c)| c)
}

/// The theme's colours in the order they were placed, and what to tell the user.
fn solve(rules: &Rules, name: &str, old: &[u32; 18]) -> (Vec<(usize, u32)>, Vec<String>) {
    let (family, want) = targets(name, old);
    let checks = strict_checks(rules, family == Family::Light);
    let mut order: Vec<usize> = ORDER.iter().map(|k| key(k)).collect();
    if family == Family::Single {
        // One hue leaves only lightness, so the path claims its place before the newest cells do.
        let first = ["bg", "block", "open", "path"].map(key);
        order = first
            .iter()
            .copied()
            .chain(order.into_iter().filter(|k| !first.contains(k)))
            .collect();
        // Food before the body and tail, which may sit near each other when lightness runs short.
        let last = ["snake_body", "snake_tail"].map(key);
        order = order.into_iter().filter(|k| !last.contains(k)).chain(last).collect();
    }
    let mut placed = [None; 18];
    let mut out = Vec::new();
    let mut notes = Vec::new();
    let mut stuck = false;
    for k in order {
        // Rules on luminance alone can rule out every colour before any is tried.
        let (room, why) = luminance_room(&checks, k, &placed);
        let colour = if room.is_empty() {
            notes.push(format!("  {name}: no {} meets the rules; kept the old one", KEYS[k]));
            if !stuck {
                notes.push(format!("    no luminance fits: {}", why.join("; ")));
            }
            stuck = true;
            old[k]
        } else {
            place(&checks, &placed, k, want[k], family, true)
                .or_else(|| place(&checks, &placed, k, want[k], family, false))
                .unwrap_or_else(|| {
                    notes.push(format!("  {name}: no {} meets the rules; kept the old one", KEYS[k]));
                    stuck = true;
                    old[k]
                })
        };
        placed[k] = Some(Measure::of(colour));
        out.push((k, colour));
    }
    (out, notes)
}

fn write(path: &Path, colours: &[(usize, u32)]) {
    let mut lines: Vec<String> = std::fs::read_to_string(path).unwrap().lines().map(String::from).collect();
    let find = |lines: &[String], k: &str| {
        lines.iter().position(|line| {
            line.strip_prefix(&format!("color_{k}"))
                .is_some_and(|rest| rest.trim_start().starts_with('='))
        })
    };
    for &(k, v) in colours {
        let line = format!("color_{} = 0x{v:06x}", KEYS[k]);
        match find(&lines, KEYS[k]) {
            Some(i) => lines[i] = line,
            None if KEYS[k] == "snake_tail" => {
                let i = find(&lines, "snake_body").expect("snake_body");
                lines.insert(i + 1, line);
            }
            None => panic!("{}: no color_{}", path.display(), KEYS[k]),
        }
    }
    std::fs::write(path, lines.join("\n") + "\n").unwrap();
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
    let save = args.iter().any(|a| a == "--write");
    let only: Vec<&String> = args.iter().filter(|a| !a.starts_with("--")).collect();
    // The xtask package sits in tools/xtask/ of the repository.
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let rules = Rules::load(&root);
    let themes = root.join("assets/theme");
    let mut files: Vec<PathBuf> = std::fs::read_dir(&themes).unwrap().map(|e| e.unwrap().path()).collect();
    files.retain(|path| path.extension().is_some_and(|e| e == "toml"));
    files.retain(|path| only.is_empty() || only.iter().any(|o| **o == *path.file_stem().unwrap().to_string_lossy()));
    files.sort();
    // Each theme on its own thread; the results print in file order.
    #[expect(clippy::needless_collect, reason = "every thread starts before the first is waited for")]
    let results: Vec<_> = std::thread::scope(|scope| {
        let handles: Vec<_> = files
            .iter()
            .map(|path| {
                let rules = &rules;
                scope.spawn(move || {
                    let name = path.file_stem().unwrap().to_string_lossy().into_owned();
                    let (placed, notes) = solve(rules, &name, &load(path));
                    (name, placed, notes)
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });
    for (path, (name, placed, notes)) in files.iter().zip(results) {
        for note in notes {
            eprintln!("{note}");
        }
        let mut colours = [None; 18];
        for &(k, c) in &placed {
            colours[k] = Some(c);
        }
        if let (Some(low), Some(high)) = (colours[key("heat_low")], colours[key("heat_high")]) {
            let (uneven, steady) = heat_progression(low, high);
            if uneven > HEAT_UNEVEN_MAX || !steady {
                eprintln!(
                    "  {name}: heatmap steps {uneven:.2}× uneven{}",
                    if steady { "" } else { ", lightness turns back" }
                );
            }
        }
        // Goals are wishes: say which are missed, so a theme hard for colour-blind eyes is known.
        for &(a, b, least) in &rules.colour_blind {
            if let (Some(x), Some(y)) = (colours[a], colours[b]) {
                let gap = apart_deficient(&oklab_deficient(x), &oklab_deficient(y));
                if gap < least {
                    eprintln!("  {name}: {}~{} {gap:.3} apart for colour-blind eyes, under {least}", KEYS[a], KEYS[b]);
                }
            }
        }
        let broken = rules.failures(&colours, family(&name).0 == Family::Light);
        let list: Vec<String> = placed.iter().map(|&(k, v)| format!("{}={v:06x}", KEYS[k])).collect();
        let broken = if broken.is_empty() {
            String::new()
        } else {
            format!("  BROKEN {broken:?}")
        };
        println!("{name:16} {}{broken}", list.join(" "));
        if save {
            write(path, &placed);
        }
    }
}
