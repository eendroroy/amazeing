//! The Mouse tab showing a map's text instead of the maze.

use super::*;
use crate::gui::mouse::MouseMsg;
use crate::gui::walker::Walk;

/// A small maze of rooms with its ends set, which every tab can use.
pub(super) const MAP: &str = "\
o---o---o---o
| G     |   |
o   o---o   o
|   |       |
o   o   o---o
| S         |
o---o---o---o
";

/// The app on Mouse with the maze in `text`, opened as `name`.
fn on_mouse(window: &mut Window_, name: &str, text: &str) -> App {
    let mut app = app();
    go(&mut app, Tab::Mouse);
    app.show(name.into(), crate::file::parse_maze(text).unwrap());
    assert_eq!(app.tab, Tab::Mouse);
    window.settle(&mut app, 3);
    app
}

/// The lines the pieces on the canvas make, read as they lie there, and whether all of them are in sight.
fn read(window: &mut Window_, app: &mut App) -> (String, bool) {
    let known = ["o", "+", "|", "---", " S ", " G "];
    let mut pieces = window.texts(app);
    pieces.retain(|(text, ..)| known.contains(&text.as_str()));
    let whole = pieces.iter().all(|&(.., whole)| whole);
    let canvas = &app.session().canvas;
    let x = |col: usize| canvas.screen_of(egui::Pos2::ZERO, canvas.node(1, col).unwrap()).x;
    let cell = x(1) - x(0);
    let least = |axis: fn(egui::Pos2) -> f32| pieces.iter().map(|(_, r, _)| axis(r.center())).fold(f32::MAX, f32::min);
    let (left, top) = (least(|at| at.x), least(|at| at.y));
    let mut lines: Vec<Vec<char>> = vec![];
    for (text, rect, _) in &pieces {
        let row = ((rect.center().y - top) / cell).round() as usize;
        let middle = ((rect.center().x - left) / cell * 2.0).round() as usize;
        let from = middle - text.len() / 2;
        lines.resize(lines.len().max(row + 1), vec![]);
        let line = &mut lines[row];
        line.resize(line.len().max(from + text.len()), ' ');
        text.chars().enumerate().for_each(|(at, letter)| line[from + at] = letter);
    }
    let text = lines.iter().map(|line| line.iter().collect::<String>() + "\n").collect();
    (text, whole)
}

#[test]
fn text_shows_the_file_as_it_is_but_for_what_the_mouse_has_not_seen() {
    let mut window = Window_::new();
    let mut app = on_mouse(&mut window, "a.txt", MAP);
    assert_eq!(read(&mut window, &mut app).0, "", "the maze shows first");

    window.press(&mut app, egui::Key::T, egui::Modifiers::NONE);
    let (seen, _) = read(&mut window, &mut app);
    assert_ne!(seen, MAP, "a wall it has not seen is not given away");
    assert_eq!(seen.matches('o').count(), MAP.matches('o').count());

    app.mouse_update(MouseMsg::OnlyKnown(false));
    assert_eq!(read(&mut window, &mut app), (MAP.to_owned(), true));
    let marks = app.session().canvas.marks().to_vec();
    window.press(&mut app, egui::Key::T, egui::Modifiers::NONE);
    assert_eq!(read(&mut window, &mut app).0, "");
    assert_eq!(app.session().canvas.marks(), marks, "the marks are the same in both");
}

#[test]
fn a_maze_of_no_map_shows_the_text_it_would_be_saved_as_with_the_outer_wall_in_sight() {
    let mut window = Window_::new();
    let rooms = "square\n 1  1  1  0  1\n 0  0  1  0  1\n 1  1  1  1  1";
    let mut app = on_mouse(&mut window, "a.maze", rooms);
    app.mouse_update(MouseMsg::OnlyKnown(false));
    app.mouse_update(MouseMsg::Text(true));
    window.settle(&mut app, 2);
    let written = crate::micromouse::map_text(app.session().canvas.maze()).unwrap();
    assert_eq!(read(&mut window, &mut app), (written, true));
}

#[test]
fn switching_leaves_the_run_and_the_view_alone_and_stays_on_mouse() {
    let mut window = Window_::new();
    let mut app = on_mouse(&mut window, "a.txt", MAP);
    app.mouse_update(MouseMsg::Start);
    window.settle(&mut app, 6);
    app.walk(Walk::Pause);
    let now = |app: &App| {
        let run = app.mouse.run.as_ref().unwrap();
        (run.mouse.at(), run.mouse.tallies(), app.can_step_mouse_back(), app.session().canvas.zoom())
    };
    let before = now(&app);
    assert!(before.2, "it is on its way");
    window.press(&mut app, egui::Key::T, egui::Modifiers::NONE);
    window.settle(&mut app, 2);
    assert!(app.mouse.text && now(&app) == before);
    assert_eq!(app.current_settings().mouse_text, Some(true), "it is remembered");

    go(&mut app, Tab::Solve);
    assert_eq!(read(&mut window, &mut app).0, "", "the other tabs show the maze");
    window.press(&mut app, egui::Key::T, egui::Modifiers::NONE);
    go(&mut app, Tab::Mouse);
    assert_ne!(read(&mut window, &mut app).0, "", "and it is text again back here");
}

#[test]
fn text_too_small_to_read_is_drawn_as_lines() {
    let mut window = Window_::touched(375.0, 812.0);
    let mut app = app();
    go(&mut app, Tab::Mouse);
    app.show_contest_maze(32, 4);
    app.mouse_update(MouseMsg::OnlyKnown(false));
    window.settle(&mut app, 3);
    let meshes = |window: &mut Window_, app: &mut App| {
        let shapes = window.shapes(app);
        shapes.iter().filter(|shape| matches!(shape, egui::Shape::Mesh(_))).count()
    };
    let maze = meshes(&mut window, &mut app);
    app.mouse_update(MouseMsg::Text(true));
    assert_eq!(meshes(&mut window, &mut app), maze + 1, "the walls, over the rooms");
    assert_eq!(read(&mut window, &mut app).0, "");
}
