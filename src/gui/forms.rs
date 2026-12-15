//! The settings shown in the Build and Solve tabs.

use super::map_form::MapForm;
use super::{look, pickers};
use crate::cli::{ArgHeuristic, ArgWeightDirection};
use crate::engine::{DEFAULT_WEIGHT, MAX_WEIGHT, MapKind};
use crate::engine::{
    GenerateOptions, GeneratorKind, HeatKind, Routes, SolveOptions, SolverKind, blank_maze, load_mask,
};
use crate::maze::topology::Topology;
use crate::maze::{Random, UnitShape};
use clap::ValueEnum;
use eframe::egui;
use std::fmt::Display;
use std::path::Path;

/// Largest grid side offered; bigger mazes can still be opened from files.
pub(super) const MAX_SIDE: usize = 500;

/// The zoom a grid laid out for a new map picture shows at when fitted to the canvas: small
/// cells, so streets get the detail they need.
const MAP_ZOOM: f32 = 0.2;

/// The zoom at which `rows` x `cols` cells of `shape` fit a canvas of `area`, as the status bar shows it.
fn fitted_zoom(shape: UnitShape, rows: usize, cols: usize, area: egui::Vec2) -> f32 {
    let maze = blank_maze(shape, rows, cols, 1.0);
    let ((width, height), polygons) = Topology::layout(&maze.grid(), 1.0);
    let world = egui::vec2(width as f32, height as f32);
    super::viewport::Viewport::fit(world, area).scale * super::canvas::typical_size(&polygons)
        / super::canvas::CELL_UNIT
}

/// The size of a blank grid as it is drawn, laid out as the canvas lays it out.
fn laid_out(shape: UnitShape, rows: usize, cols: usize) -> egui::Vec2 {
    let maze = blank_maze(shape, rows, cols, 1.0);
    let ((width, height), _) = Topology::layout(&maze.grid(), 1.0);
    egui::vec2(width as f32, height as f32)
}

/// How a shape's drawn size follows its rows and columns: the size at `PROBE` × `PROBE`, and
/// how much each extra column and row adds to it. None for a shape whose outline does not stretch
/// with them, such as a circle.
#[derive(Clone, Copy)]
struct Growth {
    base: egui::Vec2,
    per_col: egui::Vec2,
    per_row: egui::Vec2,
}

/// Big enough to even out tiles that repeat every few rows or columns.
const PROBE: usize = 24;

impl Growth {
    fn of(shape: UnitShape) -> Option<Self> {
        thread_local! {
            static KNOWN: std::cell::RefCell<Vec<(UnitShape, Option<Growth>)>> = const { std::cell::RefCell::new(Vec::new()) };
        }
        if let Some(known) = KNOWN.with(|known| known.borrow().iter().find(|(seen, _)| *seen == shape).map(|(_, g)| *g))
        {
            return known;
        }
        let base = laid_out(shape, PROBE, PROBE);
        let step = PROBE as f32;
        let per_col = (laid_out(shape, PROBE, 2 * PROBE) - base) / step;
        let per_row = (laid_out(shape, 2 * PROBE, PROBE) - base) / step;
        // A column must widen the grid more than it heightens it, and a row the other way round.
        let growth = (per_col.x > 0.0 && per_row.y > 0.0 && per_col.x > per_col.y.abs() && per_row.y > per_row.x.abs())
            .then_some(Self { base, per_col, per_row });
        KNOWN.with(|known| known.borrow_mut().push((shape, growth)));
        growth
    }

    fn size(&self, rows: usize, cols: usize) -> egui::Vec2 {
        self.base + self.per_col * (cols as f32 - PROBE as f32) + self.per_row * (rows as f32 - PROBE as f32)
    }
}

/// Whether **Fill** can lay this shape out to the canvas's proportions.
pub(super) fn can_fill(shape: UnitShape) -> bool {
    Growth::of(shape).is_some()
}

