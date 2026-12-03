use crate::app::common::{exit_with, load_maze, load_scheme};
use crate::cli::{AmazeingArgs, GuiArgs};
use crate::gui::{self, Options};

pub(super) fn run(global: &AmazeingArgs, args: GuiArgs) {
    let maze = args.maze.map(|path| {
        let maze = load_maze(&path);
        (path, maze)
    });
    let options = Options {
        maze,
        scheme: load_scheme(global.colors.as_deref()),
        show_perimeter: global.show_perimeter,
    };
    if let Err(error) = gui::run(options) {
        exit_with(&format!("could not open the window: {error}"));
    }
}
