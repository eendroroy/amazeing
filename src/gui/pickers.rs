//! Drop-downs that group the many shapes, generators and solvers, with a picture of each shape.

use crate::engine::{GeneratorKind, SolverKind};
use crate::maze::{Maze, UnitShape, VOID};
use eframe::egui;
use std::fmt::Display;

/// Tall enough to show most of a list without scrolling.
const LIST_HEIGHT: f32 = 400.0;

/// Side of a shape's picture.
const PICTURE: f32 = 28.0;

type Groups<T> = [(&'static str, &'static [T])];

const SHAPES: &Groups<UnitShape> = {
    use UnitShape::*;
    &[
        ("Regular", &[Triangle, Square, Rhombus, Hexagon, Octagon, OctagonSquare]),
        ("Bricks and weaves", &[Brick, Herringbone, Pythagorean, Basketweave]),
        (
            "Tilings",
            &[
                ElongatedTriangular,
                Trihexagonal,
                SnubSquare,
                Rhombitrihexagonal,
                SnubHexagonal,
                TruncatedTrihexagonal,
            ],
        ),
        (
            "Pentagons and duals",
            &[Cairo, FloretPentagonal, Deltoidal, TetrakisSquare, PrismaticPentagonal, Kisrhombille],
        ),
        ("Irregular", &[Circular, Voronoi(0), Penrose]),
    ]
};

const GENERATORS: &Groups<GeneratorKind> = {
    use GeneratorKind::*;
    &[
        ("Carving", &[Dfs, Bfs, Prim, Kruskal, GrowingTree, GrowingForest, HuntAndKill, Ant]),
        ("Guided", &[BeamSearch, AStar]),
        ("Walks", &[RandomWalk, LoopErasedWalk, DrunkardsWalk]),
        (
            "Rooms: square and octagon",
            &[
                RecursiveDivision,
                Sidewinder,
                BinaryTree,
                Eller,
                AldousBroder,
                Wilson,
                Houston,
                Gradient,
                EdgeKruskal,
                Fractal,
                Bsp,
                Spiral,
                Unicursal,
            ],
        ),
        ("Cellular: square and octagon", &[Cellular, Mazectric]),
    ]
};

const SOLVERS: &Groups<SolverKind> = {
    use SolverKind::*;
    &[
        (
            "Shortest or cheapest",
            &[
                Bfs,
                BidirectionalBfs,
                Lee,
                IterativeDeepening,
                Dijkstra,
                AStar,
                BidirectionalAStar,
                JumpSearch,
                IdaStar,
                FringeSearch,
                FloodAllShortest,
            ],
        ),
        ("Any route", &[Dfs, GreedyBestFirst, BeamSearch, WeightedAStar, Swarm, AntColony]),
        ("Walkers", &[WallFollower, LeftWallFollower, Tremaux, FloodFill, Pledge, Chain, RandomMouse]),
        ("Filling", &[DeadEndFilling, CulDeSacFilling, BlindAlleyFilling]),
    ]
};

/// A drop-down of headed groups. `item` draws one choice and says whether it was clicked.
fn grouped<T: Copy + PartialEq + Display>(
    ui: &mut egui::Ui,
    combo: egui::ComboBox,
    value: &mut T,
    groups: &Groups<T>,
    mut item: impl FnMut(&mut egui::Ui, T, bool) -> bool,
) -> bool {
    let before = *value;
    combo.selected_text(value.to_string()).height(LIST_HEIGHT).show_ui(ui, |ui| {
        for (heading, choices) in groups {
            ui.weak(*heading);
            for &choice in *choices {
                if item(ui, choice, *value == choice) {
                    *value = choice;
                }
            }
        }
    });
    *value != before
}

/// A few cells of `shape`, drawn as the maze draws them.
fn picture(ui: &mut egui::Ui, shape: UnitShape) {
    let (side, color) = match shape {
        // These need a few more cells before any are whole.
        UnitShape::Circular => (7, ui.visuals().text_color()),
        UnitShape::Penrose => (6, ui.visuals().text_color()),
        _ => (3, ui.visuals().text_color()),
    };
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
    egui::ComboBox::from_label("Shape")
        .selected_text(value.to_string())
        .height(LIST_HEIGHT)
        .show_ui(ui, |ui| {
            for (heading, choices) in SHAPES {
                ui.weak(*heading);
                for &choice in *choices {
                    ui.horizontal(|ui| {
                        picture(ui, choice);
                        let chosen = same(*value, choice);
                        if ui.selectable_label(chosen, choice.to_string()).clicked() && !chosen {
                            *value = choice;
                        }
                    });
                }
            }
        });
}

/// The generators; those that cannot work on `maze` are greyed, with the reason.
pub(super) fn generator(ui: &mut egui::Ui, value: &mut GeneratorKind, maze: Option<(&Maze, usize)>) {
    let combo = egui::ComboBox::from_label("Method");
    grouped(ui, combo, value, GENERATORS, |ui, kind, chosen| {
        let refusal = maze.and_then(|(maze, sources)| kind.refusal(maze, sources));
        let button = egui::Button::selectable(chosen, kind.to_string());
        let response = ui.add_enabled(refusal.is_none(), button);
        response.on_disabled_hover_text(refusal.unwrap_or_default()).clicked()
    });
}

/// Returns whether the choice changed.
pub(super) fn solver(ui: &mut egui::Ui, combo: egui::ComboBox, value: &mut SolverKind) -> bool {
    grouped(ui, combo, value, SOLVERS, |ui, kind, chosen| ui.selectable_label(chosen, kind.to_string()).clicked())
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::ValueEnum;

    fn listed<T: Copy + Display>(groups: &Groups<T>) -> Vec<String> {
        let mut names: Vec<String> = groups.iter().flat_map(|(_, g)| g.iter()).map(T::to_string).collect();
        names.sort();
        names
    }

    fn sorted<T: Display>(values: &[T]) -> Vec<String> {
        let mut names: Vec<String> = values.iter().map(T::to_string).collect();
        names.sort();
        names
    }

    #[test]
    fn every_choice_is_listed_once_and_every_shape_has_a_picture() {
        assert_eq!(listed(SHAPES), sorted(&UnitShape::ALL));
        assert_eq!(listed(GENERATORS), sorted(GeneratorKind::value_variants()));
        assert_eq!(listed(SOLVERS), sorted(SolverKind::value_variants()));
        for shape in UnitShape::ALL {
            let side = match shape {
                UnitShape::Circular => 7,
                UnitShape::Penrose => 6,
                _ => 3,
            };
            let maze = crate::engine::blank_maze(shape, side, side, 1.0);
            assert!(maze.data.iter().flatten().any(|&cell| cell != VOID), "{shape}");
            egui::__run_test_ui(|ui| picture(ui, shape));
        }
    }
}
