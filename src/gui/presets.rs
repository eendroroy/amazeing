//! Named sets of settings, kept as TOML files in the user's configuration folder.

use crate::cli::ArgEffect;
use crate::engine::{DEFAULT_WEIGHT, MAX_WEIGHT};
use crate::file::write_bytes;
use crate::geometry::walls::{WALL_WIDTH, WALL_WIDTHS};
use crate::gui::effects::STRENGTHS;
use crate::gui::forms::{CreateForm, MAX_SIDE, SolveForm};
use crate::gui::lighting::Effects;
use crate::maze::UnitShape;
use clap::ValueEnum;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::str::FromStr;

/// Settings that are not part of the Create and Solve forms.
#[derive(Debug, Clone)]
pub(super) struct Look {
    pub(super) theme: String,
    pub(super) effects: Effects,
    /// How large and strong the effects are; 1 is as designed.
    pub(super) effect_strength: f32,
    pub(super) speed: f32,
    pub(super) perimeter: bool,
    pub(super) seam_marks: bool,
    pub(super) thin_walls: bool,
    pub(super) walls_only: bool,
    pub(super) wall_width: f32,
}

fn shown() -> bool {
    true
}

#[derive(Serialize, Deserialize)]
struct Preset {
    shape: String,
    rows: usize,
    cols: usize,
    generator: String,
    generator_heuristic: String,
    weighting: String,
    jumble: u32,
    extra_loops: usize,
    #[serde(default)]
    braid: u8,
    // Missing from presets saved before the setting.
    #[serde(default)]
    alternate_routes: u8,
    #[serde(default)]
    sparse: u8,
    #[serde(default)]
    terrain: u8,
    // Missing from presets saved before the setting.
    #[serde(default = "default_mix")]
    mix: u8,
    solver: String,
    solver_heuristic: String,
    // Missing from presets saved before weighted-a-star.
    #[serde(default = "default_weight")]
    solver_weight: f32,
    all_paths: bool,
    max_paths: usize,
    // Missing from presets saved before the setting.
    #[serde(default)]
    show_landmarks: bool,
    theme: String,
    effects: Vec<String>,
    // Missing from presets saved before effects had a strength.
    #[serde(default)]
    effect_strength: Option<f32>,
    speed: f32,
    perimeter: bool,
    // Missing from presets saved before wrapped grids: shown.
    #[serde(default = "shown")]
    seam_marks: bool,
    // Missing from presets saved before thin walls.
    #[serde(default)]
    thin_walls: bool,
    #[serde(default)]
    walls_only: bool,
    #[serde(default = "default_wall_width")]
    wall_width: f32,
    // Missing from presets saved before seeds.
    #[serde(default)]
    seed: u32,
    #[serde(default)]
    keep_seed: bool,
    #[serde(default)]
    heatmap: Option<String>,
    /// The difficulty new mazes are sought for; missing from presets saved before it, and for any.
    #[serde(default)]
    difficulty: Option<String>,
    /// Which edges of new grids join; missing from presets saved before it, and for none.
    #[serde(default)]
    wrap: Option<String>,
    /// Share of straight passages woven under; missing from presets saved before it.
    #[serde(default)]
    weave: u8,
    /// Floors of new grids; missing from presets saved before them, and for one.
    #[serde(default = "one")]
    floors: u8,
    /// Stairs between each floor and the next; missing from presets saved before them.
    #[serde(default = "one")]
    stairs: u8,
    /// The mask image itself, in hexadecimal, so a preset is complete on its own.
    #[serde(default)]
    mask_png: Option<String>,
    /// A built-in silhouette's name, or `text:` and the letters, used in place of a mask image.
    #[serde(default)]
    outline: Option<String>,
    /// How the halves of new mazes match; missing from presets saved before it, and for none.
    #[serde(default)]
    symmetry: Option<String>,
}

fn one() -> u8 {
    1
}

fn default_wall_width() -> f32 {
    WALL_WIDTH
}

fn default_mix() -> u8 {
    50
}

fn default_weight() -> f32 {
    DEFAULT_WEIGHT
}

