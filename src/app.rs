//! The command line: the window by default, plus commands that need none.

#[cfg(not(target_arch = "wasm32"))]
mod common;
#[cfg(not(target_arch = "wasm32"))]
mod compare;
#[cfg(not(target_arch = "wasm32"))]
mod export;
#[cfg(not(target_arch = "wasm32"))]
mod generate;
#[cfg(not(target_arch = "wasm32"))]
mod gui;
#[cfg(not(target_arch = "wasm32"))]
mod solve;

#[cfg(not(target_arch = "wasm32"))]
use crate::cli::{AmazeingArgs, ArgCommand, GuiArgs};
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
    match args.command.clone() {
        Some(ArgCommand::Export(command)) => export::run(&args, command),
        Some(ArgCommand::Gui(command)) => gui::run(&args, command),
        Some(ArgCommand::Generate(command)) => generate::run(&args, command),
        Some(ArgCommand::Solve(command)) => solve::run(&args, command),
        Some(ArgCommand::Compare(command)) => compare::run(command),
        None => gui::run(&args, GuiArgs::default()),
    }
}