/// Rows and columns that keep about `rows × cols` cells and lay them out in `area`'s proportions,
/// so that the maze fills the canvas. None for an empty canvas, and for a shape whose outline does
/// not stretch with its rows and columns, such as a circle.
pub(super) fn filling(shape: UnitShape, rows: usize, cols: usize, area: egui::Vec2) -> Option<(usize, usize)> {
    if area.x < 1.0 || area.y < 1.0 {
        return None;
    }
    let growth = Growth::of(shape)?;
    let aspect = area.x / area.y;
    let cells = (rows * cols) as f32;
    // How far a size is from the canvas's proportions, with a little weight on keeping the cells.
    let score = |rows: usize, cols: usize, size: egui::Vec2| {
        (size.x / size.y / aspect).ln().abs() + 0.25 * ((rows * cols) as f32 / cells).ln().abs()
    };
    // Every row count, with the column counts nearest the same number of cells, judged by how the
    // shape grows; the best few are laid out for real, since tiles do not grow quite evenly.
    let mut guesses: Vec<(f32, usize, usize)> = (1..=MAX_SIDE)
        .flat_map(|rows| {
            let near = (cells / rows as f32).round() as usize;
            (near.saturating_sub(1).max(1)..=(near + 1).min(MAX_SIDE)).map(move |cols| (rows, cols))
        })
        .map(|(rows, cols)| (score(rows, cols, growth.size(rows, cols)), rows, cols))
        .collect();
    guesses.sort_by(|a, b| a.0.total_cmp(&b.0));
    guesses
        .into_iter()
        .take(6)
        .map(|(_, rows, cols)| (score(rows, cols, laid_out(shape, rows, cols)), rows, cols))
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, rows, cols)| (rows, cols))
}

pub(super) const MAX_ALTERNATES: u8 = 10;
const LIST_HEIGHT: f32 = 400.0;

/// A drop-down over `values`. Returns whether the choice changed.
fn choose<T: Clone + PartialEq + Display>(ui: &mut egui::Ui, label: &str, value: &mut T, values: &[T]) -> bool {
    let before = value.clone();
    egui::ComboBox::from_label(label)
        .selected_text(value.to_string())
        // Tall enough to show every generator and solver without scrolling.
        .height(LIST_HEIGHT)
        .show_ui(ui, |ui| {
            for option in values {
                ui.selectable_value(value, option.clone(), option.to_string());
            }
        });
    *value != before
}

pub(super) struct CreateForm {
    pub(super) shape: UnitShape,
    pub(super) rows: usize,
    pub(super) cols: usize,
    pub(super) generator: GeneratorKind,
    pub(super) heuristic: ArgHeuristic,
    pub(super) direction: ArgWeightDirection,
    pub(super) jumble: u32,
    pub(super) extra_cycles: usize,
    pub(super) braid: u8,
    /// The most routes from start to goal besides the first.
    pub(super) alternates: u8,
    pub(super) sparse: u8,
    /// Percentage of open cells given mud or water.
    pub(super) terrain: u8,
    pub(super) mix: u8,
    pub(super) seed: u32,
    /// Whether to reuse `seed` rather than draw a new one for each generation.
    pub(super) keep_seed: bool,
    /// Path of an outline picture for new grids; empty for none.
    pub(super) mask: String,
    /// A PNG carried by a preset, used while `mask` is empty.
    pub(super) mask_data: Option<Vec<u8>>,
    /// Building from a picture of a map instead.
    pub(super) map: MapForm,
    /// Generate's size, kept while Map lays the grid out to its picture.
    pub(super) generate_size: Option<(usize, usize)>,
}

impl Default for CreateForm {
    fn default() -> Self {
        Self {
            shape: UnitShape::Hexagon,
            rows: 41,
            cols: 61,
            generator: GeneratorKind::default(),
            heuristic: ArgHeuristic::default(),
            direction: ArgWeightDirection::default(),
            jumble: 2,
            extra_cycles: 0,
            braid: 0,
            alternates: 0,
            sparse: 0,
            terrain: 0,
            mix: 50,
            seed: 0,
            keep_seed: false,
            mask: String::new(),
            mask_data: None,
            map: MapForm::default(),
            generate_size: None,
        }
    }
}

