//! Renderer-independent run logic, shared by every front end.

mod blank;
#[cfg(not(target_arch = "wasm32"))]
mod compare;
mod dispatch;
mod generation;
mod heat;
mod mark;
mod mask;
mod order;
mod play;
mod playback;
mod procedure;
mod selection;
mod solving;
mod stats;

pub(crate) use blank::blank_maze;
pub(crate) use blank::middle_cell;
// The command that uses these does not exist in a browser.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use compare::{CompareOptions, compare};
pub(crate) use dispatch::{
    DEFAULT_WEIGHT, GenerateOptions, MAX_WEIGHT, Routes, SolveOptions, generate_maze, solve_maze,
};
pub(crate) use generation::Generation;
pub(crate) use heat::{Heat, HeatKind, heat};
pub(crate) use mark::{Mark, Marks};
pub(crate) use mask::{apply_mask, load_mask};
pub(crate) use order::{generation_order, visit_order};
pub(crate) use play::{FOLLOWERS, Play, farthest_pair, place_chaser, place_keys, tour, visible};
pub(crate) use playback::Progress;
pub(crate) use procedure::{GeneratorKind, SolverKind};
pub(crate) use selection::Selection;
pub(crate) use solving::{LiveSolve, Solving};
pub(crate) use stats::{MazeStats, SolveReport, maze_stats, ratio, solve_report};
