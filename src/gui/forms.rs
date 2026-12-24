//! The settings shown in the Build and Solve tabs.

use super::reasons::DisabledReason;
use super::text::{self, Digits};
use super::{look, pickers};
use crate::cli::{ArgHeuristic, ArgWeightDirection};
use crate::engine::outline::{Outline, Silhouette};
use crate::engine::{DEFAULT_WEIGHT, GridError, Level, MAX_WEIGHT, TRIES, apply_mask, stacked_blank};
use crate::engine::{
    GenerateOptions, GeneratorKind, HeatKind, Routes, SolveOptions, SolverKind, Symmetry, SymmetryRefusal, blank_maze,
    load_mask,
};
use crate::maze::topology::Topology;
use crate::maze::{Maze, Random, UnitShape, Wrap};
use clap::ValueEnum;
use eframe::egui;
use std::fmt::Display;
use std::path::Path;

/// The words a text outline starts with: drawn into the maze and kept in presets and codes, so not translated.
const OUTLINE_TEXT_DEFAULT: &str = "MAZE";

/// Largest grid side offered; bigger mazes can still be opened from files.
pub(super) const MAX_SIDE: usize = 500;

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
    // Tall enough to show every generator and solver without scrolling.
    let combo = egui::ComboBox::from_label(label).height(LIST_HEIGHT);
    look::drop_down(ui, combo, value, values, T::to_string).1
}