impl CreateForm {
    pub(super) fn options(&self) -> GenerateOptions {
        GenerateOptions {
            generator: self.generator,
            heuristic: self.heuristic.kind(),
            jumble_factor: self.jumble,
            weight_direction: self.direction.direction(),
            max_extra_cycles: self.extra_cycles,
            braid: self.braid,
            sparse: self.sparse,
            terrain: self.terrain,
            mix: self.mix,
            seed: self.seed,
            routes: if self.limits_routes() {
                Routes::UpTo(self.alternates + 1)
            } else {
                Routes::AsMade
            },
        }
    }

    /// The options for starting a generation, drawing a new seed unless it is being kept.
    pub(super) fn next_options(&mut self) -> GenerateOptions {
        if !self.keep_seed {
            self.seed = Random::fresh_seed();
        }
        self.options()
    }

    /// The mask for a new grid, from the path or else from a preset.
    pub(super) fn mask_image(&self) -> Result<Option<image::RgbaImage>, String> {
        let path = self.mask.trim();
        if !path.is_empty() {
            return load_mask(Path::new(path)).map(Some);
        }
        let decode = |data: &Vec<u8>| {
            image::load_from_memory(data)
                .map(|image| image.to_rgba8())
                .map_err(|error| format!("could not read the preset's mask: {error}"))
        };
        self.mask_data.as_ref().map(decode).transpose()
    }

    /// Lays a new map picture's grid out to the picture's proportions, keeping about as many cells.
    /// Switches between Generate and Map. Map lays the grid out to its picture; back on Generate,
    /// Generate's own size returns.
    pub(super) fn set_map_mode(&mut self, on: bool) {
        if on == self.map.on {
            return;
        }
        self.map.on = on;
        if on {
            self.generate_size = Some((self.rows, self.cols));
            self.map.refit();
        } else if let Some((rows, cols)) = self.generate_size.take() {
            (self.rows, self.cols) = (rows, cols);
        }
    }

    /// Lays the grid out to a new map picture's proportions, with cells small enough that it
    /// fits a canvas of `canvas` at [`MAP_ZOOM`]; with no canvas yet, about as many cells as now.
    pub(super) fn fit_to_map(&mut self, canvas: egui::Vec2) {
        let Some(size) = self.map.take_fresh_size() else { return };
        // OpenStreetMap's streets set the size themselves: enough columns to keep blocks between them.
        if let Some(cols) = self.map.wanted_cols() {
            let rows = ((cols as f32 * size.y / size.x).round() as usize).clamp(1, super::map_form::AUTO_SIDE);
            if let Some((fit_rows, fit_cols)) = filling(self.shape, rows, cols, size) {
                // Tiles that are not square lay out fewer columns: grow both back to the columns wanted.
                let grow = (cols as f32 / fit_cols.max(1) as f32).max(1.0);
                let side = |n: usize| ((n as f32 * grow).ceil() as usize).min(MAX_SIDE);
                (self.rows, self.cols) = (side(fit_rows), side(fit_cols));
            }
            return;
        }
        // From a fixed start when there is a canvas, so the same picture always fits the same way.
        let (from_rows, from_cols) = if canvas.min_elem() >= 1.0 { (60, 60) } else { (self.rows, self.cols) };
        let Some((mut rows, mut cols)) = filling(self.shape, from_rows, from_cols, size) else {
            return;
        };
        if canvas.min_elem() >= 1.0 {
            // A side twice as long halves the zoom; twice, as tiles do not scale quite evenly.
            for _ in 0..2 {
                let grow = fitted_zoom(self.shape, rows, cols, canvas) / MAP_ZOOM;
                let side = |n: usize| ((n as f32 * grow).round() as usize).clamp(1, MAX_SIDE);
                match filling(self.shape, side(rows), side(cols), size) {
                    Some(fitted) => (rows, cols) = fitted,
                    None => break,
                }
            }
        }
        (self.rows, self.cols) = (rows, cols);
    }