/// Where presets live, if the environment names a home for them.
pub(super) fn folder() -> Option<PathBuf> {
    let set = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    let base = if cfg!(windows) {
        set("APPDATA")
    } else {
        set("XDG_CONFIG_HOME").or_else(|| set("HOME").map(|home| home.join(".config")))
    };
    Some(base?.join("amazeing").join("presets"))
}

/// Why a preset could not be saved or read; the window words it in the language shown.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum PresetError {
    /// A name with more than letters, digits, spaces, `-` and `_`.
    Name,
    /// The preset could not be written.
    Save { path: PathBuf, error: String },
    /// The mask image the form names could not be read.
    ReadMask { mask: String, error: String },
    /// The preset would not turn into TOML.
    Encode(String),
    /// The preset file could not be read.
    Read { path: PathBuf, error: String },
    /// The preset file was read and is wrong.
    Invalid { path: PathBuf, fault: Fault },
}

/// What is wrong inside a preset file.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Fault {
    /// Not TOML, a field of the wrong kind, or an unknown shape, in the reader's own words.
    Format(String),
    /// A name no choice has.
    UnknownValue(String),
    /// A mask that is not hex digits in pairs.
    MaskNotHex,
    /// An outline the app does not know.
    UnknownOutline(String),
    /// An effect the app does not know.
    UnknownEffect(String),
}

fn file(folder: &Path, name: &str) -> Result<PathBuf, PresetError> {
    let valid = |c: char| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_');
    if name.is_empty() || !name.chars().all(valid) {
        return Err(PresetError::Name);
    }
    Ok(folder.join(format!("{name}.toml")))
}

/// Names of the saved presets, sorted.
pub(super) fn list(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(folder)
        .into_iter()
        .flatten()
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter(|path| path.extension().is_some_and(|e| e == "toml"))
        .filter_map(|path| Some(path.file_stem()?.to_str()?.to_owned()))
        .collect();
    names.sort();
    names
}

pub(super) fn name_of(value: &impl ValueEnum) -> String {
    value.to_possible_value().expect("no value is hidden").get_name().to_owned()
}

pub(super) fn parse<T: ValueEnum>(value: &str) -> Result<T, Fault> {
    T::from_str(value, true).map_err(|_| Fault::UnknownValue(value.to_owned()))
}

pub(super) fn save(
    folder: &Path,
    name: &str,
    create: &CreateForm,
    solve: &SolveForm,
    look: &Look,
) -> Result<(), PresetError> {
    let path = file(folder, name)?;
    fs::create_dir_all(folder).map_err(|e| PresetError::Save {
        path: path.clone(),
        error: e.to_string(),
    })?;
    save_to(&path, create, solve, look)
}

fn to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn from_hex(text: &str) -> Result<Vec<u8>, Fault> {
    let invalid = || Fault::MaskNotHex;
    if !text.len().is_multiple_of(2) || !text.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(invalid());
    }
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&text[i..i + 2], 16).map_err(|_| invalid()))
        .collect()
}

