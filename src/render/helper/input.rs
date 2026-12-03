use crate::maze::{Maze, Node, OPEN};
use crate::render::helper::current_millis;
use crate::render::helper::file::dump_maze_to_file;
use crate::render::scene::MazeScene;
use macroquad::input::{KeyCode, is_key_down, is_key_pressed};
use macroquad::prelude::get_screen_data;
use std::path::Path;

#[derive(Default)]
pub(crate) struct Shortcuts {
    control: bool,
    other_modifier: bool,
    space: bool,
    reset: bool,
    quit: bool,
    escape: bool,
    screenshot: bool,
    save: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum SimulationAction {
    None,
    Start,
    TogglePause,
    Reset,
}

impl Shortcuts {
    pub(crate) fn read() -> Self {
        Self {
            control: is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl),
            other_modifier: is_key_down(KeyCode::LeftShift)
                || is_key_down(KeyCode::RightShift)
                || is_key_down(KeyCode::LeftAlt)
                || is_key_down(KeyCode::RightAlt)
                || is_key_down(KeyCode::LeftSuper)
                || is_key_down(KeyCode::RightSuper),
            space: is_key_pressed(KeyCode::Space),
            reset: is_key_pressed(KeyCode::R),
            quit: is_key_pressed(KeyCode::Q),
            escape: is_key_pressed(KeyCode::Escape),
            screenshot: is_key_pressed(KeyCode::I),
            save: is_key_pressed(KeyCode::S),
        }
    }

    fn unmodified(&self) -> bool {
        !self.control && !self.other_modifier
    }

    pub(crate) fn quit(&self) -> bool {
        self.unmodified() && (self.quit || self.escape)
    }

    pub(crate) fn run(&self) -> bool {
        self.unmodified() && self.space
    }

    fn screenshot(&self) -> bool {
        self.control && !self.other_modifier && self.screenshot
    }

    fn save(&self) -> bool {
        self.control && !self.other_modifier && self.save
    }

    pub(crate) fn simulation_action(&self, running: bool, can_start: bool) -> SimulationAction {
        if self.unmodified() && self.reset {
            SimulationAction::Reset
        } else if self.run() && running {
            SimulationAction::TogglePause
        } else if self.run() && can_start {
            SimulationAction::Start
        } else {
            SimulationAction::None
        }
    }
}

// ── mouse / keyboard ─────────────────────────────────────────────────────────

/// Updates `sources`/`destination` on a mouse click and highlights the node in the scene.
pub(crate) fn handle_mouse_click(
    scene: &mut MazeScene,
    sources: &mut Vec<Node>,
    destination: &mut Option<Node>,
    mouse_pos: (f32, f32),
) {
    if let Some(node) = scene.clicked_on(mouse_pos)
        && scene.maze[node] == OPEN
    {
        if is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift) {
            if let Some(dest_node) = *destination {
                scene.display_open(dest_node);
            }
            *destination = Some(node);
            scene.display_destination(node);
        } else {
            if let Some(src_node) = sources.first() {
                scene.display_open(*src_node);
            }
            *sources = vec![node];
            scene.display_source(node);
        }
    }
}

/// Draws every alternative path, then the shortest one (first) in its own colour on top.
pub(crate) fn display_all_paths(scene: &mut MazeScene, paths: &[Vec<Node>], source: Node, destination: Node) {
    let skip = |node: &Node| *node == source || *node == destination;
    for path in paths.iter().skip(1) {
        path.iter().filter(|n| !skip(n)).for_each(|n| scene.display_path(*n));
    }
    if let Some(best) = paths.first() {
        best.iter().filter(|n| !skip(n)).for_each(|n| scene.display_best_path(*n));
    }
}

// ── screenshot / save ────────────────────────────────────────────────────────

