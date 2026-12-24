// A browser build has no command line, leaving parts of the library unused.
#![cfg_attr(target_arch = "wasm32", allow(dead_code))]

mod animation;
pub mod app;
pub mod geometry;
pub mod maze;
mod raster;
mod video;

pub(crate) mod cli;
pub(crate) mod engine;
pub(crate) mod file;
#[cfg(test)]
mod golden;
pub(crate) mod gui;
pub(crate) mod micromouse;
pub(crate) mod samples;
pub(crate) mod sheet;
pub(crate) mod svg;
pub(crate) mod util;
#[cfg(target_arch = "wasm32")]
mod web;

/// What the fuzz targets in `tools/fuzz/` run, not a stable interface; only in their builds and in tests.
#[cfg(any(test, fuzzing))]
#[doc(hidden)]
pub mod fuzzing;

/// What `cargo check-docs` holds the docs to, not a stable interface.
#[cfg(not(target_arch = "wasm32"))]
#[doc(hidden)]
pub mod doc_facts;

/// Hooks for the benchmarks, not a stable interface.
#[doc(hidden)]
pub mod bench {
    pub use crate::gui::canvas::bench::Frames;

    /// Finds the halves of a grid for a half turn, as the window does for each new size.
    pub fn half_turn(shape: crate::maze::UnitShape, rows: usize, cols: usize) -> bool {
        crate::engine::has_halves(crate::engine::Symmetry::HalfTurn, shape, rows, cols)
    }
}
