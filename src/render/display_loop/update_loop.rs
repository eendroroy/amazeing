use crate::maze::{BLOCK, OPEN};
use crate::render::helper::{Shortcuts, current_micros, save_maze, take_a_snap};
use crate::render::scene::MazeScene;
use macroquad::prelude::*;

pub(crate) async fn update_loop(scene: &mut MazeScene) {
    loop {
        let current_frame_start_time = current_micros();
        let shortcuts = Shortcuts::read();

        scene.clear_and_draw();

        if shortcuts.quit() {
            break;
        }

        if is_mouse_button_pressed(MouseButton::Left) {
            let (value, color) = if is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift) {
                (BLOCK, scene.colors.color_block)
            } else {
                (OPEN, scene.colors.color_open)
            };

            if let Some(node) = scene.clicked_on(mouse_position()) {
                scene.update_node(node, value, color);
            }
        }

        take_a_snap(scene, &shortcuts);
        save_maze(scene, &shortcuts);

        scene.delay_till_next_frame(current_frame_start_time);

        next_frame().await
    }
}