    /// The shape and size pickers. `area` is the size of the canvas, which **Fill** matches.
    pub(super) fn shape_ui(&mut self, ui: &mut egui::Ui, area: egui::Vec2) {
        pickers::shape(ui, &mut self.shape);
        if let UnitShape::Voronoi(seed) = &mut self.shape {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(seed));
                ui.label("Layout seed");
            });
        }
        ui.horizontal(|ui| {
            ui.add(egui::DragValue::new(&mut self.rows).range(1..=MAX_SIDE));
            ui.label("×");
            ui.add(egui::DragValue::new(&mut self.cols).range(1..=MAX_SIDE));
            ui.label("Size")
                .on_hover_text("Rows × columns. A circle is as wide as the smaller one.");
            let fill = ui.add_enabled(can_fill(self.shape) && area.min_elem() >= 1.0, egui::Button::new("Fill"));
            let fill = fill
                .on_hover_text("Keep about as many cells, laid out to fill the canvas")
                .on_disabled_hover_text("This shape keeps its own outline");
            // Laying out the candidates takes a moment, so only when asked.
            if fill.clicked()
                && let Some((rows, cols)) = filling(self.shape, self.rows, self.cols, area)
            {
                (self.rows, self.cols) = (rows, cols);
            }
        });
    }

    pub(super) fn seed_ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            // Typing a seed means it should be used.
            if ui.add(egui::DragValue::new(&mut self.seed).speed(1.0)).changed() {
                self.keep_seed = true;
            }
            ui.label("Seed");
            ui.checkbox(&mut self.keep_seed, "Keep");
        });
    }

    /// Whether the routes between the ends are limited. Without Extra loops or Braid they always
    /// are, to one unless alternates are asked for; with them, only when alternates are asked
    /// for, and then the loops keep off the routes.
    pub(super) fn limits_routes(&self) -> bool {
        self.alternates > 0 || (self.extra_cycles == 0 && self.braid == 0)
    }

    fn routes_ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.add(egui::DragValue::new(&mut self.alternates).range(0..=MAX_ALTERNATES));
            ui.label("Alternate routes").on_hover_text(
                "Up to this many routes besides the first, where the maze has room. 0 leaves one, or no limit with \
                 Extra loops or Braid. Extra loops and Braid keep off these routes",
            );
        });
    }

    /// The generator's heuristic, when it takes one.
    pub(super) fn heuristic_ui(&mut self, ui: &mut egui::Ui) {
        if !self.generator.row().heuristic {
            return;
        }
        let offered: Vec<ArgHeuristic> = ArgHeuristic::value_variants()
            .iter()
            .filter(|h| h.for_generators())
            .cloned()
            .collect();
        heuristic_picker(ui, "build heuristic", &mut self.heuristic, &offered, Some(self.shape));
    }

    /// The generator's own settings, under its picker: Jumble with a heuristic, Weighting with a
    /// direction, and its mix.
    pub(super) fn method_extras_ui(&mut self, ui: &mut egui::Ui) {
        let row = self.generator.row();
        if row.heuristic {
            ui.add(egui::Slider::new(&mut self.jumble, 0..=20).text("Jumble"));
        }
        if row.direction {
            choose(ui, "Weighting", &mut self.direction, ArgWeightDirection::value_variants());
        }
        if let Some(mix) = row.mix {
            let slider = ui.add(egui::Slider::new(&mut self.mix, 0..=100).suffix("%").text(mix.label));
            if let Some(hint) = mix.hint {
                slider.on_hover_text(hint);
            }
        }
    }

    /// Whether Alternate routes, Extra loops, Braid or Sparse differ from their defaults.
    pub(super) fn routes_loops_changed(&self) -> bool {
        let usual = Self::default();
        (self.alternates, self.extra_cycles, self.braid, self.sparse)
            != (usual.alternates, usual.extra_cycles, usual.braid, usual.sparse)
    }

    pub(super) fn reset_routes_loops(&mut self) {
        let usual = Self::default();
        (self.alternates, self.extra_cycles, self.braid, self.sparse) =
            (usual.alternates, usual.extra_cycles, usual.braid, usual.sparse);
    }

    /// Whether Terrain or the outline differ from their defaults.
    pub(super) fn ground_changed(&self) -> bool {
        self.terrain != Self::default().terrain
            || !self.mask.trim().is_empty()
            || self.mask_data.is_some()
            || self.map.outline.is_some()
    }

    pub(super) fn reset_ground(&mut self) {
        self.terrain = Self::default().terrain;
        self.map.outline = None;
        self.mask.clear();
        self.mask_data = None;
    }

    /// Alternate routes, Extra loops, Braid and Sparse.
    pub(super) fn routes_loops_ui(&mut self, ui: &mut egui::Ui) {
        self.routes_ui(ui);
        ui.horizontal(|ui| {
            ui.add(egui::DragValue::new(&mut self.extra_cycles).range(0..=10_000));
            ui.label("Extra loops").on_hover_text("Opens some alternative routes");
        });
        ui.add(egui::Slider::new(&mut self.braid, 0..=100).suffix("%").text("Braid"))
            .on_hover_text("Removes about this share of dead ends, adding loops");
        ui.add(egui::Slider::new(&mut self.sparse, 0..=100).suffix("%").text("Sparse"))
            .on_hover_text("Takes back open cells from dead ends, leaving more wall");
    }

    /// Terrain and the outline mask.
    pub(super) fn ground_ui(&mut self, ui: &mut egui::Ui) {
        ui.add(egui::Slider::new(&mut self.terrain, 0..=50).suffix("%").text("Terrain"))
            .on_hover_text("Turns this share of open cells into mud or water");
        // The map gives the outline.
        if self.map.on {
            return;
        }
        self.map_outline_ui(ui);
        if self.map.outlines() {
            return;
        }
        // A browser cannot open a path.
        #[cfg(not(target_arch = "wasm32"))]
        self.mask_ui(ui);
        if self.mask.trim().is_empty() && self.mask_data.is_some() {
            ui.horizontal(|ui| {
                ui.label("Using the preset's mask.");
                if ui.button("Remove").clicked() {
                    self.mask_data = None;
                }
            });
        }
    }
}

