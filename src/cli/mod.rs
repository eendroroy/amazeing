mod args;
mod colors;
#[cfg(test)]
mod completions;
mod config;
mod context;
mod prompt;

pub(crate) mod conversions;

pub(crate) use args::{
    AmazeingArgs, ArgCommand, ArgEffect, ArgHeuristic, ArgProcedure, ArgUnitShape, ArgWeightDirection, CreateArgs,
    SolveArgs, SolveCoordinate, ViewArgs,
};
pub(crate) use colors::{ColorScheme, Colors};
pub(crate) use context::{AmazeingContext, ContextType, EffectOptions};
pub(crate) use prompt::parse_or_prompt;