/// Writes the settings, and the mask image if any, to one file.
pub(super) fn save_to(path: &Path, create: &CreateForm, solve: &SolveForm, look: &Look) -> Result<(), PresetError> {
    let mask = create.mask.trim();
    let mask_data = if mask.is_empty() {
        create.mask_data.clone()
    } else {
        Some(
            fs::read(mask)
                .map_err(|e| PresetError::ReadMask {
                    mask: mask.to_owned(),
                    error: e.to_string(),
                })?
                .into(),
        )
    };
    let preset = Preset {
        mask_png: mask_data.as_deref().map(to_hex),
        shape: create.shape.to_string(),
        rows: create.rows,
        cols: create.cols,
        generator: name_of(&create.generator),
        generator_heuristic: name_of(&create.heuristic),
        weighting: name_of(&create.direction),
        jumble: create.jumble,
        extra_loops: create.extra_cycles,
        braid: create.braid,
        alternate_routes: create.alternates,
        sparse: create.sparse,
        terrain: create.terrain,
        mix: create.mix,
        solver: name_of(&solve.solver),
        solver_heuristic: name_of(&solve.heuristic),
        solver_weight: solve.weight,
        all_paths: solve.all_paths,
        max_paths: solve.max_paths,
        show_landmarks: solve.show_landmarks,
        theme: look.theme.clone(),
        effects: look.effects.names().iter().map(name_of).collect(),
        effect_strength: Some(look.effect_strength),
        speed: look.speed,
        perimeter: look.perimeter,
        seam_marks: look.seam_marks,
        thin_walls: look.thin_walls,
        walls_only: look.walls_only,
        wall_width: look.wall_width,
        seed: create.seed,
        keep_seed: create.keep_seed,
        heatmap: solve.heatmap.as_ref().map(name_of),
        difficulty: create.difficulty.as_ref().map(name_of),
        wrap: (create.wrap != crate::maze::Wrap::None).then(|| name_of(&create.wrap)),
        weave: create.weave,
        floors: create.floors,
        stairs: create.stairs,
        outline: create.outline.as_ref().map(crate::engine::outline::Outline::stored),
        symmetry: (create.symmetry != crate::engine::Symmetry::None).then(|| name_of(&create.symmetry)),
    };
    let text = toml::to_string(&preset).map_err(|e| PresetError::Encode(e.to_string()))?;
    write_bytes(path, text.as_bytes()).map_err(|e| PresetError::Save {
        path: path.to_owned(),
        error: e.to_string(),
    })
}

/// Reads a preset. Nothing is changed by the caller unless the whole file is valid.
pub(super) fn load(folder: &Path, name: &str) -> Result<(CreateForm, SolveForm, Look), PresetError> {
    load_from(&file(folder, name)?)
}

pub(super) fn load_from(path: &Path) -> Result<(CreateForm, SolveForm, Look), PresetError> {
    let invalid = |fault: Fault| PresetError::Invalid { path: path.to_owned(), fault };
    let text = fs::read_to_string(path).map_err(|e| PresetError::Read {
        path: path.to_owned(),
        error: e.to_string(),
    })?;
    let preset: Preset = toml::from_str(&text).map_err(|e| invalid(Fault::Format(e.to_string())))?;

    let forms = || Ok((create_form(&preset)?, solve_form(&preset)?, look_of(&preset)?));
    forms().map_err(invalid)
}

fn create_form(preset: &Preset) -> Result<CreateForm, Fault> {
    Ok(CreateForm {
        shape: UnitShape::from_str(&preset.shape).map_err(Fault::Format)?,
        rows: preset.rows.clamp(1, MAX_SIDE),
        cols: preset.cols.clamp(1, MAX_SIDE),
        generator: parse(&preset.generator)?,
        heuristic: parse(&preset.generator_heuristic)?,
        direction: parse(&preset.weighting)?,
        jumble: preset.jumble,
        extra_cycles: preset.extra_loops,
        braid: preset.braid.min(100),
        alternates: preset.alternate_routes.min(10),
        sparse: preset.sparse.min(100),
        terrain: preset.terrain.min(50),
        mix: preset.mix.min(100),
        seed: preset.seed,
        keep_seed: preset.keep_seed,
        mask: String::new(),
        mask_data: preset.mask_png.as_deref().map(from_hex).transpose()?.map(Into::into),
        difficulty: preset.difficulty.as_deref().map(parse).transpose()?,
        wrap: preset.wrap.as_deref().map(parse).transpose()?.unwrap_or_default(),
        weave: preset.weave.min(100),
        floors: preset.floors.clamp(1, crate::maze::floors::MOST_FLOORS as u8),
        stairs: preset.stairs.clamp(1, 20),
        outline: preset
            .outline
            .as_deref()
            .map(|stored| {
                crate::engine::outline::Outline::from_stored(stored)
                    .ok_or_else(|| Fault::UnknownOutline(stored.to_owned()))
            })
            .transpose()?,
        symmetry: preset.symmetry.as_deref().map(parse).transpose()?.unwrap_or_default(),
    })
}

