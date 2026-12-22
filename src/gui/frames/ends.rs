//! The start and goal pins, their rings and highlights, and thin walls.

use super::*;

/// An app showing a maze of `size` by `size` made with a fixed seed, its ends chosen for it.
fn made(shape: UnitShape, size: usize) -> App {
    let mut app = app();
    (app.forms.create.shape, app.forms.create.rows, app.forms.create.cols) = (shape, size, size);
    (app.forms.create.keep_seed, app.forms.create.seed) = (true, 7);
    app.new_grid();
    app.generate_maze(false);
    app
}

/// The circles drawn at each end's centre, start first.
fn end_circles(window: &mut Window_, app: &mut App) -> [Vec<egui::epaint::CircleShape>; 2] {
    let shapes = window.shapes(app);
    let session = app.session();
    let (start, goal) = session.selection().endpoints().unwrap();
    [start, goal].map(|end| {
        let at = session.canvas.screen_of(app.snapshot.area.min, end);
        let circle = |shape: &egui::Shape| match shape {
            egui::Shape::Circle(circle) if circle.center.distance(at) < 0.5 => Some(*circle),
            _ => None,
        };
        shapes.iter().filter_map(circle).collect()
    })
}

/// The colour of the border drawn along each end's cell, start first, if there is one.
fn end_borders(window: &mut Window_, app: &mut App) -> [Option<egui::Color32>; 2] {
    let shapes = window.shapes(app);
    let session = app.session();
    let (start, goal) = session.selection().endpoints().unwrap();
    [start, goal].map(|end| {
        let corners = session.canvas.screen_corners(app.snapshot.area.min, end);
        shapes.iter().find_map(|shape| match shape {
            egui::Shape::Path(path) if path.closed && path.points == corners => match path.stroke.color {
                egui::epaint::ColorMode::Solid(colour) => Some(colour),
                egui::epaint::ColorMode::UV(_) => None,
            },
            _ => None,
        })
    })
}

/// How far apart two colours are, in the channel that differs most.
fn colour_gap(a: egui::Color32, b: egui::Color32) -> u8 {
    let (a, b) = (a.to_array(), b.to_array());
    (0..3).map(|i| a[i].abs_diff(b[i])).max().unwrap()
}

#[test]
fn the_ends_show_at_the_smallest_fitted_zoom_on_every_shape_without_hiding_other_cells() {
    let mut window = Window_::new();
    for shape in UnitShape::ALL {
        let mut app = made(shape, 81);
        // Long enough for the ring that points out new ends to go.
        window.settle(&mut app, 40);
        let circles = end_circles(&mut window, &mut app);
        let borders = end_borders(&mut window, &mut app);
        let session = app.session();
        let (start, goal) = session.selection().endpoints().unwrap();
        for (((end, name), circles), border) in [(start, "start"), (goal, "goal")].into_iter().zip(circles).zip(borders)
        {
            // Cells this small have no room for a whole pin, so nothing is drawn over the cells
            // around them: the cell is highlighted inside a border along its own sides.
            let room = session.canvas.room(end);
            assert!(room * 0.8 < PIN_RADIUS + 1.0, "{shape}: the {name}'s cell has room {room}");
            assert!(circles.is_empty(), "{shape}: the {name} has a pin over other cells: {circles:?}");
            assert!(border.is_some(), "{shape}: the {name}'s cell has no border");
        }
    }
}

/// The inner side of the ring drawn around each end, start first, if there is one.
fn end_rings(window: &mut Window_, app: &mut App) -> [Option<f32>; 2] {
    end_circles(window, app).map(|circles| {
        let ring = circles.iter().find(|c| c.fill == egui::Color32::TRANSPARENT);
        ring.map(|ring| ring.radius - ring.stroke.width / 2.0)
    })
}

#[test]
fn a_ring_closes_in_on_a_new_end_then_goes() {
    let mut window = Window_::new();
    let mut app = made(UnitShape::Square, 130);
    let [first, goal] = end_rings(&mut window, &mut app);
    let first = first.expect("no ring around the new start");
    assert!(goal.is_some(), "no ring around the new goal");
    let [second, _] = end_rings(&mut window, &mut app);
    let second = second.expect("the ring went at once");
    assert!(second < first, "the ring stays at {first} and {second}");
    window.settle(&mut app, 30);
    let session = app.session();
    let (start, _) = session.selection().endpoints().unwrap();
    let reach = session.canvas.neighbours_reach(start);
    assert_eq!(end_rings(&mut window, &mut app), [None, None], "the rings stay");

    // Picking a start points it out again; the goal stays where it was and gets no ring.
    let canvas = &app.session().canvas;
    let (rows, cols) = (canvas.maze().rows(), canvas.maze().cols());
    let other = (0..rows)
        .flat_map(|row| (0..cols).map(move |col| (row, col)))
        .find(|&(row, col)| canvas.maze().data[row][col] == OPEN && (row, col) != (start.row, start.col))
        .unwrap();
    app.pick_end(other, false);
    let [start_ring, goal_ring] = end_rings(&mut window, &mut app);
    assert!(start_ring.is_some_and(|ring| ring > reach), "no ring around the picked start: {start_ring:?}");
    assert_eq!(goal_ring, None);
}

