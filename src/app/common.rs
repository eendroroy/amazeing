use crate::cli::{ColorScheme, Colors};
use crate::maze::Maze;
use crate::render::helper::load_maze_from_file;
use macroquad::miniquad::window::set_window_size;
use std::path::{Path, PathBuf};

/// Resize the application window; adds 30px at the bottom for status/title bar.
pub(super) fn set_screen_size((width, height): (u32, u32)) {
    set_window_size(width, height + 30);
}

/// Load a maze, or exit with a readable message when the file is unusable.
pub(super) fn load_maze(path: &Path) -> Maze {
    load_maze_from_file(path).unwrap_or_else(|message| exit_with(&message))
}

fn exit_with(message: &str) -> ! {
    clap::Error::raw(clap::error::ErrorKind::InvalidValue, format!("{message}\n")).exit()
}

/// Build a `Colors` palette from an optional scheme file, or fall back to defaults.
pub(super) fn get_colors(rows: usize, cols: usize, scheme_path: Option<&PathBuf>) -> Colors {
    let steps = gradient_steps(rows, cols);
    match scheme_path {
        Some(path) => {
            let scheme = ColorScheme::load(path.as_path()).unwrap_or_else(|message| exit_with(&message));
            Colors::from(scheme, steps)
        }
        None => Colors::new(steps),
    }
}

fn gradient_steps(rows: usize, cols: usize) -> usize {
    ((rows + cols) as f32 * 0.25).clamp(8., 64.) as usize
}