impl CreateForm {
    /// The outline cut from Map's picture and settings: its streets or its land.
    fn map_outline_ui(&mut self, ui: &mut egui::Ui) {
        let picture = self.map.has_picture();
        ui.add_enabled_ui(picture, |ui| {
            ui.horizontal(|ui| {
                let shown = self.map.outline.map_or("Off", MapKind::title);
                egui::ComboBox::from_id_salt("map outline")
                    .selected_text(shown)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.map.outline, None, "Off");
                        for kind in MapKind::OUTLINES {
                            ui.selectable_value(&mut self.map.outline, Some(kind), kind.title());
                        }
                    });
                ui.label("From map")
                    .on_hover_text("Cuts the maze to the map's streets or to its land (all but water), read as in Map");
            });
        })
        .response
        .on_disabled_hover_text("Open a map picture in Map first");
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl CreateForm {
    /// The outline picture, picked with the system's file dialog.
    fn mask_ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let path = self.mask.trim().to_owned();
            let name = Path::new(&path).file_name().map(|name| name.to_string_lossy().into_owned());
            if ui
                .button("Choose…")
                .on_hover_text("Pick a PNG, JPEG or WebP: dark pixels are inside the maze")
                .clicked()
                && let Some(picked) = rfd::FileDialog::new()
                    .add_filter("Picture", &["png", "jpg", "jpeg", "webp"])
                    .pick_file()
            {
                self.mask = picked.display().to_string();
            }
            match name {
                Some(name) => {
                    if ui.button("Remove").clicked() {
                        self.mask.clear();
                    }
                    // A long name is cut short to the room left, so it never widens the panel.
                    ui.add(egui::Label::new(format!("Outline: {name}")).truncate())
                        .on_hover_text(&path);
                }
                None => {
                    ui.weak("Outline");
                }
            }
        });
    }
}

pub(super) struct SolveForm {
    pub(super) solver: SolverKind,
    pub(super) heuristic: ArgHeuristic,
    pub(super) weight: f32,
    pub(super) all_paths: bool,
    pub(super) max_paths: usize,
    pub(super) heatmap: Option<HeatKind>,
}

impl Default for SolveForm {
    fn default() -> Self {
        Self {
            solver: SolverKind::default(),
            heuristic: ArgHeuristic::Auto,
            weight: DEFAULT_WEIGHT,
            all_paths: false,
            max_paths: 100,
            heatmap: None,
        }
    }
}

