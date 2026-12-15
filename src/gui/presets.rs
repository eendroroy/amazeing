//! Named sets of settings, kept as TOML files in the user's configuration folder.

use crate::cli::ArgEffect;
use crate::engine::{
    DEFAULT_WEIGHT, Detail, MAX_WEIGHT, MOST_WIDEN, MapKind, MapPoint, MapSettings, PickGround, RoadStyle,
};
use crate::file::write_bytes;
use crate::geometry::walls::{WALL_WIDTH, WALL_WIDTHS};
use crate::gui::effects::STRENGTHS;
use crate::gui::forms::{CreateForm, MAX_SIDE, SolveForm};
use crate::gui::lighting::Effects;
use crate::gui::map_form::{MapForm, Source};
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
    pub(super) thin_walls: bool,
    pub(super) wall_width: f32,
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
    theme: String,
    effects: Vec<String>,
    // Missing from presets saved before effects had a strength.
    #[serde(default)]
    effect_strength: Option<f32>,
    speed: f32,
    perimeter: bool,
    // Missing from presets saved before thin walls.
    #[serde(default)]
    thin_walls: bool,
    #[serde(default = "default_wall_width")]
    wall_width: f32,
    // Missing from presets saved before seeds.
    #[serde(default)]
    seed: u32,
    #[serde(default)]
    keep_seed: bool,
    #[serde(default)]
    heatmap: Option<String>,
    /// The mask image itself, in hexadecimal, so a preset is complete on its own.
    #[serde(default)]
    mask_png: Option<String>,
    /// The Map side of Build, with its picture; missing from presets saved before it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    map: Option<MapPreset>,
}

#[derive(Serialize, Deserialize)]
struct MapPreset {
    on: bool,
    kind: MapKind,
    road_style: RoadStyle,
    /// Road colours, as presets before tune points kept them; read, never written.
    #[serde(default, skip_serializing)]
    road_colors: Vec<[u8; 3]>,
    /// Points picked in Tune.
    #[serde(default)]
    points: Vec<MapPoint>,
    #[serde(default)]
    detail: Detail,
    tolerance: u8,
    coverage: u8,
    #[serde(default)]
    widen: u8,
    /// Whether the picture shows under the maze.
    #[serde(default = "shown")]
    under: bool,
    water: bool,
    parks: bool,
    #[serde(default)]
    name: String,
    /// The picture itself, in hexadecimal.
    #[serde(default)]
    picture: Option<String>,
    /// Where the map comes from.
    #[serde(default)]
    source: Source,
    /// The OpenStreetMap place and area; the data is fetched again.
    #[serde(default)]
    osm_place: String,
    #[serde(default)]
    osm_bbox: String,
}

fn shown() -> bool {
    true
}

impl MapPreset {
    fn of(map: &MapForm) -> Option<Self> {
        let settings = &map.settings;
        // Nothing to keep for a form never used.
        let osm_used = map.source == Source::Osm || !map.osm.bbox.is_empty();
        (map.on || map.data.is_some() || osm_used || *settings != MapSettings::default()).then(|| Self {
            on: map.on,
            // The outline Generate cuts, if any.
            kind: map.outline.unwrap_or_default(),
            road_style: settings.style,
            road_colors: vec![],
            points: settings.points.clone(),
            detail: settings.detail,
            tolerance: settings.tolerance,
            coverage: settings.coverage,
            widen: settings.widen,
            under: map.under,
            water: settings.water,
            parks: settings.parks,
            name: map.name.clone(),
            picture: map.data.as_deref().map(to_hex),
            source: map.source,
            osm_place: map.osm.place.clone(),
            osm_bbox: map.osm.bbox.clone(),
        })
    }

    fn form(self) -> Result<MapForm, String> {
        let mut map = MapForm::default();
        map.on = self.on;
        map.outline = self.kind.carves().then_some(self.kind);
        map.under = self.under;
        map.settings = MapSettings {
            kind: MapKind::Streets,
            style: self.road_style,
            detail: self.detail,
            points: self
                .road_colors
                .into_iter()
                .map(|color| MapPoint {
                    ground: PickGround::Road,
                    at: None,
                    color,
                })
                .chain(self.points)
                .collect(),
            tolerance: self.tolerance,
            coverage: self.coverage.clamp(1, 100),
            widen: self.widen.min(MOST_WIDEN),
            water: self.water,
            parks: self.parks,
        };
        if let Some(picture) = self.picture {
            map.set_picture(&self.name, from_hex(&picture)?)?;
        }
        map.source = self.source;
        (map.osm.place, map.osm.bbox) = (self.osm_place, self.osm_bbox);
        Ok(map)
    }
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

fn file(folder: &Path, name: &str) -> Result<PathBuf, String> {
    let valid = |c: char| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_');
    if name.is_empty() || !name.chars().all(valid) {
        return Err("A preset name may use letters, digits, spaces, '-' and '_'.".to_owned());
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

pub(super) fn parse<T: ValueEnum>(value: &str) -> Result<T, String> {
    T::from_str(value, true).map_err(|_| format!("unknown value '{value}'"))
}

pub(super) fn save(
    folder: &Path,
    name: &str,
    create: &CreateForm,
    solve: &SolveForm,
    look: &Look,
) -> Result<(), String> {
    let path = file(folder, name)?;
    fs::create_dir_all(folder).map_err(|e| format!("could not save '{}': {e}", path.display()))?;
    save_to(&path, create, solve, look)
}

fn to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn from_hex(text: &str) -> Result<Vec<u8>, String> {
    let invalid = || "a picture is not hexadecimal".to_owned();
    if !text.len().is_multiple_of(2) || !text.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(invalid());
    }
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&text[i..i + 2], 16).map_err(|_| invalid()))
        .collect()
}