/// Exports a PNG snapshot when Ctrl+I is pressed.
pub(crate) fn take_a_snap(scene: &MazeScene, shortcuts: &Shortcuts) {
    if shortcuts.screenshot() {
        get_screen_data().export_png(&format!(
            "maze_{}_{}_{}.png",
            current_millis(),
            scene.maze.rows(),
            scene.maze.cols()
        ));
    }
}

/// Persists the current maze to disk when Ctrl+S is pressed.
pub(crate) fn save_maze(scene: &MazeScene, shortcuts: &Shortcuts) {
    if shortcuts.save()
        && let Some(maze_file_path) = scene.context.maze_file_path.clone()
    {
        write_maze_file(&maze_file_path, &scene.maze);
    }
}

/// Saves the maze, reporting a failure without closing the window.
pub(crate) fn write_maze_file(path: &Path, maze: &Maze) {
    if let Err(error) = dump_maze_to_file(path, maze) {
        eprintln!("Could not save maze file '{}': {error}", path.display());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn common_shortcuts_require_their_exact_modifiers() {
        assert!(
            Shortcuts {
                quit: true,
                ..Default::default()
            }
            .quit()
        );
        assert!(
            Shortcuts {
                escape: true,
                ..Default::default()
            }
            .quit()
        );
        assert!(
            !Shortcuts {
                control: true,
                quit: true,
                ..Default::default()
            }
            .quit()
        );
        assert!(
            Shortcuts {
                control: true,
                screenshot: true,
                ..Default::default()
            }
            .screenshot()
        );
        assert!(
            Shortcuts {
                control: true,
                save: true,
                ..Default::default()
            }
            .save()
        );
        assert!(
            !Shortcuts {
                save: true,
                ..Default::default()
            }
            .save()
        );
        assert!(
            !Shortcuts {
                control: true,
                other_modifier: true,
                save: true,
                ..Default::default()
            }
            .save()
        );
        assert!(
            !Shortcuts {
                control: true,
                space: true,
                save: true,
                ..Default::default()
            }
            .run()
        );
    }

    #[test]
    fn simulation_actions_are_exclusive_and_respect_availability() {
        let space = Shortcuts {
            space: true,
            ..Default::default()
        };
        assert_eq!(space.simulation_action(false, true), SimulationAction::Start);
        assert_eq!(space.simulation_action(false, false), SimulationAction::None);
        assert_eq!(space.simulation_action(true, true), SimulationAction::TogglePause);
        assert_eq!(space.simulation_action(true, false), SimulationAction::TogglePause);
        let reset = Shortcuts {
            space: true,
            reset: true,
            ..Default::default()
        };
        assert_eq!(reset.simulation_action(true, true), SimulationAction::Reset);
        assert_eq!(reset.simulation_action(false, false), SimulationAction::Reset);
        assert_eq!(
            Shortcuts {
                save: true,
                ..Default::default()
            }
            .simulation_action(false, true),
            SimulationAction::None
        );
        assert_eq!(
            Shortcuts {
                control: true,
                save: true,
                ..Default::default()
            }
            .simulation_action(false, true),
            SimulationAction::None
        );
        let modified = Shortcuts {
            control: true,
            reset: true,
            space: true,
            save: true,
            ..Default::default()
        };
        assert_eq!(modified.simulation_action(false, true), SimulationAction::None);
        assert_eq!(
            Shortcuts {
                other_modifier: true,
                space: true,
                ..Default::default()
            }
            .simulation_action(false, true),
            SimulationAction::None
        );
    }

    #[test]
    fn space_moves_between_start_pause_and_resume_without_restarting() {
        let space = Shortcuts {
            space: true,
            ..Default::default()
        };
        let mut running = false;
        let mut paused = false;
        let mut starts = 0;
        for _ in 0..3 {
            match space.simulation_action(running, true) {
                SimulationAction::Start => {
                    starts += 1;
                    running = true;
                }
                SimulationAction::TogglePause => paused = !paused,
                _ => panic!("unexpected simulation action"),
            }
        }
        assert_eq!(starts, 1);
        assert!(!paused);
        assert!(running);
    }
}
