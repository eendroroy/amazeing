mod args;
mod colors;
#[cfg(test)]
mod completions;
mod conversions;

// A browser has no command line; only the shared choices are used there.
#[cfg_attr(target_arch = "wasm32", allow(unused_imports))]
pub(crate) use args::{
    AmazeingArgs, ArgCommand, ArgEffect, ArgHeuristic, ArgWeightDirection, BuildArgs, ExportArgs, GenerateArgs,
    GridArgs, ListArgs, ListKind, MazePreviewArgs, Paper, ReportArgs, ShapePreviewArgs, SheetArgs, SolveArgs,
    SolveCoordinate, ThemePreviewArgs, outline_of,
};
#[cfg(test)]
pub(crate) use colors::chroma;
#[cfg(test)]
pub(crate) use colors::light_example;
#[cfg(any(test, not(target_arch = "wasm32")))]
pub(crate) use colors::luminance;
pub(crate) use colors::{Category, ColorScheme, apart, contrast, from_oklab, oklab};
