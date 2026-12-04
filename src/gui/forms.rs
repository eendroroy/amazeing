//! The settings shown in the Create and Solve tabs.

use crate::cli::{ArgHeuristic, ArgWeightDirection};
use crate::engine::{DEFAULT_WEIGHT, MAX_WEIGHT};
use crate::engine::{GenerateOptions, GeneratorKind, HeatKind, SolveOptions, SolverKind, load_mask};
use crate::maze::{Random, UnitShape};
use clap::ValueEnum;
use eframe::egui;
use std::fmt::Display;
use std::path::Path;

/// Largest grid side offered; bigger mazes can still be opened from files.
pub(super) const MAX_SIDE: usize = 500;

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

fn heat_name(kind: Option<HeatKind>) -> &'static str {
    match kind {
        None => "off",
        Some(HeatKind::Order) => "visit order",
        Some(HeatKind::Distance) => "distance",
    }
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
            sparse: 0,
            terrain: 0,
            mix: 50,
            seed: 0,
            keep_seed: false,
            mask: String::new(),
            mask_data: None,
        }
    }
}

impl CreateForm {
    pub(super) fn options(&self) -> GenerateOptions {
        GenerateOptions {
            generator: self.generator,
            heuristic: self.heuristic.heuristic(),
            jumble_factor: self.jumble,
            weight_direction: self.direction.direction(),
            max_extra_cycles: self.extra_cycles,
            braid: self.braid,
            sparse: self.sparse,
            terrain: self.terrain,
            mix: self.mix,
            seed: self.seed,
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

    pub(super) fn grid_ui(&mut self, ui: &mut egui::Ui) {
        choose(ui, "Shape", &mut self.shape, &UnitShape::ALL);
        if let UnitShape::Voronoi(seed) = &mut self.shape {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(seed));
                ui.label("Layout seed");
            });
        }
        if self.shape == UnitShape::Circular {
            ui.weak("The smaller of rows and columns is the width of the circle.");
        }
        for (label, value) in [("Rows", &mut self.rows), ("Columns", &mut self.cols)] {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(value).range(1..=MAX_SIDE));
                ui.label(label);
            });
        }
        // A browser cannot open a path.
        if cfg!(not(target_arch = "wasm32")) {
            ui.add(egui::TextEdit::singleline(&mut self.mask).hint_text("Mask PNG (optional)"));
        }
        if self.mask.trim().is_empty() && self.mask_data.is_some() {
            ui.horizontal(|ui| {
                ui.label("Using the preset's mask.");
                if ui.button("Remove").clicked() {
                    self.mask_data = None;
                }
            });
        }
    }

    pub(super) fn generator_ui(&mut self, ui: &mut egui::Ui) {
        choose(ui, "Generator", &mut self.generator, GeneratorKind::value_variants());
        if matches!(self.generator, GeneratorKind::AStar | GeneratorKind::BeamSearch) {
            choose(ui, "Heuristic", &mut self.heuristic, ArgHeuristic::value_variants());
            ui.add(egui::Slider::new(&mut self.jumble, 0..=20).text("Jumble"));
        }
        if self.generator == GeneratorKind::AStar {
            choose(ui, "Weighting", &mut self.direction, ArgWeightDirection::value_variants());
        }
        if matches!(self.generator, GeneratorKind::GrowingTree | GeneratorKind::GrowingForest) {
            ui.add(egui::Slider::new(&mut self.mix, 0..=100).suffix("%").text("Newest"));
        }
        ui.horizontal(|ui| {
            ui.add(egui::DragValue::new(&mut self.extra_cycles).range(0..=10_000));
            ui.label("Extra loops");
        });
        ui.add(egui::Slider::new(&mut self.braid, 0..=100).suffix("%").text("Braid"));
        ui.add(egui::Slider::new(&mut self.sparse, 0..=100).suffix("%").text("Sparse"));
        ui.add(egui::Slider::new(&mut self.terrain, 0..=50).suffix("%").text("Terrain"));
        ui.horizontal(|ui| {
            // Typing a seed means it should be used.
            if ui.add(egui::DragValue::new(&mut self.seed).speed(1.0)).changed() {
                self.keep_seed = true;
            }
            ui.label("Seed");
            ui.checkbox(&mut self.keep_seed, "Keep");
        });
    }

    pub(super) fn needs_destination(&self) -> bool {
        self.generator.needs_destination()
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
            heuristic: ArgHeuristic::default(),
            weight: DEFAULT_WEIGHT,
            all_paths: false,
            max_paths: 100,
            heatmap: None,
        }
    }
}

impl SolveForm {
    /// The weight as a control of its own, for a race that includes weighted-a-star.
    pub(super) fn weight_ui(&mut self, ui: &mut egui::Ui) -> bool {
        let slider = egui::Slider::new(&mut self.weight, 1.0..=MAX_WEIGHT).text("Weight");
        let changed = ui.add(slider).changed();
        if self.heuristic == ArgHeuristic::Dijkstra {
            ui.weak("No effect with the dijkstra heuristic.");
        }
        changed
    }

    pub(super) fn options(&self) -> SolveOptions {
        SolveOptions {
            solver: self.solver,
            heuristic: self.heuristic.heuristic(),
            weight: self.weight,
            all_paths: self.all_paths,
            max_paths: self.max_paths,
            heatmap: self.heatmap,
        }
    }

    /// Returns whether anything that affects the route changed.
    pub(super) fn ui(&mut self, ui: &mut egui::Ui) -> bool {
        let mut changed = choose(ui, "Solver", &mut self.solver, SolverKind::value_variants());
        if matches!(
            self.solver,
            SolverKind::AStar
                | SolverKind::BeamSearch
                | SolverKind::GreedyBestFirst
                | SolverKind::WeightedAStar
                | SolverKind::BidirectionalAStar
                | SolverKind::IdaStar
                | SolverKind::FringeSearch
        ) {
            changed |= choose(ui, "Heuristic", &mut self.heuristic, ArgHeuristic::value_variants());
        }
        if self.solver == SolverKind::WeightedAStar {
            changed |= self.weight_ui(ui);
        }
        let before = self.heatmap;
        egui::ComboBox::from_label("Heatmap")
            .selected_text(heat_name(self.heatmap))
            .show_ui(ui, |ui| {
                for kind in [None, Some(HeatKind::Order), Some(HeatKind::Distance)] {
                    ui.selectable_value(&mut self.heatmap, kind, heat_name(kind));
                }
            });
        changed |= self.heatmap != before;
        changed |= ui.checkbox(&mut self.all_paths, "Show every path").changed();
        if self.all_paths {
            ui.horizontal(|ui| {
                let limit = egui::DragValue::new(&mut self.max_paths).range(1..=10_000);
                changed |= ui.add(limit).changed();
                ui.label("Path limit");
            });
        }
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
