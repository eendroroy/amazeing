//! Renderer-independent run logic, shared by every front end.

mod blank;
mod catalog;
mod changing;
mod contest;
mod difficulty;
mod dispatch;
mod error;
mod generation;
mod heat;
mod mark;
mod mask;
mod mouse;
mod order;
pub(crate) mod outline;
mod play;
mod playback;
mod procedure;
mod reach;
mod selection;
mod snake;
mod solving;
mod stats;
mod symmetry;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) use blank::middle_cell;
pub(crate) use blank::start_cell;
#[cfg(test)]
pub(crate) use blank::wrapped_blank;
pub(crate) use blank::{blank_maze, stacked_blank};
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use catalog::{GENERATORS, Limits, SOLVERS};
pub(crate) use catalog::{generator_groups, solver_groups};
pub(crate) use changing::Changing;
pub(crate) use contest::{CONTEST_SIZES, Rule, contest_maze, contest_rules};
pub(crate) use difficulty::{Difficulty, Level, TRIES, rate, seek};
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use dispatch::solve_maze;
pub(crate) use dispatch::{DEFAULT_WEIGHT, GenerateOptions, MAX_WEIGHT, Outcome, Routes, SolveOptions, generate_maze};
pub(crate) use error::{GridError, PlayError};
pub(crate) use generation::Generation;
pub(crate) use heat::{Heat, HeatKind, heat};
pub(crate) use mark::{Mark, Marks, Share};
pub(crate) use mask::{apply_mask, decode_mask, load_mask};
pub(crate) use mouse::{Before, Explorer, Mouse, Part, Rooms, Tally};
pub(crate) use order::{step_heads, visit_order};
pub(crate) use play::{HINT_COST, Move, Play};
pub(crate) use playback::Progress;
pub(crate) use procedure::{GeneratorKind, SolverKind, title_case};
pub(crate) use reach::farthest_from;
pub(crate) use selection::Selection;
pub(crate) use snake::{MAX_FOOD, Refusal, Snake};
pub(crate) use solving::{LiveSolve, Solving};
pub(crate) use stats::{MazeStats, RouteStats, SolveReport, maze_stats, ratio, solve_report};
pub(crate) use symmetry::{Symmetry, SymmetryRefusal, has_halves};