fn solve_form(preset: &Preset) -> Result<SolveForm, Fault> {
    Ok(SolveForm {
        solver: parse(&preset.solver)?,
        heuristic: parse(&preset.solver_heuristic)?,
        weight: if preset.solver_weight.is_finite() {
            preset.solver_weight.clamp(1.0, MAX_WEIGHT)
        } else {
            DEFAULT_WEIGHT
        },
        all_paths: preset.all_paths,
        max_paths: preset.max_paths.max(1),
        heatmap: preset.heatmap.as_deref().map(parse).transpose()?,
        show_landmarks: preset.show_landmarks,
    })
}

fn look_of(preset: &Preset) -> Result<Look, Fault> {
    // Only the current names: an effect that is gone fails the preset rather than vanish from it.
    let effects: Vec<ArgEffect> = preset
        .effects
        .iter()
        .map(|name| {
            ArgEffect::value_variants()
                .iter()
                .find(|effect| effect.to_string() == *name)
                .copied()
                .ok_or_else(|| Fault::UnknownEffect(name.clone()))
        })
        .collect::<Result<_, _>>()?;
    Ok(Look {
        theme: preset.theme.clone(),
        effects: Effects::from_names(&effects),
        effect_strength: preset
            .effect_strength
            .filter(|strength| STRENGTHS.contains(strength))
            .unwrap_or(1.0),
        speed: if preset.speed.is_finite() { preset.speed } else { 200.0 },
        perimeter: preset.perimeter,
        seam_marks: preset.seam_marks,
        thin_walls: preset.thin_walls,
        walls_only: preset.walls_only,
        wall_width: if WALL_WIDTHS.contains(&preset.wall_width) {
            preset.wall_width
        } else {
            WALL_WIDTH
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{GeneratorKind, HeatKind, SolverKind};
    use crate::gui::lighting::Along;

    #[test]
    #[expect(clippy::too_many_lines, reason = "one preset taken through every change")]
    fn presets_round_trip_and_reject_bad_input() {
        let folder = std::env::temp_dir().join(format!("amazeing-presets-{}", std::process::id()));
        assert!(list(&folder).is_empty());
        let create = CreateForm {
            shape: UnitShape::OctagonSquare,
            rows: 12,
            generator: GeneratorKind::AStar,
            braid: 40,
            sparse: 15,
            terrain: 20,
            mix: 80,
            difficulty: Some(crate::engine::Level::Hard),
            wrap: crate::maze::Wrap::Both,
            weave: 30,
            symmetry: crate::engine::Symmetry::HalfTurn,
            seed: u32::MAX,
            keep_seed: true,
            outline: Some(crate::engine::outline::Outline::Text("a=b".to_owned())),
            ..Default::default()
        };
        let solve = SolveForm {
            solver: SolverKind::GreedyBestFirst,
            weight: 3.5,
            all_paths: true,
            heatmap: Some(HeatKind::Distance),
            show_landmarks: true,
            ..Default::default()
        };
        let look = Look {
            theme: "parchment-night".to_owned(),
            effects: Effects {
                torch: true,
                ripple: false,
                along: Along {
                    trail: true,
                    transitions: true,
                    flow: true,
                    ..Along::default()
                },
                calm: true,
            },
            effect_strength: 1.5,
            speed: 50.0,
            perimeter: true,
            seam_marks: false,
            thin_walls: true,
            walls_only: true,
            wall_width: 6.5,
        };
        save(&folder, "my one", &create, &solve, &look).unwrap();
        assert_eq!(list(&folder), ["my one"]);

        let (create_read, solve_read, look_read) = load(&folder, "my one").unwrap();
        assert_eq!((create_read.shape, create_read.rows), (UnitShape::OctagonSquare, 12));
        assert_eq!((create_read.generator, create_read.braid), (GeneratorKind::AStar, 40));
        assert_eq!((create_read.sparse, create_read.mix), (15, 80));
        assert_eq!(create_read.terrain, 20);
        assert_eq!(create_read.outline, create.outline);
        assert_eq!(create_read.symmetry, create.symmetry);
        assert_eq!((solve_read.heatmap, solve_read.weight), (Some(HeatKind::Distance), 3.5));
        assert!(solve_read.show_landmarks);
        assert_eq!((create_read.seed, create_read.keep_seed), (u32::MAX, true));

        let saved = fs::read_to_string(folder.join("my one.toml")).unwrap();
        let old: String = saved
            .lines()
            .filter(|l| {
                !l.contains("seed")
                    && !l.contains("weight =")
                    && !l.contains("thin_walls")
                    && !l.contains("wall_width")
                    && !l.contains("walls_only")
            })
            .map(|l| format!("{l}\n"))
            .collect();
        fs::write(folder.join("old.toml"), old).unwrap();
        let (create_old, solve_old, look_old) = load(&folder, "old").unwrap();
        assert!(look_read.thin_walls && !look_old.thin_walls);
        assert!(look_read.walls_only && !look_old.walls_only);
        assert_eq!((look_read.wall_width, look_old.wall_width), (6.5, WALL_WIDTH));
        assert_eq!(solve_old.weight, DEFAULT_WEIGHT);
        assert_eq!((create_old.seed, create_old.keep_seed), (0, false));
        assert_eq!((solve_read.solver, solve_read.all_paths), (SolverKind::GreedyBestFirst, true));
        assert_eq!((look_read.theme.as_str(), look_read.speed, look_read.perimeter), ("parchment-night", 50.0, true));
        assert!(!look_read.seam_marks, "hidden seam marks are kept");
        assert_eq!(look_read.effects, look.effects);
        assert!(
            saved.contains("effects = [\"torch\", \"trail\", \"cell-transitions\", \"flow\", \"calm\"]"),
            "{saved}"
        );
        let with_effects = |names: &str| -> String {
            saved
                .lines()
                .map(|l| {
                    if l.starts_with("effects =") {
                        format!("effects = {names}\n")
                    } else {
                        format!("{l}\n")
                    }
                })
                .collect()
        };
        fs::write(folder.join("renamed.toml"), with_effects(r#"["torch", "ripple", "frontier"]"#)).unwrap();
        let effects = load(&folder, "renamed").unwrap().2.effects;
        assert!(effects.torch && effects.ripple && effects.along.frontier && !effects.calm);
        assert!(!effects.along.transitions, "a preset without cell-transitions leaves it off");
        for gone in ["glow", "magnify", "ripple-colour", "ripple-shape", "fish-eye", "gravity-well", "t"] {
            fs::write(folder.join("renamed.toml"), with_effects(&format!("[\"torch\", \"{gone}\"]"))).unwrap();
            let Err(error) = load(&folder, "renamed") else { panic!("{gone} loaded") };
            assert!(
                matches!(&error, PresetError::Invalid { fault: Fault::UnknownEffect(name), .. } if name == gone),
                "{error:?}"
            );
        }
        assert_eq!(look_read.effect_strength, look.effect_strength);

        let mask = folder.join("mask.png");
        image::RgbaImage::from_pixel(2, 2, image::Rgba([0, 0, 0, 255]))
            .save(&mask)
            .unwrap();
        let with_mask = CreateForm {
            mask: mask.display().to_string(),
            ..Default::default()
        };
        save(&folder, "masked", &with_mask, &solve, &look).unwrap();
        fs::remove_file(&mask).unwrap();
        let (carried, ..) = load(&folder, "masked").unwrap();
        assert_eq!(carried.mask_image().unwrap().unwrap().dimensions(), (2, 2));
        assert!(save(&folder, "gone", &with_mask, &solve, &look).is_err());
        assert!(from_hex("abc").is_err() && from_hex("zz").is_err());
        assert_eq!(from_hex(&to_hex(&[0, 15, 255])).unwrap(), [0, 15, 255]);
        fs::remove_file(folder.join("masked.toml")).unwrap();

        for name in ["", "../up", "a/b", "dot."] {
            assert!(save(&folder, name, &create, &solve, &look).is_err(), "{name}");
        }
        fs::write(folder.join("broken.toml"), "shape = 'circle'").unwrap();
        assert!(load(&folder, "broken").is_err());
        fs::remove_dir_all(folder).unwrap();
    }
}
