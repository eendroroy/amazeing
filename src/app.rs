//! The command line: the window by default, plus commands that need none.

mod common;
mod export;
mod generate;
mod gui;
mod solve;

use crate::cli::{AmazeingArgs, ArgCommand, GuiArgs};
use clap::Parser;

/// Parses the process arguments and runs what they ask for.
pub fn run() {
    let args = AmazeingArgs::parse();
    match args.command.clone() {
        Some(ArgCommand::Export(command)) => export::run(&args, command),
        Some(ArgCommand::Gui(command)) => gui::run(&args, command),
        Some(ArgCommand::Generate(command)) => generate::run(&args, command),
        Some(ArgCommand::Solve(command)) => solve::run(&args, command),
        None => gui::run(&args, GuiArgs::default()),
    }
}
