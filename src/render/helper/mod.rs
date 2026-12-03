mod dispatch;
mod file;
mod input;
mod math;

pub(crate) use dispatch::{generate_maze, generate_maze_stream, solve_maze, solve_maze_stream, spawn_all_paths};
#[cfg(test)]
pub(crate) use file::dump_maze_to_file;
pub(crate) use file::load_maze_from_file;
pub(crate) use input::{
    Shortcuts, SimulationAction, display_all_paths, handle_mouse_click, save_maze, take_a_snap, write_maze_file,
};
pub(crate) use math::{current_micros, current_millis, gradient, is_point_in_triangle};
