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
pub(crate) mod samples;
pub(crate) mod svg;
pub(crate) mod util;
#[cfg(target_arch = "wasm32")]
mod web;

/// Hooks for the benchmarks, not a stable interface.
#[doc(hidden)]
pub mod bench {
    pub use crate::gui::canvas::bench::Frames;
}