/// Writes the settings, and the mask image if any, to one file.
pub(super) fn save_to(path: &Path, create: &CreateForm, solve: &SolveForm, look: &Look) -> Result<(), String> {
    let mask = create.mask.trim();
    let mask_data = if mask.is_empty() {
        create.mask_data.clone()
    } else {
        Some(fs::read(mask).map_err(|e| format!("could not read mask image '{mask}': {e}"))?)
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
        theme: look.theme.clone(),
        effects: look.effects.names().iter().map(name_of).collect(),
        effect_strength: Some(look.effect_strength),
        speed: look.speed,
        perimeter: look.perimeter,
        thin_walls: look.thin_walls,
        wall_width: look.wall_width,
        seed: create.seed,
        keep_seed: create.keep_seed,
        heatmap: solve.heatmap.as_ref().map(name_of),
        map: MapPreset::of(&create.map),
    };
    let text = toml::to_string(&preset).map_err(|e| format!("could not encode the preset: {e}"))?;
    write_bytes(path, text.as_bytes()).map_err(|e| format!("could not save '{}': {e}", path.display()))
}

/// Reads a preset. Nothing is changed by the caller unless the whole file is valid.
pub(super) fn load(folder: &Path, name: &str) -> Result<(CreateForm, SolveForm, Look), String> {
    load_from(&file(folder, name)?)
}

