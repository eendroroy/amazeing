use crate::maze::{Maze, Node, OPEN};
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
    let mut paths_requested: Option<(Node, Node)> = None;
    let mut previous_mouse = mouse_position();

    loop {
        let current_frame_start_time = current_micros();
        let shortcuts = Shortcuts::read();

        scene.clear_and_draw();

        if shortcuts.quit() {
            break;
        }

        let clicked = is_mouse_button_pressed(MouseButton::Left);
        let mouse = mouse_position();
        let shift = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
        let moved_to_new_endpoint = follow_target(
            &scene.maze,
            is_key_down(KeyCode::F),
            previous_mouse,
            mouse,
            if shift { destination } else { sources.first().copied() },
            || scene.clicked_on(mouse),
        );
        previous_mouse = mouse;
        if clicked {
            handle_mouse_click(scene, sources, &mut destination, mouse);
        } else if moved_to_new_endpoint {
            handle_mouse_click(scene, sources, &mut destination, mouse);
        }
        if clicked || moved_to_new_endpoint || initial_selection {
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
                paths_requested = None;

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

                scene.display_source(*sources.first().unwrap());
                scene.display_destination(destination);
            }
        }

        if let Some((receiver, source, pending_destination)) = &pending {
            match receiver.try_recv() {
                Ok(found) => {
                    if sources.first() == Some(source) && Some(*pending_destination) == destination {
                        display_all_paths(scene, &found, *source, *pending_destination);
                        alternatives = found;
                        paths_requested = Some((*source, *pending_destination));
                    }
                    pending = None;
                }
                Err(TryRecvError::Empty) => {}
                Err(TryRecvError::Disconnected) => pending = None,
            }
        }
        if scene.context.all_paths
            && let Some(source) = sources.first().copied()
            && let Some(destination) = destination
            && pending.is_none()
            && paths_requested != Some((source, destination))
        {
            pending =
                Some((spawn_all_paths(&scene.maze, source, destination, scene.context.max_paths), source, destination));
            paths_requested = Some((source, destination));
        }

        take_a_snap(scene, &shortcuts);

        scene.delay_till_next_frame(current_frame_start_time);

        next_frame().await
    }
}

fn follow_target(
    maze: &Maze,
    following: bool,
    previous_mouse: (f32, f32),
    mouse: (f32, f32),
    current: Option<Node>,
    hit_test: impl FnOnce() -> Option<Node>,
) -> bool {
    following && previous_mouse != mouse && hit_test().is_some_and(|node| maze[node] == OPEN && Some(node) != current)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maze::{BLOCK, NodeFactory, UnitShape};

    #[test]
    fn following_requires_mouse_movement_and_a_different_open_cell() {
        let mut maze = Maze::new(UnitShape::Square, 2, 2, OPEN);
        let factory = NodeFactory::new(2, 2);
        let source = factory.at(0, 0).unwrap();
        let open = factory.at(1, 0).unwrap();
        let block = factory.at(0, 1).unwrap();
        maze[block] = BLOCK;
        let previous = (0.0, 0.0);
        let moved = (1.0, 0.0);

        assert!(follow_target(&maze, true, previous, moved, Some(source), || Some(open)));
        assert!(follow_target(&maze, true, previous, moved, None, || Some(open)));
        assert!(!follow_target(&maze, false, previous, moved, Some(source), || Some(open)));
        assert!(!follow_target(&maze, true, previous, previous, Some(source), || Some(open)));
        assert!(!follow_target(&maze, true, previous, moved, Some(source), || Some(source)));
        assert!(!follow_target(&maze, true, previous, moved, Some(source), || Some(block)));
        assert!(!follow_target(&maze, true, previous, moved, Some(source), || None));
    }
}