impl SolveForm {
    /// The chosen solver with its heuristic.
    pub(super) fn contender(&self) -> Contender {
        Contender {
            solver: self.solver,
            heuristic: self.heuristic.clone(),
        }
    }

    /// The weight as a control of its own, for a race that includes weighted-a-star. `unguided` says that every
    /// weighted solver uses the dijkstra heuristic, so the weight does nothing.
    pub(super) fn weight_ui(&mut self, ui: &mut egui::Ui, unguided: bool) -> bool {
        let slider = egui::Slider::new(&mut self.weight, 1.0..=MAX_WEIGHT).text("Weight");
        let changed = ui.add(slider).changed();
        if unguided {
            ui.weak("No effect with the Dijkstra heuristic.");
        }
        changed
    }

    pub(super) fn options(&self) -> SolveOptions {
        SolveOptions {
            solver: self.solver,
            heuristic: self.heuristic.kind(),
            weight: self.weight,
            all_paths: self.all_paths,
            max_paths: self.max_paths,
            heatmap: self.heatmap,
        }
    }

    /// The solver drop-down, with its heuristic below when it takes one. Returns whether either changed.
    pub(super) fn solver_ui(&mut self, ui: &mut egui::Ui, shape: Option<UnitShape>) -> bool {
        let mut changed = pickers::solver(ui, egui::ComboBox::from_label("Solver"), &mut self.solver);
        if self.solver.row().heuristic {
            ui.indent("solve heuristic", |ui| {
                changed |= heuristic_ui(ui, "solve heuristic", &mut self.heuristic, shape);
            });
        }
        changed
    }

    /// The settings the chosen solvers share. Returns whether any changed.
    pub(super) fn settings_ui(&mut self, ui: &mut egui::Ui, others: &[Contender]) -> bool {
        let chosen = self.contender();
        let weighted: Vec<&Contender> = std::iter::once(&chosen)
            .chain(others)
            .filter(|c| c.solver.row().weight)
            .collect();
        let mut changed = false;
        if !weighted.is_empty() {
            let unguided = weighted.iter().all(|c| c.heuristic == ArgHeuristic::Dijkstra);
            changed |= self.weight_ui(ui, unguided);
        }
        ui.add_space(6.0);
        look::heading(ui, "Paths");
        changed |= ui.checkbox(&mut self.all_paths, "Show every path").changed();
        ui.add_enabled_ui(self.all_paths, |ui| {
            ui.horizontal(|ui| {
                let limit = egui::DragValue::new(&mut self.max_paths).range(1..=10_000);
                changed |= ui.add(limit).changed();
                ui.label("Path limit");
            });
        });
        changed
    }
}

/// A solver on the Solve tab with the heuristic it runs with, so that one solver can be compared with itself under
/// different heuristics.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Contender {
    pub(super) solver: SolverKind,
    /// Used only by solvers that take a heuristic.
    pub(super) heuristic: ArgHeuristic,
}

impl Contender {
    /// `options` for this solver and heuristic.
    pub(super) fn options(&self, options: SolveOptions) -> SolveOptions {
        SolveOptions {
            solver: self.solver,
            heuristic: self.heuristic.kind(),
            ..options
        }
    }
}

impl Contender {
    /// The name shown in the app, such as `A Star (Manhattan)`; `Display` gives the ids, for file names.
    pub(super) fn title(&self) -> String {
        if self.solver.row().heuristic {
            format!("{} ({})", self.solver.title(), self.heuristic.title())
        } else {
            self.solver.title()
        }
    }
}

impl From<SolverKind> for Contender {
    fn from(solver: SolverKind) -> Self {
        Self {
            solver,
            heuristic: ArgHeuristic::Auto,
        }
    }
}

/// The solver's name, and its heuristic's when it takes one.
impl Display for Contender {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.solver.row().heuristic {
            write!(f, "{} ({})", self.solver, self.heuristic)
        } else {
            write!(f, "{}", self.solver)
        }
    }
}