pub(super) fn load_from(path: &Path) -> Result<(CreateForm, SolveForm, Look), String> {
    let invalid = |e: String| format!("invalid preset '{}': {e}", path.display());
    let text = fs::read_to_string(path).map_err(|e| format!("could not read '{}': {e}", path.display()))?;
    let preset: Preset = toml::from_str(&text).map_err(|e| invalid(e.to_string()))?;

    let create = CreateForm {
        shape: UnitShape::from_str(&preset.shape).map_err(invalid)?,
        rows: preset.rows.clamp(1, MAX_SIDE),
        cols: preset.cols.clamp(1, MAX_SIDE),
        generator: parse(&preset.generator).map_err(invalid)?,
        heuristic: parse(&preset.generator_heuristic).map_err(invalid)?,
        direction: parse(&preset.weighting).map_err(invalid)?,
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
        mask_data: preset.mask_png.as_deref().map(from_hex).transpose().map_err(invalid)?,
        generate_size: None,
        map: preset
            .map
            .map(MapPreset::form)
            .transpose()
            .map_err(invalid)?
            .unwrap_or_default(),
    };
    let solve = SolveForm {
        solver: parse(&preset.solver).map_err(invalid)?,
        heuristic: parse(&preset.solver_heuristic).map_err(invalid)?,
        weight: if preset.solver_weight.is_finite() {
            preset.solver_weight.clamp(1.0, MAX_WEIGHT)
        } else {
            DEFAULT_WEIGHT
        },
        all_paths: preset.all_paths,
        max_paths: preset.max_paths.max(1),
        heatmap: preset.heatmap.as_deref().map(parse).transpose().map_err(invalid)?,
    };
    // Only the current names: an effect that is gone fails the preset rather than vanish from it.
    let effects: Vec<ArgEffect> = preset
        .effects
        .iter()
        .map(|name| {
            ArgEffect::value_variants()
                .iter()
                .find(|effect| effect.to_string() == *name)
                .copied()
                .ok_or_else(|| format!("unknown effect '{name}'"))
        })
        .collect::<Result<_, _>>()
        .map_err(invalid)?;
    let look = Look {
        theme: preset.theme,
        effects: Effects::from_names(&effects),
        effect_strength: preset
            .effect_strength
            .filter(|strength| STRENGTHS.contains(strength))
            .unwrap_or(1.0),
        speed: if preset.speed.is_finite() { preset.speed } else { 200.0 },
        perimeter: preset.perimeter,
        thin_walls: preset.thin_walls,
        wall_width: if WALL_WIDTHS.contains(&preset.wall_width) {
            preset.wall_width
        } else {
            WALL_WIDTH
        },
    };
    Ok((create, solve, look))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{GeneratorKind, HeatKind, SolverKind};
    use crate::gui::lighting::Along;

    #[test]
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
            seed: u32::MAX,
            keep_seed: true,
            ..Default::default()
        };
        let solve = SolveForm {
            solver: SolverKind::GreedyBestFirst,
            weight: 3.5,
            all_paths: true,
            heatmap: Some(HeatKind::Distance),
            ..Default::default()
        };
        let look = Look {
            theme: "parchment-night".to_owned(),
            effects: Effects {
                torch: true,
                ripple: false,
                along: Along {
                    trail: true,
                    flow: true,
                    ..Along::default()
                },
                calm: true,
            },
            effect_strength: 1.5,
            speed: 50.0,
            perimeter: true,
            thin_walls: true,
            wall_width: 6.5,
        };
        save(&folder, "my one", &create, &solve, &look).unwrap();
        assert_eq!(list(&folder), ["my one"]);

        let (create_read, solve_read, look_read) = load(&folder, "my one").unwrap();
        assert_eq!((create_read.shape, create_read.rows), (UnitShape::OctagonSquare, 12));
        assert_eq!((create_read.generator, create_read.braid), (GeneratorKind::AStar, 40));
        assert_eq!((create_read.sparse, create_read.mix), (15, 80));
        assert_eq!(create_read.terrain, 20);
        assert_eq!((solve_read.heatmap, solve_read.weight), (Some(HeatKind::Distance), 3.5));
        assert_eq!((create_read.seed, create_read.keep_seed), (u32::MAX, true));

        let saved = fs::read_to_string(folder.join("my one.toml")).unwrap();
        let old: String = saved
            .lines()
            .filter(|l| {
                !l.contains("seed") && !l.contains("weight =") && !l.contains("thin_walls") && !l.contains("wall_width")
            })
            .map(|l| format!("{l}\n"))
            .collect();
        fs::write(folder.join("old.toml"), old).unwrap();
        let (create_old, solve_old, look_old) = load(&folder, "old").unwrap();
        assert!(look_read.thin_walls && !look_old.thin_walls);
        assert_eq!((look_read.wall_width, look_old.wall_width), (6.5, WALL_WIDTH));
        assert_eq!(solve_old.weight, DEFAULT_WEIGHT);
        assert_eq!((create_old.seed, create_old.keep_seed), (0, false));
        assert_eq!((solve_read.solver, solve_read.all_paths), (SolverKind::GreedyBestFirst, true));
        assert_eq!((look_read.theme.as_str(), look_read.speed, look_read.perimeter), ("parchment-night", 50.0, true));
        assert_eq!(look_read.effects, look.effects);
        assert!(saved.contains("effects = [\"torch\", \"trail\", \"flow\", \"calm\"]"), "{saved}");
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
        for gone in ["glow", "magnify", "ripple-colour", "ripple-shape", "fish-eye", "gravity-well", "t"] {
            fs::write(folder.join("renamed.toml"), with_effects(&format!("[\"torch\", \"{gone}\"]"))).unwrap();
            let Err(error) = load(&folder, "renamed") else { panic!("{gone} loaded") };
            assert!(error.contains(&format!("unknown effect '{gone}'")), "{error}");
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

        // The map side keeps its settings and its picture.
        let mut mapped = CreateForm::default();
        mapped.map.on = true;
        mapped.map.outline = Some(crate::engine::MapKind::InLand);
        mapped.map.settings.style = RoadStyle::Picked;
        mapped.map.settings.points = vec![
            MapPoint {
                ground: PickGround::Road,
                at: Some((1, 0)),
                color: [1, 2, 3],
            },
            MapPoint {
                ground: PickGround::Wall,
                at: None,
                color: [4, 5, 6],
            },
        ];
        mapped.map.settings.detail = crate::engine::Detail::All;
        mapped.map.settings.widen = 2;
        mapped.map.under = false;
        let mut png = std::io::Cursor::new(vec![]);
        image::RgbaImage::from_pixel(3, 2, image::Rgba([255, 255, 255, 255]))
            .write_to(&mut png, image::ImageFormat::Png)
            .unwrap();
        mapped.map.set_picture("town.png", png.into_inner()).unwrap();
        (mapped.map.osm.place, mapped.map.osm.bbox) = ("Dhaka".to_owned(), "23.7,90.35,23.8,90.45".to_owned());
        save(&folder, "mapped", &mapped, &solve, &look).unwrap();
        let (carried, ..) = load(&folder, "mapped").unwrap();
        assert!(carried.map.on && carried.map.has_picture() && carried.map.name == "town.png");
        assert_eq!(carried.map.settings, mapped.map.settings);
        assert_eq!(carried.map.outline, mapped.map.outline);
        assert_eq!((carried.map.osm.place.as_str(), carried.map.osm.bbox.as_str()), ("Dhaka", "23.7,90.35,23.8,90.45"));
        assert!(!carried.map.under);
        fs::remove_file(folder.join("mapped.toml")).unwrap();

        for name in ["", "../up", "a/b", "dot."] {
            assert!(save(&folder, name, &create, &solve, &look).is_err(), "{name}");
        }
        fs::write(folder.join("broken.toml"), "shape = 'circle'").unwrap();
        assert!(load(&folder, "broken").is_err());
        fs::remove_dir_all(folder).unwrap();
    }
}