#[test]
fn a_highlighted_end_s_border_shifts_between_its_colour_and_the_edge() {
    let mut window = Window_::new();
    let mut app = made(UnitShape::Square, 130);
    window.settle(&mut app, 2);
    let scheme = &app.style.scheme;
    let (source, edge) = (canvas::color(scheme.color_source), canvas::contrast(canvas::color(scheme.color_bg)));
    // Thirty frames a twentieth of a second apart, more than one shift and back.
    let borders: Vec<egui::Color32> = (0..30).map(|_| end_borders(&mut window, &mut app)[0].unwrap()).collect();
    let nearest = |to: egui::Color32| borders.iter().map(|&border| colour_gap(border, to)).min().unwrap();
    assert!(nearest(source) <= 12, "never near the start's colour: {borders:?}");
    assert!(nearest(edge) <= 12, "never near the edge colour: {borders:?}");
}

#[test]
fn ends_in_cells_with_room_draw_the_whole_pin_inside_the_cell() {
    let mut window = Window_::new();
    for shape in UnitShape::ALL {
        let mut app = made(shape, 5);
        window.settle(&mut app, 2);
        let circles = end_circles(&mut window, &mut app);
        let session = app.session();
        let (start, goal) = session.selection().endpoints().unwrap();
        for ((end, name), circles) in [(start, "start"), (goal, "goal")].into_iter().zip(circles) {
            let inner = session.canvas.room(end);
            assert!(inner * 0.8 >= PIN_RADIUS + 1.0, "{shape}: the {name}'s cell has room {inner}");
            assert!(!circles.is_empty(), "{shape}: no {name} pin");
            for circle in &circles {
                let far = circle.radius + circle.stroke.width / 2.0;
                assert!(far <= PIN_RADIUS + 1.0 && far <= inner, "{shape}: the {name}'s {circle:?} leaves its cell");
            }
        }
        let start = &end_circles(&mut window, &mut app)[0];
        assert!(
            start
                .iter()
                .any(|c| c.radius == PIN_RADIUS && c.fill != egui::Color32::TRANSPARENT),
            "{shape}"
        );
    }
}

#[test]
fn thin_walls_draw_a_bar_on_every_wall_and_keep_cells_clickable() {
    let mut window = Window_::new();
    let mut app = solved(UnitShape::Hexagon);
    // How many bars there are, and how thick the first is on screen.
    let bars = |window: &mut Window_, app: &mut App| -> (usize, f32) {
        let wall = canvas::color(app.style.scheme.color_block);
        let shapes = window.shapes(app);
        let mesh = |shape: &egui::Shape| match shape {
            egui::Shape::Mesh(mesh) if !mesh.vertices.is_empty() => Some(mesh.clone()),
            _ => None,
        };
        // Bars are the mesh drawn in nothing but the wall colour.
        let walls = shapes
            .iter()
            .filter_map(mesh)
            .find(|mesh| mesh.vertices.iter().all(|v| v.color == wall));
        walls.map_or((0, 0.0), |mesh| (mesh.vertices.len() / 4, mesh.vertices[0].pos.distance(mesh.vertices[3].pos)))
    };
    window.settle(&mut app, 2);
    assert_eq!(bars(&mut window, &mut app).0, 0);
    app.style.thin_walls = true;
    window.settle(&mut app, 2);
    let maze = app.session().canvas.maze().clone();
    let expected = walls::maze_walls(&maze, &walls::outlines(&maze, 1.0), 1.0).len();
    assert!(expected > 0);
    let (count, thin) = bars(&mut window, &mut app);
    assert_eq!(count, expected);

    // View ▸ Wall thickness redraws the bars at the new thickness.
    app.style.wall_width = 8.0;
    window.settle(&mut app, 2);
    let (count, thick) = bars(&mut window, &mut app);
    // The view panel may still be settling on its width, so the scale is read from the frame just drawn.
    let scale = app.session().canvas.scale();
    assert_eq!(count, expected);
    assert!((thick - (8.0 * scale).max(1.0)).abs() < 0.01 && thick > thin, "{thin} then {thick} at {scale}");

    // A wall cell is drawn as nothing, yet a click on it still edits it.
    go(&mut app, Tab::Build);
    let session = app.session();
    let blocked = (0..maze.rows() * maze.cols()).find(|&i| maze.data[i / maze.cols()][i % maze.cols()] == BLOCK);
    let node = session
        .canvas
        .node(blocked.unwrap() / maze.cols(), blocked.unwrap() % maze.cols())
        .unwrap();
    let at = session.canvas.screen_of(app.snapshot.area.min, node);
    app.tool = Tool::Open;
    window.click(&mut app, at, egui::Modifiers::NONE);
    window.settle(&mut app, 2);
    assert_eq!(app.session().canvas.maze()[node], OPEN);
}

#[test]
fn walls_only_shows_units_while_grid_is_blank() {
    let mut window = Window_::new();
    let mut app = app();
    app.forms.create.shape = UnitShape::Square;
    app.forms.create.rows = 5;
    app.forms.create.cols = 5;
    assert!(app.new_grid());
    app.style.walls_only = true;
    let tint =
        canvas::color(app.style.scheme.color_bg).lerp_to_gamma(canvas::color(app.style.scheme.color_block), 0.28);
    let count = |window: &mut Window_, app: &mut App| {
        window
            .shapes(app)
            .iter()
            .filter(|shape| match shape {
                egui::Shape::Path(path) if path.closed => {
                    matches!(path.stroke.color, egui::epaint::ColorMode::Solid(color) if color == tint)
                }
                _ => false,
            })
            .count()
    };
    window.settle(&mut app, 2);
    assert_eq!(count(&mut window, &mut app), 25);
    app.session_mut().set_draft(false);
    assert_eq!(count(&mut window, &mut app), 0);
}
