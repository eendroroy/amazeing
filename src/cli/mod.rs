mod args;
mod colors;
#[cfg(test)]
mod completions;
mod conversions;

// A browser has no command line; only the shared choices are used there.
#[cfg_attr(target_arch = "wasm32", allow(unused_imports))]
pub(crate) use args::{
    AmazeingArgs, ArgCommand, ArgEffect, ArgHeuristic, ArgWeightDirection, CompareArgs, ExportArgs, GenerateArgs,
    GuiArgs, SolveArgs, SolveCoordinate,
};
pub(crate) use colors::ColorScheme;
