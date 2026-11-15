use crate::maze::Node;
use crate::render::helper::{
    Shortcuts, current_micros, display_all_paths, handle_mouse_click, solve_maze, spawn_all_paths, take_a_snap,
};
use crate::render::scene::MazeScene;
use macroquad::prelude::*;
use std::sync::mpsc::{Receiver, TryRecvError};

/// Background search for alternative paths plus the endpoints it was started for.
type PendingPaths = (Receiver<Vec<Vec<Node>>>, Node, Node);

pub(crate) async fn solve_loop(scene: &mut MazeScene, start: Option<Node>, end: Option<Node>) {
    let sources = &mut start.into_iter().collect::<Vec<_>>();
    let mut destination = end;
    if let Some(start) = start {
        scene.display_source(start);
    }
    if let Some(end) = end {
        scene.display_destination(end);
    }
    let mut initial_selection = start.is_some() && end.is_some();
    let mut path: Vec<Node> = vec![];
    let mut alternatives: Vec<Vec<Node>> = vec![];
    let mut pending: Option<PendingPaths> = None;

    loop {
        let current_frame_start_time = current_micros();
        let shortcuts = Shortcuts::read();

        scene.clear_and_draw();

        if shortcuts.quit() {
            break;
        }

        let clicked = is_mouse_button_pressed(MouseButton::Left);
        if clicked {
            handle_mouse_click(scene, sources, &mut destination, mouse_position());
        }
        if clicked || initial_selection {
            initial_selection = false;
            if !sources.is_empty()
                && let Some(destination) = destination
            {
                path.iter().chain(alternatives.iter().flatten()).for_each(|node| {
                    if sources.first().unwrap().ne(node) && destination.ne(node) {
                        scene.display_open(*node)
                    }
                });
                alternatives.clear();
                pending = None;

                path = solve_maze(
                    &scene.maze,
                    *sources.first().unwrap(),
                    destination,
                    &scene.context.procedure,
                    scene.context.heuristic,
                    &mut None,
                );

                path.iter().for_each(|node| {
                    if sources.first().unwrap().ne(node) && destination.ne(node) {
                        scene.display_path(*node)
                    }
                });

                if scene.context.all_paths {
                    let source = *sources.first().unwrap();
                    pending = Some((
                        spawn_all_paths(&scene.maze, source, destination, scene.context.max_paths),
                        source,
                        destination,
                    ));
                }
            }
        }

        if let Some((receiver, source, destination)) = &pending {
            match receiver.try_recv() {
                Ok(found) => {
                    display_all_paths(scene, &found, *source, *destination);
                    alternatives = found;
                    pending = None;
                }
                Err(TryRecvError::Empty) => {}
                Err(TryRecvError::Disconnected) => pending = None,
            }
        }

        take_a_snap(scene, &shortcuts);

        scene.delay_till_next_frame(current_frame_start_time);

        next_frame().await
    }
}
