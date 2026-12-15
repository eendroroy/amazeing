//! Renderer-independent run logic, shared by every front end.

mod blank;
mod catalog;
mod dispatch;
mod generation;
mod heat;
mod map;
mod mark;
mod mask;
mod order;
mod osm;
mod playback;
mod procedure;
mod reach;
mod selection;
mod solving;
mod stats;

pub(crate) use blank::blank_maze;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use blank::middle_cell;
pub(crate) use blank::start_cell;
pub(crate) use catalog::{generator_groups, solver_groups};
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use dispatch::solve_maze;
pub(crate) use dispatch::{DEFAULT_WEIGHT, GenerateOptions, MAX_WEIGHT, Outcome, Routes, SolveOptions, generate_maze};
pub(crate) use generation::Generation;
pub(crate) use heat::{Heat, HeatKind, heat};
pub(crate) use map::{
    Detail, GroundMap, MOST_WIDEN, MapKind, MapMaze, MapPoint, MapSettings, PickGround, RoadStyle, far_ends, map_maze,
};
pub(crate) use mark::{Mark, Marks, Share};
pub(crate) use mask::{apply_mask, load_mask};
pub(crate) use order::{step_heads, visit_order};
#[cfg(test)]
pub(crate) use osm::tests::fixture as osm_fixture;
pub(crate) use osm::{Bbox, CREDIT, OVERPASS, OsmMap, Place, overpass_form, parse_places, place_url};
pub(crate) use playback::Progress;
pub(crate) use procedure::{GeneratorKind, SolverKind, title_case};
pub(crate) use reach::farthest_from;
pub(crate) use selection::Selection;
pub(crate) use solving::{LiveSolve, Solving};
pub(crate) use stats::{MazeStats, SolveReport, maze_stats, ratio, solve_report};
