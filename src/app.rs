//! The command line: the window by default, with commands that open a view or need no window.

#[cfg(not(target_arch = "wasm32"))]
mod common;
#[cfg(not(target_arch = "wasm32"))]
mod export;
#[cfg(not(target_arch = "wasm32"))]
mod generate;
#[cfg(not(target_arch = "wasm32"))]
mod list;
#[cfg(not(target_arch = "wasm32"))]
mod maze_preview;
#[cfg(not(target_arch = "wasm32"))]
mod pdf;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod preview;
#[cfg(not(target_arch = "wasm32"))]
mod report;
#[cfg(not(target_arch = "wasm32"))]
mod shape_preview;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod sheet;
#[cfg(not(target_arch = "wasm32"))]
mod window;

#[cfg(not(target_arch = "wasm32"))]
use crate::cli::{AmazeingArgs, ArgCommand};
#[cfg(not(target_arch = "wasm32"))]
use clap::Parser;

/// Starts the app in a web page.
#[cfg(target_arch = "wasm32")]
pub fn run() {
    crate::web::start();
}

/// Parses the process arguments and runs what they ask for.
#[cfg(not(target_arch = "wasm32"))]
pub fn run() {
    let args = AmazeingArgs::parse();
    common::set_quiet(args.quiet);
    match args.command.clone() {
        Some(ArgCommand::Build(command)) => window::build(&args, &command),
        Some(ArgCommand::Solve(command)) => window::solve(&args, command),
        Some(ArgCommand::Generate(command)) => generate::run(&command),
        Some(ArgCommand::Report(command)) => report::run(&command),
        Some(ArgCommand::Export(command)) => export::run(&args, &command),
        Some(ArgCommand::List(command)) => list::run(&command),
        Some(ArgCommand::ThemePreview(command)) => preview::run(&command),
        Some(ArgCommand::ShapePreview(command)) => shape_preview::run(&args, &command),
        Some(ArgCommand::MazePreview(command)) => maze_preview::run(&args, &command),
        None => window::open(&args),
    }
}
