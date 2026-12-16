//! A maze of floors: stairs marked, one floor shown at a time with the one below ghosted.

use super::*;

/// An app showing a made maze of three square floors, start on the first and goal on the last.
fn stacked() -> App {
    let mut app = app();
    let create = &mut app.forms.create;
    (create.shape, create.rows, create.cols, create.floors) = (UnitShape::Square, 9, 11, 3);
    app.new_grid();
    let canvas = &app.session().canvas;
    let (rows, cols) = (canvas.maze.rows(), canvas.maze.cols());
    let cells: Vec<(usize, usize)> = (0..rows)
        .flat_map(|row| (0..cols).map(move |col| (row, col)))
        .filter(|&(row, col)| canvas.node(row, col).is_some() && canvas.maze.data[row][col] != crate::maze::VOID)
        .collect();
    let (first, last) = (cells[0], cells[cells.len() - 1]);
    app.pick_end(first, false);
    app.pick_end(last, true);
    (app.forms.create.seed, app.forms.create.keep_seed) = (7, true);
    app.generate_maze(false);
    app
}

/// Filled triangles in a stair's colour: the stair marks.
fn triangles(shapes: &[egui::Shape]) -> usize {
    let paint = |pair: usize| {
        let rgb = crate::geometry::centres::pair_color(pair);
        egui::Color32::from_rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
    };
    shapes
        .iter()
        .filter(|shape| {
            matches!(shape, egui::Shape::Path(path)
                if path.points.len() == 3 && path.closed && (path.fill == paint(0) || path.fill == paint(1)))
        })
        .count()
}

#[test]
fn stairs_are_marked_and_page_keys_show_one_floor_at_a_time() {
    let mut window = Window_::new();
    let mut app = stacked();
    window.settle(&mut app, 3);
    let maze = &app.session().canvas.maze;
    assert_eq!(maze.floors(), 3);
    assert_eq!(maze.live_stairs().count(), 2);
    let shapes = window.shapes(&mut app);
    assert_eq!(triangles(&shapes), 4, "a mark at both ends of each stair");
    let whole = app.session().canvas.zoom();
    window.press(&mut app, egui::Key::PageDown, egui::Modifiers::NONE);
    window.settle(&mut app, 2);
    assert_eq!(app.session().canvas.floor(), Some(0));
    assert!(app.session().canvas.zoom() > whole * 1.5, "one floor fills the canvas");
    for _ in 0..3 {
        window.press(&mut app, egui::Key::PageDown, egui::Modifiers::NONE);
    }
    assert_eq!(app.session().canvas.floor(), Some(2), "no floor past the last");
    for _ in 0..3 {
        window.press(&mut app, egui::Key::PageUp, egui::Modifiers::NONE);
    }
    assert_eq!(app.session().canvas.floor(), None, "up past the first shows them all");
}

#[test]
fn a_screen_reader_hears_the_floors_and_where_the_ends_are() {
    let app = stacked();
    let canvas = &app.session().canvas;
    let pins = [(app.session().selection.sources[0], crate::gui::canvas::Pin::Start)];
    let said = canvas.describe(&pins);
    assert!(said.starts_with("Maze, square grid, 3 floors of 9 rows by 11 columns, start on floor 1"), "{said}");
}