#[derive(Debug, Clone, PartialEq)]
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
    pub(super) mask_data: Option<std::sync::Arc<[u8]>>,
    /// The difficulty to try seeds for while the seed is not kept; none for any.
    pub(super) difficulty: Option<Level>,
    /// Which edges of new grids join.
    pub(super) wrap: Wrap,
    /// Percentage of straight passages a tunnel is laid under, on flat square and hexagon grids.
    pub(super) weave: u8,
    /// Floors of new grids, stacked and joined by stairs.
    pub(super) floors: u8,
    /// Stairs between each floor and the next.
    pub(super) stairs: u8,
    /// A built-in silhouette or typed text to cut new grids to; none uses the picture, if any.
    pub(super) outline: Option<Outline>,
    /// How the halves of new mazes match, on plain square grids.
    pub(super) symmetry: Symmetry,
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
            weave: 0,
            terrain: 0,
            mix: 50,
            seed: 0,
            keep_seed: false,
            mask: String::new(),
            mask_data: None,
            difficulty: None,
            wrap: Wrap::None,
            floors: 1,
            stairs: 1,
            outline: None,
            symmetry: Symmetry::None,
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
            weave: self.weave_here(),
            stairs: self.stairs,
            terrain: self.terrain,
            mix: self.mix,
            seed: self.seed,
            routes: if self.limits_routes() {
                Routes::UpTo(self.alternates + 1)
            } else {
                Routes::AsMade
            },
            symmetry: self.symmetry_here(),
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
    pub(super) fn mask_image(&self) -> Result<Option<image::RgbaImage>, GridError> {
        if let Some(outline) = &self.outline {
            let aspect = crate::engine::outline::aspect(self.shape, self.rows, self.cols);
            return outline.picture(aspect).map(Some);
        }
        let path = self.mask.trim();
        if !path.is_empty() {
            return load_mask(Path::new(path)).map(Some);
        }
        let decode = |data: &std::sync::Arc<[u8]>| {
            crate::engine::decode_mask(data).map_err(|error| GridError::PresetMask(error.to_string()))
        };
        self.mask_data.as_ref().map(decode).transpose()
    }

    /// The blank grid these settings ask for, and how many parts of its outline picture were left out for lying apart.
    pub(super) fn blank(&self) -> Result<(Maze, usize), GridError> {
        let (wrap, floors) = (self.wrap_here(), self.floors_here());
        match self.mask_image()? {
            None => {
                let mut blank = stacked_blank(self.shape, self.rows, self.cols, wrap, floors, 1.0)?;
                self.symmetry_here().trim(&mut blank);
                Ok((blank, 0))
            }
            Some(_) if wrap != Wrap::None => Err(GridError::WrappedOutline),
            Some(_) if floors > 1 => Err(GridError::FloorsOutline),
            Some(mask) => {
                let mut blank = blank_maze(self.shape, self.rows, self.cols, 1.0);
                let dropped = apply_mask(&mut blank, &mask)?;
                Ok((blank, dropped))
            }
        }
    }

    /// The shape and size pickers. `area` is the size of the canvas, which **Fill** matches.
    pub(super) fn shape_ui(&mut self, ui: &mut egui::Ui, area: egui::Vec2) {
        pickers::shape(ui, &mut self.shape);
        if let UnitShape::Voronoi(seed) = &mut self.shape {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(seed));
                ui.label(text::layout_seed());
            });
        }
        ui.horizontal(|ui| {
            ui.add(egui::DragValue::new(&mut self.rows).digits().range(1..=MAX_SIDE));
            ui.label("×");
            ui.add(egui::DragValue::new(&mut self.cols).digits().range(1..=MAX_SIDE));
            ui.label(text::size()).on_hover_text(text::size_hint());
            let fill = ui.add_enabled(can_fill(self.shape) && area.min_elem() >= 1.0, egui::Button::new(text::fill()));
            let fill = fill
                .on_hover_text(text::fill_hint())
                .on_disabled_reason(text::fill_keeps_outline());
            // Laying out the candidates takes a moment, so only when asked.
            if fill.clicked()
                && let Some((rows, cols)) = filling(self.shape, self.rows, self.cols, area)
            {
                (self.rows, self.cols) = (rows, cols);
            }
        });
        self.wrap_ui(ui);
        self.floors_ui(ui);
        self.symmetry_ui(ui);
    }

    /// How the halves of new mazes match, for the grids that can.
    fn symmetry_ui(&mut self, ui: &mut egui::Ui) {
        let title = |symmetry: Symmetry| match symmetry {
            Symmetry::None => text::symmetry_none(),
            Symmetry::Mirrored => text::symmetry_mirrored(),
            Symmetry::HalfTurn => text::symmetry_half_turn(),
        };
        ui.horizontal(|ui| {
            ui.add_enabled_ui(self.can_be_symmetric(), |ui| {
                egui::ComboBox::from_id_salt("symmetry")
                    .selected_text(title(self.symmetry_here()))
                    .show_ui(ui, |ui| {
                        for symmetry in Symmetry::ALL {
                            let refusal = symmetry.size_refusal(self.shape, self.rows, self.cols);
                            let button = egui::Button::selectable(self.symmetry_here() == symmetry, title(symmetry));
                            let mut response = ui.add_enabled(refusal.is_none(), button);
                            if let Some(refusal) = refusal {
                                response = response.on_disabled_reason(text::symmetry_refused(&refusal));
                            }
                            if response.clicked() {
                                self.symmetry = symmetry;
                            }
                        }
                    })
                    .response
                    .on_hover_text(text::symmetry_hint())
                    .on_disabled_reason(text::symmetry_refused(&SymmetryRefusal::NotPlain));
            });
            ui.label(text::symmetry());
        });
    }

    /// Whether new mazes can be symmetric if their shape can: on flat grids of one floor, whole and not woven.
    fn can_be_symmetric(&self) -> bool {
        let cut = self.outline.is_some() || !self.mask.trim().is_empty() || self.mask_data.is_some();
        Symmetry::allows(self.wrap_here(), self.floors_here(), self.weave_here(), cut)
    }

    /// How the halves of new mazes match: they need not where the grid cannot be symmetric.
    pub(super) fn symmetry_here(&self) -> Symmetry {
        let can = self.can_be_symmetric() && self.symmetry.shape_refusal(self.shape).is_none();
        if can { self.symmetry } else { Symmetry::None }
    }

    /// How many floors to stack and how many stairs join each to the next.
    fn floors_ui(&mut self, ui: &mut egui::Ui) {
        let stacks = crate::maze::floors::allows(self.shape, self.wrap_here());
        let most = crate::maze::floors::MOST_FLOORS as u8;
        number_row(ui, &mut self.floors, 1..=most, text::floors_label(), Some(text::floors_hint()), stacks)
            .on_disabled_reason(text::floors_shapes());
        if stacks && self.floors > 1 {
            number_row(ui, &mut self.stairs, 1..=20, text::stairs(), Some(text::stairs_hint()), true);
        }
    }

    /// Which edges of the grid join, for the shapes that can.
    fn wrap_ui(&mut self, ui: &mut egui::Ui) {
        let title = |wrap: Wrap| match wrap {
            Wrap::None => text::wrap_none(),
            Wrap::Horizontal => text::wrap_cylinder(),
            Wrap::Both => text::wrap_torus(),
        };
        ui.horizontal(|ui| {
            ui.add_enabled_ui(Wrap::allows(self.shape), |ui| {
                egui::ComboBox::from_id_salt("wrap")
                    .selected_text(title(self.wrap_here()))
                    .show_ui(ui, |ui| {
                        for wrap in [Wrap::None, Wrap::Horizontal, Wrap::Both] {
                            ui.selectable_value(&mut self.wrap, wrap, title(wrap));
                        }
                    })
                    .response
                    .on_hover_text(text::wrap_hint())
                    .on_disabled_reason(text::wrap_shapes());
            });
            ui.label(text::wrap());
        });
    }

    /// Which edges of a new grid join: none for a shape that cannot wrap.
    pub(super) fn wrap_here(&self) -> Wrap {
        if Wrap::allows(self.shape) { self.wrap } else { Wrap::None }
    }

    /// The floors of new mazes: one where the grid cannot stack.
    pub(super) fn floors_here(&self) -> usize {
        if crate::maze::floors::allows(self.shape, self.wrap_here()) {
            usize::from(self.floors.max(1))
        } else {
            1
        }
    }

    /// The weave for new mazes: none where the grid cannot weave.
    pub(super) fn weave_here(&self) -> u8 {
        if crate::maze::weave::allows(self.shape, self.wrap_here()) {
            self.weave
        } else {
            0
        }
    }

    pub(super) fn seed_ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            // Typing a seed means it should be used.
            if ui.add(egui::DragValue::new(&mut self.seed).speed(1.0)).changed() {
                self.keep_seed = true;
            }
            ui.label(text::seed());
            ui.checkbox(&mut self.keep_seed, text::keep_seed());
        });
        ui.horizontal(|ui| {
            let title = |level: Option<Level>| level.map_or(text::difficulty_any(), Level::title);
            ui.add_enabled_ui(!self.keep_seed, |ui| {
                let levels = [None, Some(Level::Easy), Some(Level::Medium), Some(Level::Hard), Some(Level::Expert)];
                let combo = egui::ComboBox::from_id_salt("difficulty");
                look::drop_down(ui, combo, &mut self.difficulty, &levels, |&level| title(level))
                    .0
                    .on_hover_text(text::difficulty_hint(TRIES))
                    .on_disabled_reason(text::difficulty_keeps_seed());
            });
            ui.label(text::difficulty());
        });
    }

    /// Whether the routes between the ends are limited. Without Extra loops or Braid they always
    /// are, to one unless alternates are asked for; with them, only when alternates are asked
    /// for, and then the loops keep off the routes.
    pub(super) fn limits_routes(&self) -> bool {
        self.alternates > 0 || (self.extra_cycles == 0 && self.braid == 0)
    }

    fn routes_ui(&mut self, ui: &mut egui::Ui) {
        let (label, hint) = (text::alternate_routes(), Some(text::alternate_routes_hint()));
        number_row(ui, &mut self.alternates, 0..=MAX_ALTERNATES, label, hint, true);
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
        let ground = Some((self.shape, self.wrap_here(), false));
        heuristic_picker(ui, "build heuristic", &mut self.heuristic, &offered, ground);
    }

    /// The generator's own settings, under its picker: Jumble with a heuristic, Weighting with a
    /// direction, and its mix.
    pub(super) fn method_extras_ui(&mut self, ui: &mut egui::Ui) {
        let row = self.generator.row();
        if row.heuristic {
            ui.add(egui::Slider::new(&mut self.jumble, 0..=20).digits().text(text::jumble()));
        }
        if row.direction {
            choose(ui, text::weighting(), &mut self.direction, ArgWeightDirection::value_variants());
        }
        if let Some(mix) = row.mix {
            let slider = ui.add(egui::Slider::new(&mut self.mix, 0..=100).digits().suffix("%").text(mix.label));
            if let Some(hint) = mix.hint {
                slider.on_hover_text(hint);
            }
        }
    }

    /// Whether Alternate routes, Extra loops, Braid, Sparse or Weave differ from their defaults.
    pub(super) fn routes_loops_changed(&self) -> bool {
        let usual = Self::default();
        (self.alternates, self.extra_cycles, self.braid, self.sparse, self.weave)
            != (usual.alternates, usual.extra_cycles, usual.braid, usual.sparse, usual.weave)
    }

    pub(super) fn reset_routes_loops(&mut self) {
        let usual = Self::default();
        (self.alternates, self.extra_cycles, self.braid, self.sparse, self.weave) =
            (usual.alternates, usual.extra_cycles, usual.braid, usual.sparse, usual.weave);
    }

    /// Whether Terrain or the outline differ from their defaults.
    pub(super) fn ground_changed(&self) -> bool {
        self.terrain != Self::default().terrain
            || !self.mask.trim().is_empty()
            || self.mask_data.is_some()
            || self.outline.is_some()
    }

    pub(super) fn reset_ground(&mut self) {
        self.terrain = Self::default().terrain;
        self.mask.clear();
        self.mask_data = None;
        self.outline = None;
    }

    /// Alternate routes, Extra loops, Braid, Sparse and Weave.
    pub(super) fn routes_loops_ui(&mut self, ui: &mut egui::Ui) {
        self.routes_ui(ui);
        let (label, hint) = (text::extra_loops(), Some(text::extra_loops_hint()));
        number_row(ui, &mut self.extra_cycles, 0..=10_000, label, hint, true);
        ui.add(
            egui::Slider::new(&mut self.braid, 0..=100)
                .digits()
                .suffix("%")
                .text(text::braid()),
        )
        .on_hover_text(text::braid_hint());
        ui.add(
            egui::Slider::new(&mut self.sparse, 0..=100)
                .digits()
                .suffix("%")
                .text(text::sparse()),
        )
        .on_hover_text(text::sparse_hint());
        let weaves = crate::maze::weave::allows(self.shape, self.wrap_here());
        ui.add_enabled(
            weaves,
            egui::Slider::new(&mut self.weave, 0..=100)
                .digits()
                .suffix("%")
                .text(text::weave()),
        )
        .on_hover_text(text::weave_hint())
        .on_disabled_reason(text::weave_shapes());
    }

    /// Which outline cuts new grids: a picture, a built-in silhouette or typed text.
    fn outline_ui(&mut self, ui: &mut egui::Ui) {
        let title = |outline: &Option<Outline>| match outline {
            None => text::outline_picture(),
            Some(Outline::Shape(Silhouette::Heart)) => text::outline_heart(),
            Some(Outline::Shape(Silhouette::Star)) => text::outline_star(),
            Some(Outline::Shape(Silhouette::Circle)) => text::outline_circle(),
            Some(Outline::Text(_)) => text::outline_text(),
        };
        let text = match &self.outline {
            Some(Outline::Text(text)) => text.clone(),
            _ => OUTLINE_TEXT_DEFAULT.to_owned(),
        };
        ui.horizontal(|ui| {
            egui::ComboBox::from_id_salt("outline kind")
                .selected_text(title(&self.outline))
                .show_ui(ui, |ui| {
                    let choices = [
                        None,
                        Some(Outline::Shape(Silhouette::Heart)),
                        Some(Outline::Shape(Silhouette::Star)),
                        Some(Outline::Shape(Silhouette::Circle)),
                        Some(Outline::Text(text.clone())),
                    ];
                    for choice in choices {
                        let chosen = std::mem::discriminant(&self.outline) == std::mem::discriminant(&choice)
                            && title(&self.outline) == title(&choice);
                        if ui.selectable_label(chosen, title(&choice)).clicked() && !chosen {
                            self.outline = choice;
                        }
                    }
                })
                .response
                .on_hover_text(text::outline_hint());
            ui.label(text::outline());
        });
        if let Some(Outline::Text(text)) = &mut self.outline {
            ui.add(
                egui::TextEdit::singleline(text)
                    .char_limit(crate::engine::outline::MOST_LETTERS)
                    .hint_text(text::outline_letters_hint()),
            );
            // A `;` would split the maze code.
            text.retain(|letter| letter != ';');
        }
    }

    /// Terrain and the outline mask.
    pub(super) fn ground_ui(&mut self, ui: &mut egui::Ui) {
        ui.add(
            egui::Slider::new(&mut self.terrain, 0..=50)
                .digits()
                .suffix("%")
                .text(text::terrain()),
        )
        .on_hover_text(text::terrain_hint());
        self.outline_ui(ui);
        if self.outline.is_some() {
            return;
        }
        // A browser cannot open a path.
        #[cfg(not(target_arch = "wasm32"))]
        self.mask_ui(ui);
        if self.mask.trim().is_empty() && self.mask_data.is_some() {
            ui.horizontal(|ui| {
                ui.label(text::preset_mask());
                if ui.button(text::remove()).clicked() {
                    self.mask_data = None;
                }
            });
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl CreateForm {
    /// The outline picture, picked with the system's file dialog.
    fn mask_ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let path = self.mask.trim().to_owned();
            let name = Path::new(&path).file_name().map(|name| name.to_string_lossy().into_owned());
            if ui.button(text::choose()).on_hover_text(text::choose_mask_hint()).clicked()
                && let Some(picked) = rfd::FileDialog::new().add_filter(text::filter_png(), &["png"]).pick_file()
            {
                self.mask = picked.display().to_string();
            }
            match name {
                Some(name) => {
                    if ui.button(text::remove()).clicked() {
                        self.mask.clear();
                    }
                    // A long name is cut short to the room left, so it never widens the panel.
                    ui.add(egui::Label::new(text::outline_named(&name)).truncate())
                        .on_hover_text(&path);
                }
                None => {
                    ui.weak(text::outline());
                }
            }
        });
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct SolveForm {
    pub(super) solver: SolverKind,
    pub(super) heuristic: ArgHeuristic,
    pub(super) weight: f32,
    pub(super) all_paths: bool,
    pub(super) max_paths: usize,
    pub(super) heatmap: Option<HeatKind>,
    /// Whether a watched solve first shows how `landmarks` got ready.
    pub(super) show_landmarks: bool,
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
            show_landmarks: false,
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
        let slider = egui::Slider::new(&mut self.weight, 1.0..=MAX_WEIGHT)
            .digits()
            .text(text::weight());
        let changed = ui.add(slider).changed();
        if unguided {
            ui.weak(text::weight_unguided());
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
            show_landmarks: self.show_landmarks,
        }
    }

    /// The solver drop-down, with its heuristic below when it takes one. Returns whether either changed.
    pub(super) fn solver_ui(&mut self, ui: &mut egui::Ui, shape: Option<(UnitShape, Wrap, bool)>) -> bool {
        let mut changed = pickers::solver(ui, egui::ComboBox::from_label(text::solver()), &mut self.solver);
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
        let landmarks = |c: &Contender| c.solver.row().heuristic && c.heuristic == ArgHeuristic::Landmarks;
        if landmarks(&chosen) || others.iter().any(landmarks) {
            let show = ui.checkbox(&mut self.show_landmarks, text::show_landmarks());
            changed |= show.on_hover_text(text::show_landmarks_hint()).changed();
        }
        ui.add_space(6.0);
        look::heading(ui, text::paths());
        changed |= ui.checkbox(&mut self.all_paths, text::show_every_path()).changed();
        ui.add_enabled_ui(self.all_paths, |ui| {
            changed |= number_row(ui, &mut self.max_paths, 1..=10_000, text::path_limit(), None, true).changed();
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
    shape: Option<(UnitShape, Wrap, bool)>,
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
    shape: Option<(UnitShape, Wrap, bool)>,
) -> bool {
    let before = heuristic.clone();
    let (safe, unsafe_here): (Vec<_>, Vec<_>) = offered
        .iter()
        .partition(|option| shape.is_none_or(|(shape, wrap, woven)| option.safe_with(&shape, wrap, woven)));
    egui::ComboBox::new(id, text::heuristic())
        .selected_text(heuristic.title())
        .height(LIST_HEIGHT)
        .show_ui(ui, |ui| {
            for option in safe {
                ui.selectable_value(heuristic, option.clone(), option.title());
            }
            if let (Some((shape, wrap, woven)), false) = (shape, unsafe_here.is_empty()) {
                ui.separator();
                ui.weak(text::may_overestimate_on(&ground(shape, wrap, woven)));
                for option in unsafe_here {
                    ui.selectable_value(heuristic, option.clone(), option.title());
                }
            }
        });
    if let Some((shape, wrap, woven)) = shape {
        unsafe_note(ui, heuristic, shape, wrap, woven);
    }
    *heuristic != before
}

/// Says when `heuristic` may overestimate on `shape`, so routes it guides may not be the cheapest.
fn unsafe_note(ui: &mut egui::Ui, heuristic: &ArgHeuristic, shape: UnitShape, wrap: Wrap, woven: bool) {
    if !heuristic.safe_with(&shape, wrap, woven) {
        let name = heuristic.title();
        let ground = ground(shape, wrap, woven);
        ui.weak(text::heuristic_overestimates(&name, &ground));
    }
}

/// The shape as the heuristic notes name it, with its joined edges and tunnels.
fn ground(shape: UnitShape, wrap: Wrap, shortcuts: bool) -> String {
    let joined = match wrap {
        Wrap::None => shape.to_string(),
        Wrap::Horizontal => text::ground_cylinder(&shape),
        Wrap::Both => text::ground_torus(&shape),
    };
    if shortcuts { text::ground_shortcuts(&joined) } else { joined }
}

/// A number and what it counts, on one row, with `hint` over both; gives the number's response.
fn number_row<N: egui::emath::Numeric>(
    ui: &mut egui::Ui,
    value: &mut N,
    range: std::ops::RangeInclusive<N>,
    label: &str,
    hint: Option<&str>,
    enabled: bool,
) -> egui::Response {
    ui.horizontal(|ui| {
        let number = ui.add_enabled(enabled, egui::DragValue::new(value).digits().range(range));
        let label = ui.label(label);
        match hint {
            Some(hint) => {
                label.on_hover_text(hint);
                number.on_hover_text(hint)
            }
            None => number,
        }
    })
    .inner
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
