//! Drop-downs that group the many shapes, generators and solvers, with a picture of each shape.

use super::fields::Field;
use super::reasons::DisabledReason;
use super::text;
use crate::engine::{GeneratorKind, SolverKind, generator_groups, solver_groups};
use crate::maze::{Maze, ShapeFamily, UnitShape, VOID};
use eframe::egui;

/// A shape as people read it: `octagon-square` → `Octagon Square`, `voronoi-42` → `Voronoi 42`.
/// Files, maze codes and presets keep the id.
pub(super) fn shape_title(shape: UnitShape) -> String {
    crate::engine::title_case(&shape.to_string())
}

/// Tall enough to show every generator and solver, or most of a longer list, without scrolling.
pub(super) const LIST_HEIGHT: f32 = 400.0;

/// Side of a shape's picture.
const PICTURE: f32 = 28.0;

fn shapes() -> Vec<(&'static str, Vec<UnitShape>)> {
    let mut groups: Vec<(&'static str, Vec<UnitShape>)> =
        ShapeFamily::ALL.into_iter().map(|family| (family.heading(), vec![])).collect();
    for shape in UnitShape::ALL {
        let family = shape.spec().family;
        if let Some((_, listed)) = groups.iter_mut().find(|(heading, _)| *heading == family.heading()) {
            listed.push(shape);
        }
    }
    groups
}

/// The headed groups of a drop-down. `item` draws one choice and says whether it was clicked.
fn grouped<T: Copy + PartialEq>(
    ui: &mut egui::Ui,
    value: &mut T,
    groups: &[(&str, Vec<T>)],
    mut item: impl FnMut(&mut egui::Ui, T, bool) -> bool,
) {
    for (heading, choices) in groups {
        ui.weak(*heading);
        for &choice in choices {
            if item(ui, choice, *value == choice) {
                *value = choice;
            }
        }
    }
}

/// A few cells of `shape`, drawn as the maze draws them.
fn picture(ui: &mut egui::Ui, shape: UnitShape) {
    let side = shape.spec().preview_side;
    let color = ui.visuals().text_color();
    let maze = crate::engine::blank_maze(shape, side, side, 1.0);
    let (_, polygons) = crate::geometry::cell_layout(shape, maze.rows(), maze.cols(), 1.0);
    let cells: Vec<&Vec<(f32, f32)>> = maze
        .data
        .iter()
        .flatten()
        .zip(&polygons)
        .filter(|(value, polygon)| **value != VOID && !polygon.is_empty())
        .map(|(_, polygon)| polygon)
        .collect();
    let mut bounds = egui::Rect::NOTHING;
    for &(x, y) in cells.iter().copied().flatten() {
        bounds.extend_with(egui::pos2(x, y));
    }
    let (area, _) = ui.allocate_exact_size(egui::Vec2::splat(PICTURE), egui::Sense::hover());
    if !ui.is_rect_visible(area) || !bounds.is_positive() {
        return;
    }
    let scale = PICTURE / bounds.width().max(bounds.height());
    for cell in cells {
        let points = cell
            .iter()
            .map(|&(x, y)| area.center() + (egui::pos2(x, y) - bounds.center()) * scale)
            .collect();
        ui.painter()
            .add(egui::Shape::closed_line(points, egui::Stroke::new(1.0, color)));
    }
}

pub(super) fn shape(ui: &mut egui::Ui, value: &mut UnitShape) {
    // A layout seed does not make another kind of shape.
    let same = |a: UnitShape, b: UnitShape| std::mem::discriminant(&a) == std::mem::discriminant(&b);
    Field::new(text::shape()).list(ui, "shape", &shape_title(*value), |ui| {
        for (heading, choices) in shapes() {
            ui.weak(heading);
            for choice in choices {
                ui.horizontal(|ui| {
                    picture(ui, choice);
                    let chosen = same(*value, choice);
                    if ui.selectable_label(chosen, shape_title(choice)).clicked() && !chosen {
                        *value = choice;
                    }
                });
            }
        }
    });
}

/// The generators; those that cannot work on `maze` are greyed, with the reason.
pub(super) fn generator(ui: &mut egui::Ui, value: &mut GeneratorKind, maze: Option<(&Maze, usize)>) {
    Field::new(text::method()).list(ui, "method", &value.title(), |ui| {
        grouped(ui, value, &generators(), |ui, kind, chosen| {
            let refusal = maze.and_then(|(maze, sources)| kind.refusal(maze, sources));
            let button = egui::Button::selectable(chosen, kind.title());
            let response = ui.add_enabled(refusal.is_none(), button).on_hover_text(plain(kind.row().about));
            response.on_disabled_reason(refusal.unwrap_or_default()).clicked()
        });
    });
}

/// The solvers, in a row of their own. Returns whether the choice changed.
pub(super) fn solver(ui: &mut egui::Ui, id: &str, value: &mut SolverKind) -> bool {
    let before = *value;
    Field::new(text::solver()).list(ui, id, &value.title(), |ui| solvers_listed(ui, value));
    *value != before
}

/// What a drop-down of the solvers holds.
pub(super) fn solvers_listed(ui: &mut egui::Ui, value: &mut SolverKind) {
    grouped(ui, value, &solvers(), |ui, kind, chosen| {
        let label = ui.selectable_label(chosen, kind.title());
        label.on_hover_text(plain(kind.row().about)).clicked()
    });
}

/// A description without the docs' code marks.
fn plain(about: &str) -> String {
    about.replace('`', "")
}

fn generators() -> Vec<(&'static str, Vec<GeneratorKind>)> {
    let groups = generator_groups().into_iter();
    groups.map(|(group, kinds)| (group.heading(), kinds)).collect()
}

fn solvers() -> Vec<(&'static str, Vec<SolverKind>)> {
    let groups = solver_groups().into_iter();
    groups.map(|(group, kinds)| (group.heading(), kinds)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::ValueEnum;

    fn listed<T: Copy + std::fmt::Display>(groups: &[(&str, impl AsRef<[T]>)]) -> Vec<String> {
        let mut names: Vec<String> = groups.iter().flat_map(|(_, g)| g.as_ref().iter()).map(T::to_string).collect();
        names.sort();
        names
    }

    fn sorted<T: std::fmt::Display>(values: &[T]) -> Vec<String> {
        let mut names: Vec<String> = values.iter().map(T::to_string).collect();
        names.sort();
        names
    }

    #[test]
    fn shapes_are_named_in_words() {
        let titles =
            [UnitShape::OctagonSquare, UnitShape::TruncatedTrihexagonal, UnitShape::Voronoi(42)].map(shape_title);
        assert_eq!(titles, ["Octagon Square", "Truncated Trihexagonal", "Voronoi 42"]);
    }

    #[test]
    fn every_choice_is_listed_once_and_every_shape_has_a_picture() {
        assert_eq!(listed(&shapes()), sorted(&UnitShape::ALL));
        assert_eq!(listed(&generators()), sorted(GeneratorKind::value_variants()));
        assert_eq!(listed(&solvers()), sorted(SolverKind::value_variants()));
        for shape in UnitShape::ALL {
            let side = shape.spec().preview_side;
            let maze = crate::engine::blank_maze(shape, side, side, 1.0);
            assert!(maze.data.iter().flatten().any(|&cell| cell != VOID), "{shape}");
            egui::__run_test_ui(|ui| picture(ui, shape));
        }
    }
}