/// A heuristic drop-down, with a note when the heuristic may overestimate on `shape`. Returns whether it changed.
pub(super) fn heuristic_ui(
    ui: &mut egui::Ui,
    id: impl std::hash::Hash + std::fmt::Debug,
    heuristic: &mut ArgHeuristic,
    shape: Option<UnitShape>,
) -> bool {
    heuristic_picker(ui, id, heuristic, ArgHeuristic::value_variants(), shape)
}

/// A drop-down over `offered`: those safe on `shape` first, then those that may overestimate on it, under a heading.
/// Returns whether the choice changed.
fn heuristic_picker(
    ui: &mut egui::Ui,
    id: impl std::hash::Hash + std::fmt::Debug,
    heuristic: &mut ArgHeuristic,
    offered: &[ArgHeuristic],
    shape: Option<UnitShape>,
) -> bool {
    let before = heuristic.clone();
    let (safe, unsafe_here): (Vec<_>, Vec<_>) = offered
        .iter()
        .partition(|option| shape.is_none_or(|shape| option.safe_on(&shape)));
    egui::ComboBox::new(id, "Heuristic")
        .selected_text(heuristic.title())
        .height(LIST_HEIGHT)
        .show_ui(ui, |ui| {
            for option in safe {
                ui.selectable_value(heuristic, option.clone(), option.title());
            }
            if let (Some(shape), false) = (shape, unsafe_here.is_empty()) {
                ui.separator();
                ui.weak(format!("May overestimate on {shape}"));
                for option in unsafe_here {
                    ui.selectable_value(heuristic, option.clone(), option.title());
                }
            }
        });
    if let Some(shape) = shape {
        unsafe_note(ui, heuristic, &shape);
    }
    *heuristic != before
}

/// Says when `heuristic` may overestimate on `shape`, so routes it guides may not be the cheapest.
fn unsafe_note(ui: &mut egui::Ui, heuristic: &ArgHeuristic, shape: &UnitShape) {
    if !heuristic.safe_on(shape) {
        let name = heuristic.title();
        ui.weak(format!("{name} may overestimate on {shape}: routes may not be the cheapest."));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fill_keeps_the_cells_and_takes_the_canvas_proportions() {
        let wide = egui::vec2(1200.0, 600.0);
        let (rows, cols) = filling(UnitShape::Square, 30, 30, wide).unwrap();
        assert!((rows * cols).abs_diff(900) < 60, "{rows} × {cols}");
        assert!((cols as f32 / rows as f32 - 2.0).abs() < 0.2, "{rows} × {cols}");

        // Every shape that stretches, drawn as the canvas draws it.
        for area in [wide, egui::vec2(1000.0, 700.0), egui::vec2(400.0, 800.0)] {
            for shape in UnitShape::ALL.into_iter().filter(|&shape| can_fill(shape)) {
                let (rows, cols) = filling(shape, 41, 61, area).unwrap();
                let size = laid_out(shape, rows, cols);
                let off = size.x / size.y / (area.x / area.y);
                assert!((off - 1.0).abs() < 0.08, "{shape}: {rows} × {cols} is {off:.2} of the canvas's shape");
                let kept = (rows * cols) as f32 / (41.0 * 61.0);
                assert!((kept - 1.0).abs() < 0.3, "{shape}: {rows} × {cols} keeps {kept:.2} of the cells");
            }
        }
        assert_eq!(filling(UnitShape::Circular, 10, 10, wide), None, "a circle keeps its outline");
        assert_eq!(filling(UnitShape::Square, 10, 10, egui::Vec2::ZERO), None);
    }

    #[test]
    fn a_kept_seed_is_reused_and_an_unkept_one_changes() {
        let mut form = CreateForm {
            seed: 12,
            keep_seed: true,
            ..Default::default()
        };
        assert_eq!(form.next_options().seed, 12);
        assert_eq!(form.next_options().seed, 12);

        form.keep_seed = false;
        let drawn: Vec<u32> = (0..4).map(|_| form.next_options().seed).collect();
        assert!(drawn.iter().any(|&seed| seed != drawn[0]), "{drawn:?}");
        assert_eq!(form.seed, drawn[3]);
    }
}
