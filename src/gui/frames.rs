//! Runs whole frames of the window without opening one, so every panel, menu and canvas is drawn.

use super::canvas::{self, PIN_RADIUS};
use super::menus::{Tool, Window};
use super::{App, Launch, Options, Tab, panels, settings};
use crate::engine::{GeneratorKind, HeatKind, SolverKind, farthest_from};
use crate::geometry::walls;
use crate::gui::lighting::{self, EffectMode};
use crate::maze::{BLOCK, Maze, OPEN, UnitShape};
use clap::ValueEnum;
use eframe::egui;
use std::path::PathBuf;

/// A window of this size, in points.
const SCREEN: (f32, f32) = (1200.0, 800.0);

/// Runs a frame and drops its textures, which nothing paints here.
fn run(ctx: &egui::Context, input: egui::RawInput, ui: impl FnMut(&mut egui::Ui)) {
    ctx.run_ui(input, ui).textures_delta.clear();
}

struct Window_ {
    ctx: egui::Context,
    time: f64,
    size: egui::Vec2,
}

impl Window_ {
    fn new() -> Self {
        Self::sized(SCREEN.0, SCREEN.1)
    }

    fn sized(width: f32, height: f32) -> Self {
        Self {
            ctx: egui::Context::default(),
            time: 0.0,
            size: egui::vec2(width, height),
        }
    }

    /// One frame with these events and modifiers.
    fn frame(&mut self, app: &mut App, events: Vec<egui::Event>, _modifiers: egui::Modifiers) {
        self.time += 0.05;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, self.size)),
            time: Some(self.time),
            events,
            ..Default::default()
        };
        run(&self.ctx, input, |ui| app.frame(ui));
    }

    /// Everything drawn in one quiet frame, with groups opened up.
    fn shapes(&mut self, app: &mut App) -> Vec<egui::Shape> {
        fn collect(shape: &egui::Shape, out: &mut Vec<egui::Shape>) {
            match shape {
                egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| collect(shape, out)),
                shape => out.push(shape.clone()),
            }
        }
        self.time += 0.05;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, self.size)),
            time: Some(self.time),
            ..Default::default()
        };
        let mut output = self.ctx.run_ui(input, |ui| app.frame(ui));
        output.textures_delta.clear();
        let mut shapes = vec![];
        output.shapes.iter().for_each(|clipped| collect(&clipped.shape, &mut shapes));
        shapes
    }

    /// Each piece of text drawn in a frame, where it is, and whether its clip rectangle shows all of it.
    fn texts(&mut self, app: &mut App) -> Vec<(String, egui::Rect, bool)> {
        self.time += 0.05;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, self.size)),
            time: Some(self.time),
            ..Default::default()
        };
        let mut output = self.ctx.run_ui(input, |ui| app.frame(ui));
        output.textures_delta.clear();
        let mut texts = vec![];
        for clipped in &output.shapes {
            if let egui::Shape::Text(text) = &clipped.shape {
                let rect = text.visual_bounding_rect();
                texts.push((text.galley.text().to_owned(), rect, clipped.clip_rect.expand(0.5).contains_rect(rect)));
            }
        }
        texts
    }

    /// A few quiet frames, so animations tick and layouts settle.
    fn settle(&mut self, app: &mut App, frames: usize) {
        for _ in 0..frames {
            self.frame(app, vec![], egui::Modifiers::NONE);
        }
    }

    fn press(&mut self, app: &mut App, key: egui::Key, modifiers: egui::Modifiers) {
        let event = |pressed| egui::Event::Key {
            key,
            physical_key: Some(key),
            pressed,
            repeat: false,
            modifiers,
        };
        self.frame(app, vec![event(true), event(false)], modifiers);
    }

    fn click(&mut self, app: &mut App, at: egui::Pos2, modifiers: egui::Modifiers) {
        let button = |pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers,
        };
        self.frame(app, vec![egui::Event::PointerMoved(at)], modifiers);
        self.frame(app, vec![button(true)], modifiers);
        self.frame(app, vec![button(false)], modifiers);
    }

    /// Drags across the points, one frame each.
    fn drag(&mut self, app: &mut App, points: &[egui::Pos2]) {
        let (first, last) = (points[0], points[points.len() - 1]);
        let button = |pos, pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        self.frame(app, vec![egui::Event::PointerMoved(first), button(first, true)], egui::Modifiers::NONE);
        for &point in &points[1..] {
            self.frame(app, vec![egui::Event::PointerMoved(point)], egui::Modifiers::NONE);
        }
        self.frame(app, vec![button(last, false)], egui::Modifiers::NONE);
    }
}

/// Changes tab as the tab buttons do.
fn go(app: &mut App, tab: Tab) {
    app.tab = tab;
    app.enter_tab();
}

fn app() -> App {
    let options = Options {
        maze: None,
        scheme: None,
        launch: Launch::Open,
    };
    App::new(options, settings::Settings::default())
}

/// An app showing a made maze of this shape with both ends picked.
fn solved(shape: UnitShape) -> App {
    let mut app = app();
    (app.forms.create.shape, app.forms.create.rows, app.forms.create.cols) = (shape, 11, 11);
    app.new_grid();
    let canvas = &app.session.as_ref().unwrap().canvas;
    let (rows, cols) = (canvas.maze.rows(), canvas.maze.cols());
    let cells: Vec<(usize, usize)> = (0..rows)
        .flat_map(|row| (0..cols).map(move |col| (row, col)))
        .filter(|&(row, col)| canvas.node(row, col).is_some())
        .collect();
    let (first, last) = (cells[0], cells[cells.len() - 1]);
    app.pick_end(first, false);
    app.pick_end(last, true);
    // One maze every time, so that what a test sees of its runs never depends on chance.
    (app.forms.create.seed, app.forms.create.keep_seed) = (7, true);
    app.generate_maze(false);
    app
}

#[test]
fn every_tab_draws_a_frame_in_each_state() {
    let mut window = Window_::new();
    let mut app = app();
    window.settle(&mut app, 2);
    for tab in [Tab::Build, Tab::Solve] {
        go(&mut app, tab);
        window.settle(&mut app, 2);
    }

    // A blank grid being drawn on.
    (app.forms.create.rows, app.forms.create.cols) = (9, 9);
    app.new_grid();
    for tab in [Tab::Build, Tab::Solve] {
        go(&mut app, tab);
        window.settle(&mut app, 2);
    }

    // A made maze, solved, with a heatmap and every path.
    let mut app = solved(UnitShape::Square);
    app.forms.solve.heatmap = Some(HeatKind::Order);
    app.forms.solve.all_paths = true;
    for tab in [Tab::Build, Tab::Solve] {
        go(&mut app, tab);
        window.settle(&mut app, 3);
    }
    app.forms.solve.heatmap = Some(HeatKind::Distance);
    go(&mut app, Tab::Solve);
    app.resolve();
    window.settle(&mut app, 3);

    // A watched run, paused and resumed.
    app.watch_solve();
    window.settle(&mut app, 4);
    app.session.as_mut().unwrap().toggle_pause();
    window.settle(&mut app, 2);
    app.session.as_mut().unwrap().toggle_pause();
    window.settle(&mut app, 20);

    // A race between solvers, with the results and statistics shown.
    app.forms.compare = vec![SolverKind::Bfs.into(), SolverKind::AStar.into()];
    app.start_race();
    window.settle(&mut app, 6);
    app.window = Some(Window::Statistics);
    window.settle(&mut app, 2);
    app.watch_solve();
    window.settle(&mut app, 20);
}

#[test]
fn every_shape_draws_on_every_tab() {
    let mut window = Window_::new();
    for shape in UnitShape::ALL {
        let mut app = solved(shape);
        for tab in [Tab::Build, Tab::Solve] {
            go(&mut app, tab);
            window.settle(&mut app, 2);
        }
        go(&mut app, Tab::Solve);
        app.watch_solve();
        window.settle(&mut app, 4);
    }
}

#[test]
fn the_menus_draw_with_and_without_a_maze() {
    let mut window = Window_::new();
    for made in [false, true] {
        let mut app = if made { solved(UnitShape::Hexagon) } else { app() };
        window.settle(&mut app, 1);
        for tab in [Tab::Build, Tab::Solve] {
            go(&mut app, tab);
            run(&window.ctx, egui::RawInput::default(), |ui| {
                app.file_menu(ui);
                app.edit_menu(ui);
                app.view_sections(ui);
                app.menu_bar(ui);
            });
        }
        if made {
            app.session.as_mut().unwrap().clear_selection();
            run(&window.ctx, egui::RawInput::default(), |ui| app.edit_menu(ui));
        }
    }
}

#[test]
fn every_window_draws() {
    let mut window = Window_::new();
    for made in [false, true] {
        let mut app = if made { solved(UnitShape::Square) } else { app() };
        for open in [Window::Library, Window::Save, Window::Presets, Window::Statistics, Window::Help] {
            app.window = Some(open);
            window.settle(&mut app, 2);
        }
    }
}

#[test]
fn shortcuts_change_tools_and_start_runs() {
    let mut window = Window_::new();
    let mut app = solved(UnitShape::Square);
    go(&mut app, Tab::Build);
    window.settle(&mut app, 1);
    for (tool, _, key) in Tool::ALL {
        window.press(&mut app, key, egui::Modifiers::NONE);
        assert_eq!(app.tool == tool, app.tools().any(|(t, _, _)| t == tool), "{tool:?}");
    }
    // Space watches on each tab; the same key pauses and resumes.
    for tab in [Tab::Build, Tab::Solve] {
        go(&mut app, tab);
        window.press(&mut app, egui::Key::Space, egui::Modifiers::NONE);
        window.settle(&mut app, 3);
        window.press(&mut app, egui::Key::Space, egui::Modifiers::NONE);
        window.settle(&mut app, 3);
    }
    // Undo and redo, fit, and the race keys.
    let command = egui::Modifiers::COMMAND;
    go(&mut app, Tab::Build);
    window.press(&mut app, egui::Key::Z, command);
    window.press(&mut app, egui::Key::Z, egui::Modifiers { shift: true, ..command });
    go(&mut app, Tab::Solve);
    app.forms.compare = vec![SolverKind::Bfs.into()];
    app.start_race();
    window.settle(&mut app, 3);
    for key in [egui::Key::Space, egui::Key::R, egui::Key::Num0, egui::Key::Space] {
        window.press(&mut app, key, egui::Modifiers::NONE);
        window.settle(&mut app, 2);
    }
}

#[test]
fn clicks_pick_the_ends_and_strokes_draw_cells() {
    let mut window = Window_::new();
    let mut app = app();
    (app.forms.create.rows, app.forms.create.cols) = (9, 9);
    app.new_grid();
    window.settle(&mut app, 3);
    let area = app.snapshot.area;
    assert!(area.width() > 100.0);
    let at = |x: f32, y: f32| egui::pos2(area.min.x + area.width() * x, area.min.y + area.height() * y);

    app.tool = Tool::Start;
    window.click(&mut app, at(0.3, 0.3), egui::Modifiers::NONE);
    app.tool = Tool::Goal;
    window.click(&mut app, at(0.7, 0.7), egui::Modifiers::NONE);
    app.tool = Tool::Start;
    window.click(
        &mut app,
        at(0.5, 0.5),
        egui::Modifiers {
            shift: true,
            ..Default::default()
        },
    );
    let selection = &app.session.as_ref().unwrap().selection;
    // Shift adds a second start.
    assert!(selection.sources.len() == 2 && selection.destination.is_some());

    for tool in [Tool::Open, Tool::Wall, Tool::Mud, Tool::Water, Tool::Erase] {
        app.tool = tool;
        let path: Vec<egui::Pos2> = (1..8).map(|i| at(0.1 + 0.1 * i as f32, 0.5)).collect();
        window.drag(&mut app, &path);
    }
    assert!(
        app.session
            .as_ref()
            .unwrap()
            .canvas
            .maze
            .data
            .iter()
            .flatten()
            .any(|&cell| cell == OPEN)
    );
    app.tool = Tool::Start;
    window.drag(&mut app, &[at(0.4, 0.4), at(0.5, 0.5), at(0.6, 0.6)]);

    // Dragging an end while holding F, on Solve.
    app.generate_maze(false);
    go(&mut app, Tab::Solve);
    window.settle(&mut app, 2);
    let hold = egui::Event::Key {
        key: egui::Key::F,
        physical_key: Some(egui::Key::F),
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    };
    window.frame(&mut app, vec![egui::Event::PointerMoved(at(0.2, 0.2)), hold], egui::Modifiers::NONE);
    window.frame(&mut app, vec![egui::Event::PointerMoved(at(0.8, 0.8))], egui::Modifiers::NONE);
}

#[test]
fn a_phone_screen_leaves_the_maze_the_width_and_most_of_the_height() {
    const PHONE: (f32, f32) = (375.0, 812.0);
    let mut window = Window_::sized(PHONE.0, PHONE.1);
    let mut app = app();
    (app.forms.create.rows, app.forms.create.cols) = (11, 11);
    app.new_grid();
    app.generate_maze(false);
    for folded in [false, true] {
        app.style.folded = folded;
        for tab in [Tab::Build, Tab::Solve] {
            go(&mut app, tab);
            window.settle(&mut app, 3);
            let area = app.snapshot.area;
            let least = if folded { 500.0 } else { 300.0 };
            assert!(area.width() >= PHONE.0 - 1.0, "{area:?}");
            assert!(area.height() >= least, "folded {folded}, tab {}: {area:?}", tab as u8);
        }
    }

    // Build's tools wrap onto two lines at most and the other tabs' fit one; each hint fits one line.
    let line = PHONE.0 - 16.0;
    for (tab, lines) in [(Tab::Build, 2.0), (Tab::Solve, 1.0)] {
        go(&mut app, tab);
        let mut height = 0.0;
        egui::__run_test_ui(|ui| {
            let area = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(line, 400.0));
            ui.scope_builder(egui::UiBuilder::new().max_rect(area), |ui| {
                height = ui.horizontal_wrapped(|ui| app.tool_strip(ui)).response.rect.height();
            });
        });
        assert!(height <= lines * 40.0, "tab {}: the tools are {height} high", tab as u8);
    }
    let mut hints = vec![];
    for (tool, ..) in Tool::ALL {
        app.tool = tool;
        hints.push(app.hint(true));
    }
    app.new_grid();
    app.tool = Tool::Start;
    hints.push(app.hint(true));
    app.session = None;
    hints.push(app.hint(true));
    for hint in hints {
        let mut width = 0.0;
        egui::__run_test_ui(|ui| width = ui.add(egui::Label::new(hint).extend()).rect.width());
        assert!(width <= line, "'{hint}' is {width} wide");
    }
}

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
    let session = app.session.as_ref().unwrap();
    let (start, goal) = session.selection.endpoints().unwrap();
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
    let session = app.session.as_ref().unwrap();
    let (start, goal) = session.selection.endpoints().unwrap();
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
        let session = app.session.as_ref().unwrap();
        let (start, goal) = session.selection.endpoints().unwrap();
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
    let session = app.session.as_ref().unwrap();
    let (start, _) = session.selection.endpoints().unwrap();
    let reach = session.canvas.neighbours_reach(start);
    assert_eq!(end_rings(&mut window, &mut app), [None, None], "the rings stay");

    // Picking a start points it out again; the goal stays where it was and gets no ring.
    let canvas = &app.session.as_ref().unwrap().canvas;
    let (rows, cols) = (canvas.maze.rows(), canvas.maze.cols());
    let other = (0..rows)
        .flat_map(|row| (0..cols).map(move |col| (row, col)))
        .find(|&(row, col)| canvas.maze.data[row][col] == OPEN && (row, col) != (start.row, start.col))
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
        let session = app.session.as_ref().unwrap();
        let (start, goal) = session.selection.endpoints().unwrap();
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
    let maze = app.session.as_ref().unwrap().canvas.maze.clone();
    let expected = walls::maze_walls(&maze, &walls::outlines(&maze, 1.0), 1.0).len();
    assert!(expected > 0);
    let (count, thin) = bars(&mut window, &mut app);
    assert_eq!(count, expected);

    // View ▸ Wall thickness redraws the bars at the new thickness.
    app.style.wall_width = 8.0;
    window.settle(&mut app, 2);
    let (count, thick) = bars(&mut window, &mut app);
    // The view panel may still be settling on its width, so the scale is read from the frame just drawn.
    let scale = app.session.as_ref().unwrap().canvas.scale();
    assert_eq!(count, expected);
    assert!((thick - (8.0 * scale).max(1.0)).abs() < 0.01 && thick > thin, "{thin} then {thick} at {scale}");

    // A wall cell is drawn as nothing, yet a click on it still edits it.
    go(&mut app, Tab::Build);
    let session = app.session.as_ref().unwrap();
    let blocked = (0..maze.rows() * maze.cols()).find(|&i| maze.data[i / maze.cols()][i % maze.cols()] == BLOCK);
    let node = session
        .canvas
        .node(blocked.unwrap() / maze.cols(), blocked.unwrap() % maze.cols())
        .unwrap();
    let at = session.canvas.screen_of(app.snapshot.area.min, node);
    app.tool = Tool::Open;
    window.click(&mut app, at, egui::Modifiers::NONE);
    window.settle(&mut app, 2);
    assert_eq!(app.session.as_ref().unwrap().canvas.maze[node], OPEN);
}

#[test]
fn results_wait_for_each_watched_run_to_end() {
    let mut window = Window_::new();
    let mut app = solved(UnitShape::Square);
    go(&mut app, Tab::Solve);
    app.show_route();
    window.settle(&mut app, 1);
    assert_eq!(app.watched(), [false], "a drawn route is no secret");
    app.watch_solve();
    window.settle(&mut app, 1);
    assert_eq!(app.watched(), [true]);
    app.session.as_mut().unwrap().toggle_pause();
    window.settle(&mut app, 2);
    assert_eq!(app.watched(), [true], "nor while paused");
    app.session.as_mut().unwrap().toggle_pause();
    for _ in 0..200 {
        if !app.session.as_ref().unwrap().is_running() {
            break;
        }
        window.settle(&mut app, 1);
    }
    assert_eq!(app.watched(), [false]);

    // In a race each lane shows its numbers when it arrives.
    // One step a frame, so that lanes arriving on different steps arrive in different frames.
    app.forms.speed = 20.0;
    app.forms.compare = vec![SolverKind::Bfs.into(), SolverKind::Dfs.into()];
    app.start_race();
    window.settle(&mut app, 1);
    assert!(app.watched().iter().all(|&watched| watched), "{:?}", app.watched());
    let mut seen_one_done = false;
    for _ in 0..2000 {
        let race = app.race.as_ref().unwrap();
        if !race.is_running() {
            break;
        }
        let watched = app.watched();
        for (index, lane) in race.lanes.iter().enumerate() {
            assert_eq!(watched[index], lane.place.is_none(), "lane {index}");
        }
        seen_one_done |= watched.contains(&false);
        window.settle(&mut app, 1);
    }
    assert!(app.watched().iter().all(|&watched| !watched));
    assert!(seen_one_done, "one lane arrived before the other");
}

#[test]
fn the_grid_shown_at_start_fills_the_canvas_but_a_chosen_one_keeps_its_size() {
    let mut window = Window_::new();
    let mut app = app();
    let cells = app.forms.create.rows * app.forms.create.cols;
    window.settle(&mut app, 3);
    let create = &app.forms.create;
    let maze = &app.session.as_ref().unwrap().canvas.maze;
    assert_eq!((maze.rows(), maze.cols()), (create.rows, create.cols));
    assert!(create.cols > create.rows, "a wide canvas gets more columns: {}×{}", create.rows, create.cols);
    let kept = create.rows * create.cols;
    assert!(kept.abs_diff(cells) * 5 < cells, "about as many cells: {kept} for {cells}");

    let mut app = solved(UnitShape::Square);
    window.settle(&mut app, 3);
    assert_eq!((app.forms.create.rows, app.forms.create.cols), (11, 11));
}

#[test]
fn a_close_request_asks_before_discarding() {
    let mut window = Window_::new();
    let mut app = solved(UnitShape::Square);
    app.session.as_mut().unwrap().unsaved = true;
    window.settle(&mut app, 1);
    let mut input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(SCREEN.0, SCREEN.1))),
        ..Default::default()
    };
    input
        .viewports
        .entry(egui::ViewportId::ROOT)
        .or_default()
        .events
        .push(egui::ViewportEvent::Close);
    run(&window.ctx, input, |ui| app.frame(ui));
    window.settle(&mut app, 2);
    assert!(app.prompts.confirm.is_some());
}

#[test]
fn a_maze_opened_by_path_shows() {
    let mut window = Window_::new();
    let mut app = app();
    app.show(PathBuf::from("shown.maze"), Maze::new(UnitShape::Hexagon, 5, 5, OPEN));
    window.settle(&mut app, 3);
}

#[test]
fn a_goal_the_maze_could_not_open_is_dropped_instead_of_solved_from() {
    let mut window = Window_::new();
    for shape in UnitShape::ALL {
        let mut app = solved(shape);
        let session = app.session.as_ref().unwrap();
        for node in session.selection.sources.iter().chain(&session.selection.destination) {
            assert_eq!(session.canvas.maze[*node], OPEN, "{shape}");
        }
        go(&mut app, Tab::Solve);
        window.settle(&mut app, 2);
    }
}

#[test]
fn generate_needs_no_picks_and_ends_at_the_farthest_cell() {
    let mut window = Window_::new();
    for &generator in GeneratorKind::value_variants() {
        let mut app = app();
        (app.forms.create.shape, app.forms.create.rows, app.forms.create.cols) = (UnitShape::Square, 11, 11);
        app.forms.create.generator = generator;
        app.new_grid();
        window.settle(&mut app, 1);
        if matches!(generator, GeneratorKind::Classical | GeneratorKind::Chartres) {
            // Too small a grid for a labyrinth, or not its shape.
            assert!(app.build_refusal().is_some(), "{generator}");
            continue;
        }
        if generator.needs_destination() {
            assert!(app.build_refusal().is_some(), "{generator}");
            app.generate_maze(false);
            assert!(app.session.as_ref().unwrap().draft, "{generator}");
            continue;
        }
        assert_eq!(app.build_refusal(), None, "{generator}");
        app.generate_maze(false);
        let session = app.session.as_ref().unwrap();
        let maze = &session.canvas.maze;
        let (start, goal) = session.selection.endpoints().unwrap_or_else(|| panic!("{generator}"));
        assert!(start != goal && maze[start] == OPEN && maze[goal] == OPEN, "{generator}");
        assert!(session.auto_goal && session.message.is_none(), "{generator}");
        go(&mut app, Tab::Solve);
        assert_eq!(app.session.as_ref().unwrap().path_len(), 0, "the route waits for Solve");
        app.show_route();
        assert!(app.session.as_ref().unwrap().path_len() > 1, "{generator}");
        window.settle(&mut app, 1);
    }
}

#[test]
fn a_chosen_goal_is_chosen_again_but_a_picked_one_stays() {
    let mut app = app();
    (app.forms.create.shape, app.forms.create.rows, app.forms.create.cols) = (UnitShape::Square, 15, 15);
    app.forms.create.keep_seed = true;
    app.new_grid();
    for seed in 1..=8 {
        app.forms.create.seed = seed;
        app.generate_maze(false);
        let session = app.session.as_ref().unwrap();
        let (start, goal) = session.selection.endpoints().unwrap();
        assert_eq!(Some(goal), farthest_from(&session.canvas.maze, start), "seed {seed}");
        assert!(session.auto_goal && session.message.is_none(), "seed {seed}");
    }

    // A goal picked on Solve is kept when the same maze is made again.
    go(&mut app, Tab::Solve);
    let session = app.session.as_ref().unwrap();
    let (start, goal) = session.selection.endpoints().unwrap();
    let maze = &session.canvas.maze;
    let picked = (0..maze.rows() * maze.cols())
        .map(|index| (index / maze.cols(), index % maze.cols()))
        .find(|&(row, col)| maze.data[row][col] == OPEN && (row, col) != (start.row, start.col))
        .filter(|&(row, col)| (row, col) != (goal.row, goal.col))
        .unwrap();
    app.pick_end(picked, true);
    assert!(!app.session.as_ref().unwrap().auto_goal);
    go(&mut app, Tab::Build);
    app.generate_maze(false);
    let session = app.session.as_ref().unwrap();
    let goal = session.selection.destination.unwrap();
    assert_eq!((goal.row, goal.col), picked);
    assert!(!session.auto_goal && session.message.is_none());
}

#[test]
fn a_light_custom_scheme_draws_light_panels_and_dark_pin_outlines() {
    let mut window = Window_::new();
    let mut app = solved(UnitShape::Square);
    app.style.custom = Some(crate::cli::light_example());
    app.set_theme(super::themes::CUSTOM);
    window.settle(&mut app, 2);
    assert_eq!(window.ctx.theme(), egui::Theme::Light);
    assert!(!window.ctx.global_style().visuals.dark_mode);
    let outlined = |window: &mut Window_, app: &mut App, edge: egui::Color32| {
        window.shapes(app).iter().any(|shape| {
            matches!(shape,
            egui::Shape::Circle(circle) if circle.stroke.color == edge && circle.radius >= PIN_RADIUS)
        })
    };
    assert!(outlined(&mut window, &mut app, egui::Color32::BLACK));
    app.set_theme("twilight-aurora");
    window.settle(&mut app, 2);
    assert_eq!(window.ctx.theme(), egui::Theme::Dark);
    assert!(outlined(&mut window, &mut app, egui::Color32::WHITE));
}

#[test]
fn an_overlay_draws_its_three_shares_in_place_of_the_lanes() {
    let mut window = Window_::new();
    let mut app = app();
    app.show(PathBuf::from("o.maze"), Maze::new(UnitShape::Square, 11, 11, OPEN));
    app.pick_end((0, 0), false);
    app.pick_end((10, 10), true);
    go(&mut app, Tab::Solve);
    // On an open grid the two spread differently, so each has cells of its own.
    app.forms.solve.solver = SolverKind::Dfs;
    app.forms.compare = vec![SolverKind::GreedyBestFirst.into()];
    app.show_route();
    let colors = |window: &mut Window_, app: &mut App| -> std::collections::HashSet<egui::Color32> {
        let meshes = window.shapes(app).into_iter().filter_map(|shape| match shape {
            egui::Shape::Mesh(mesh) => Some(mesh.vertices.iter().map(|vertex| vertex.color).collect::<Vec<_>>()),
            _ => None,
        });
        meshes.flatten().collect()
    };
    let scheme = app.style.scheme.clone();
    let shares = [scheme.color_visiting, scheme.color_path, scheme.color_visiting_peak].map(canvas::color);
    window.settle(&mut app, 2);
    let lanes = colors(&mut window, &mut app);
    assert!(!lanes.contains(&shares[0]) && !lanes.contains(&shares[2]), "settled lanes show no trail");

    app.forms.overlay = Some(1);
    window.settle(&mut app, 2);
    let laid = colors(&mut window, &mut app);
    assert!(shares.iter().all(|share| laid.contains(share)), "every share is drawn");
}

#[test]
fn the_statistics_window_is_wide_enough_for_every_solver() {
    let mut window = Window_::new();
    let mut app = solved(UnitShape::Square);
    go(&mut app, Tab::Solve);
    app.forms.compare = vec![
        SolverKind::Bfs.into(),
        SolverKind::AStar.into(),
        SolverKind::Dijkstra.into(),
        SolverKind::BidirectionalBfs.into(),
        SolverKind::GreedyBestFirst.into(),
    ];
    app.start_race();
    app.window = Some(Window::Statistics);
    for _ in 0..200 {
        if !app.race.as_ref().is_some_and(|race| race.is_running()) {
            break;
        }
        window.settle(&mut app, 1);
    }
    window.settle(&mut app, 2);
    let texts = window.texts(&mut app);
    // The window is drawn after the panels, from its title on.
    let title = texts
        .iter()
        .position(|(text, ..)| text == "Statistics")
        .expect("the window is open");
    for (solver, _) in &app.session.as_ref().unwrap().view.compared {
        let name = solver.title();
        let shown = texts[title..].iter().find(|(text, ..)| *text == name);
        assert!(shown.is_some_and(|&(_, _, whole)| whole), "{name} is cut off: {shown:?}");
    }
}

#[test]
fn the_solve_form_says_when_the_heuristic_may_overestimate_on_the_shape() {
    use crate::cli::ArgHeuristic;
    let note = |shape, heuristic| {
        let mut app = solved(shape);
        go(&mut app, Tab::Solve);
        app.forms.solve.solver = SolverKind::AStar;
        app.forms.solve.heuristic = heuristic;
        let mut window = Window_::new();
        window.texts(&mut app);
        window
            .texts(&mut app)
            .iter()
            .any(|(text, ..)| text.contains("may overestimate"))
    };
    assert!(note(UnitShape::Hexagon, ArgHeuristic::Manhattan));
    assert!(!note(UnitShape::Hexagon, ArgHeuristic::Hex));
    assert!(!note(UnitShape::Square, ArgHeuristic::Manhattan));
}

#[test]
fn each_compared_solver_runs_with_its_own_heuristic() {
    use crate::cli::ArgHeuristic;
    use crate::gui::forms::Contender;
    let mut app = solved(UnitShape::Square);
    go(&mut app, Tab::Solve);
    app.forms.solve.solver = SolverKind::AStar;
    app.forms.solve.heuristic = ArgHeuristic::Landmarks;
    let with = |solver, heuristic| Contender { solver, heuristic };
    app.forms.compare =
        vec![with(SolverKind::AStar, ArgHeuristic::Dijkstra), with(SolverKind::Bfs, ArgHeuristic::Dijkstra)];
    app.show_route();
    let mut window = Window_::new();
    window.settle(&mut app, 2);
    let texts = window.texts(&mut app);
    let shown = |wanted: &str| texts.iter().filter(|(text, ..)| text == wanted).count();
    // A picker for each solver that takes a heuristic, and none for bfs.
    assert_eq!(shown("Heuristic"), 2);
    let compared = &app.session.as_ref().unwrap().view.compared;
    let names: Vec<String> = compared.iter().map(|(contender, _)| contender.title()).collect();
    assert_eq!(names, ["A Star (Landmarks)", "A Star (Dijkstra)", "BFS"]);
    // Both find a shortest route; landmarks looks at fewer cells to do it.
    let (guided, blind) = (&compared[0].1, &compared[1].1);
    assert_eq!(guided.path.len(), blind.path.len());
    assert!(guided.visited < blind.visited, "{} against {}", guided.visited, blind.visited);
    // The statistics table names them so.
    app.window = Some(Window::Statistics);
    let texts = window.texts(&mut app);
    assert!(texts.iter().any(|(text, ..)| text == "A Star (Landmarks)"));

    // Changing a compared solver's heuristic runs it again.
    app.forms.compare[0].heuristic = ArgHeuristic::Auto;
    window.settle(&mut app, 2);
    let compared = &app.session.as_ref().unwrap().view.compared;
    assert_eq!(compared[1].0.to_string(), "a-star (auto)");
}

#[test]
fn the_view_panel_opens_and_closes_beside_the_canvas_and_is_remembered() {
    let mut window = Window_::new();
    let mut app = solved(UnitShape::Square);
    assert!(!app.style.view_open, "closed the first time");
    window.settle(&mut app, 12);
    let alone = app.snapshot.area.width();

    window.press(&mut app, egui::Key::V, egui::Modifiers::NONE);
    window.settle(&mut app, 12);
    assert!(app.style.view_open);
    let beside = app.snapshot.area.width();
    window.press(&mut app, egui::Key::V, egui::Modifiers::NONE);
    window.settle(&mut app, 12);
    assert!(!app.style.view_open);
    assert!(alone - beside > 150.0, "the canvas takes the panel's room: {beside} then {alone}");
    assert_eq!(app.current_settings().view_panel, Some(false));

    let remembered = settings::Settings {
        view_panel: Some(false),
        ..Default::default()
    };
    let options = Options {
        maze: None,
        scheme: None,
        launch: Launch::Open,
    };
    assert!(!App::new(options, remembered).style.view_open);

    app.toggle_view();
    window.settle(&mut app, 12);
    assert!(app.style.view_open);
    assert!((app.snapshot.area.width() - beside).abs() < 1.0);
}

#[test]
fn the_view_settings_change_what_the_menu_did() {
    let mut window = Window_::new();
    let mut app = solved(UnitShape::Square);
    window.settle(&mut app, 2);
    app.set_theme("fjord");
    window.settle(&mut app, 2);
    assert_eq!(app.style.theme, "fjord");
    assert_eq!(app.style.scheme.color_bg, super::themes::bundled("fjord").unwrap().color_bg);
    assert!(super::themes::all().iter().all(|(name, _)| *name != super::themes::CUSTOM), "custom only when given");
}

#[test]
fn a_phone_shows_the_view_settings_as_a_tab_of_the_sheet() {
    let mut window = Window_::sized(375.0, 812.0);
    let mut app = solved(UnitShape::Square);
    window.settle(&mut app, 3);
    let wide = app.snapshot.area.width();
    assert!(wide >= 374.0, "no right panel on a phone: {wide}");

    window.press(&mut app, egui::Key::V, egui::Modifiers::NONE);
    window.settle(&mut app, 3);
    assert!(app.style.sheet_view && !app.style.view_open, "the wide panel's choice is left alone");
    assert!(app.view_shown());
    assert!(app.snapshot.area.width() >= 374.0);
    // The sheet grows to its scrolling limit, and the maze keeps the rest.
    assert!(app.snapshot.area.height() >= 0.3 * 812.0, "{:?}", app.snapshot.area);

    go(&mut app, Tab::Solve);
    app.style.sheet_view = false;
    window.settle(&mut app, 2);
    assert!(!app.view_shown());
}

#[test]
fn a_phone_gives_the_maze_most_of_the_screen_and_opens_the_settings_over_it() {
    let mut window = Window_::sized(375.0, 812.0);
    let mut app = solved(UnitShape::Square);
    window.settle(&mut app, 3);
    assert_eq!(app.style.layout, super::Layout::Portrait);
    assert!(app.style.folded, "a phone's settings start folded");
    let area = app.snapshot.area;
    assert!(area.height() >= 0.6 * 812.0, "{area:?}");
    // Open settings cover the maze instead of shrinking it.
    app.style.folded = false;
    window.settle(&mut app, 3);
    assert_eq!(app.snapshot.area, area);
}

#[test]
fn a_phones_video_settings_open_over_the_maze_from_the_chip() {
    let mut window = Window_::sized(375.0, 812.0);
    let mut app = solved(UnitShape::Square);
    window.settle(&mut app, 3);
    let bare = app.snapshot.area;
    app.recorder.on = true;
    window.settle(&mut app, 3);
    let armed = app.snapshot.area;
    assert_eq!(armed.size(), bare.size(), "turning the recorder on keeps the maze's room");
    app.toggle_video_page();
    window.settle(&mut app, 3);
    assert!(app.video_page_shown());
    assert_eq!(app.snapshot.area, armed, "the video settings cover the maze instead of shrinking it");
    // A second tap closes it, and turning the recorder off forgets it.
    app.toggle_video_page();
    assert!(!app.video_page_shown() && app.style.folded);
    app.toggle_video_page();
    app.recorder.on = false;
    window.settle(&mut app, 2);
    assert!(!app.style.sheet_video);
}

/// A finger's tap at `at`, as a browser sends it: touch, pointer press, then release and the
/// pointer gone.
fn tap(window: &mut Window_, app: &mut App, at: egui::Pos2) {
    let touch = |phase| egui::Event::Touch {
        device_id: egui::TouchDeviceId(1),
        id: egui::TouchId(1),
        phase,
        pos: at,
        force: None,
    };
    let button = |pressed| egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    let none = egui::Modifiers::NONE;
    window.frame(app, vec![touch(egui::TouchPhase::Start), egui::Event::PointerMoved(at), button(true)], none);
    window.frame(app, vec![touch(egui::TouchPhase::End), button(false), egui::Event::PointerGone], none);
}

#[test]
fn a_dropdown_in_a_phones_settings_opens_and_keeps_them_open() {
    let mut window = Window_::sized(375.0, 812.0);
    let mut app = solved(UnitShape::Square);
    window.settle(&mut app, 3);
    app.style.folded = false;
    window.settle(&mut app, 3);
    let area = app.snapshot.area;
    let top = area.bottom() - (area.height() * 0.6).round();
    // The shape picker, under the Maze heading and its Generate | Map switch.
    tap(&mut window, &mut app, egui::pos2(area.left() + 40.0, top + 65.0));
    window.settle(&mut app, 3);
    assert!(!app.style.folded, "the settings stay open");
    assert!(egui::Popup::is_any_open(&window.ctx), "the shape list is open");
    // The list's first shape, under the button.
    tap(&mut window, &mut app, egui::pos2(area.left() + 60.0, top + 111.0));
    window.settle(&mut app, 3);
    assert!(!app.style.folded, "picking keeps the settings open");
    assert_eq!(app.forms.create.shape, UnitShape::Triangle);
}

#[test]
fn changing_an_effect_by_hand_makes_the_mode_custom() {
    let mut app = app();
    for mode in [EffectMode::Calm, EffectMode::All, EffectMode::Custom] {
        app.set_effect_mode(mode);
        let before = app.style.effects;
        app.effects_set_by_hand(before);
        assert_eq!(app.effect_mode(), mode, "nothing changed");
        app.style.effects.along.trail = !app.style.effects.along.trail;
        let changed = app.style.effects;
        app.effects_set_by_hand(before);
        assert_eq!(app.effect_mode(), EffectMode::Custom);
        assert_eq!(app.style.effects, lighting::Effects { calm: false, ..changed }, "the controls stay as set");
    }
}

#[test]
fn the_effects_section_fits_beside_the_maze_at_every_size() {
    // The quick picks and Custom's controls draw on a phone, a tablet and a desktop.
    for (width, height) in [(375.0, 812.0), (768.0, 1024.0), (SCREEN.0, SCREEN.1)] {
        let mut window = Window_::sized(width, height);
        let mut app = solved(UnitShape::Square);
        app.style.view_open = true;
        app.style.sheet_view = true;
        app.style.folded = false;
        for mode in EffectMode::ALL {
            app.set_effect_mode(mode);
            window.settle(&mut app, 2);
            assert_eq!(app.effect_mode(), mode, "{width}×{height}");
            // What a mode disables is off.
            let allowed = mode.allows();
            let effects = app.style.effects;
            assert!(allowed.moving || (!effects.ripple && !effects.along.pop), "{mode:?}");
            assert!(allowed.light || !effects.torch, "{mode:?}");
        }
    }
}

#[test]
fn a_phone_on_its_side_has_a_drawer_and_one_top_row() {
    let mut window = Window_::sized(812.0, 375.0);
    let mut app = solved(UnitShape::Square);
    window.settle(&mut app, 3);
    assert_eq!(app.style.layout, super::Layout::Landscape);
    let area = app.snapshot.area;
    assert!(area.height() >= 0.6 * 375.0, "{area:?}");
    assert!(area.left() > 150.0, "the drawer is at the left: {area:?}");
    assert_eq!(super::Layout::of(egui::vec2(SCREEN.0, SCREEN.1)), super::Layout::Desktop);
}

#[test]
fn two_fingers_pinch_the_maze_without_painting() {
    let mut window = Window_::sized(375.0, 812.0);
    let mut app = solved(UnitShape::Square);
    app.tool = Tool::Wall;
    window.settle(&mut app, 3);
    let area = app.snapshot.area;
    let before = app.session.as_ref().unwrap().canvas.maze.data.clone();
    let scale = app.session.as_ref().unwrap().canvas.scale();
    let middle = area.center();
    let touch = |id: u64, phase: egui::TouchPhase, x: f32| egui::Event::Touch {
        device_id: egui::TouchDeviceId(1),
        id: egui::TouchId(id),
        phase,
        pos: middle + egui::vec2(x, 0.0),
        force: None,
    };
    // A browser moves the pointer with the first finger too.
    let start = vec![
        egui::Event::PointerMoved(middle),
        touch(1, egui::TouchPhase::Start, -20.0),
        touch(2, egui::TouchPhase::Start, 20.0),
    ];
    window.frame(&mut app, start, egui::Modifiers::NONE);
    for step in 1..=5 {
        let d = 20.0 + 10.0 * step as f32;
        window.frame(
            &mut app,
            vec![touch(1, egui::TouchPhase::Move, -d), touch(2, egui::TouchPhase::Move, d)],
            egui::Modifiers::NONE,
        );
    }
    window.frame(
        &mut app,
        vec![touch(1, egui::TouchPhase::End, -70.0), touch(2, egui::TouchPhase::End, 70.0)],
        egui::Modifiers::NONE,
    );
    window.settle(&mut app, 2);
    let session = app.session.as_ref().unwrap();
    assert!(session.canvas.scale() > scale * 1.5, "{} from {scale}", session.canvas.scale());
    assert_eq!(session.canvas.maze.data, before, "nothing painted");
}

#[test]
fn a_phones_labels_are_in_the_bundled_fonts() {
    let mut window = Window_::sized(375.0, 812.0);
    let mut app = solved(UnitShape::Square);
    window.settle(&mut app, 2);
    let font = egui::FontId::proportional(14.0);
    // A character no font has is drawn as the replacement glyph; a drawable one is not.
    let drawn = |c: char| {
        window.ctx.fonts_mut(|fonts| {
            let galley = fonts.layout_no_wrap(c.to_string(), font.clone(), egui::Color32::WHITE);
            galley.rows[0].glyphs[0].uv_rect
        })
    };
    let replacement = drawn('\u{0378}');
    assert_ne!(drawn('A'), replacement);
    let missing: Vec<char> = "·".chars().filter(|&c| drawn(c) == replacement).collect();
    assert!(missing.is_empty(), "{missing:?}");
}

#[test]
fn a_stroke_that_becomes_a_pinch_is_taken_back() {
    let mut window = Window_::sized(375.0, 812.0);
    let mut app = solved(UnitShape::Square);
    app.tool = Tool::Mud;
    window.settle(&mut app, 3);
    let before = app.session.as_ref().unwrap().canvas.maze.data.clone();
    let undo = app.session.as_ref().unwrap().can_undo();
    let middle = app.snapshot.area.center();
    let touch = |id: u64, phase: egui::TouchPhase, x: f32| egui::Event::Touch {
        device_id: egui::TouchDeviceId(1),
        id: egui::TouchId(id),
        phase,
        pos: middle + egui::vec2(x, 0.0),
        force: None,
    };
    let button = |pressed: bool, x: f32| egui::Event::PointerButton {
        pos: middle + egui::vec2(x, 0.0),
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    let none = egui::Modifiers::NONE;
    // The first finger lands alone, as a press, and moves a little before the second comes.
    let first = vec![
        egui::Event::PointerMoved(middle + egui::vec2(-20.0, 0.0)),
        button(true, -20.0),
        touch(1, egui::TouchPhase::Start, -20.0),
    ];
    window.frame(&mut app, first, none);
    window.frame(
        &mut app,
        vec![egui::Event::PointerMoved(middle + egui::vec2(-30.0, 0.0)), touch(1, egui::TouchPhase::Move, -30.0)],
        none,
    );
    assert_ne!(app.session.as_ref().unwrap().canvas.maze.data, before, "the first finger draws");
    window.frame(&mut app, vec![touch(2, egui::TouchPhase::Start, 30.0)], none);
    for step in 1..=4 {
        let d = 30.0 + 10.0 * step as f32;
        let moves = vec![
            egui::Event::PointerMoved(middle + egui::vec2(-d, 0.0)),
            touch(1, egui::TouchPhase::Move, -d),
            touch(2, egui::TouchPhase::Move, d),
        ];
        window.frame(&mut app, moves, none);
    }
    let ends = vec![
        touch(2, egui::TouchPhase::End, 70.0),
        touch(1, egui::TouchPhase::End, -70.0),
        button(false, -70.0),
        egui::Event::PointerGone,
    ];
    window.frame(&mut app, ends, none);
    window.settle(&mut app, 2);
    let session = app.session.as_ref().unwrap();
    assert_eq!(session.canvas.maze.data, before, "the stroke is taken back");
    assert_eq!(session.can_undo(), undo);
}

#[test]
fn flow_floods_a_watched_build_from_its_start_while_the_light_is_on() {
    for flow in [true, false] {
        let mut window = Window_::new();
        let mut app = app();
        app.style.effects.along.flow = flow;
        app.style.effects.torch = !flow;
        (app.forms.create.rows, app.forms.create.cols) = (9, 9);
        app.new_grid();
        app.pick_end((0, 0), false);
        app.forms.speed = 100_000.0;
        app.generate_maze(true);
        for _ in 0..200 {
            if !app.session.as_ref().unwrap().is_running() {
                break;
            }
            window.settle(&mut app, 1);
        }
        let session = app.session.as_ref().unwrap();
        assert!(!session.is_running());
        assert!(session.canvas.is_flooding());
        if flow {
            let (effects, light) = app.lighting();
            assert!(light.is_some() && effects.along().flow, "the light stays on while it floods");
        }
        window.settle(&mut app, 150);
        assert!(!app.session.as_ref().unwrap().canvas.is_flooding(), "the flood ends with the settle");
        assert!(app.lighting().1.is_none(), "and the light goes out");
    }
}

#[test]
fn a_watched_generation_ends_without_a_band_and_then_the_light_goes_out() {
    let mut window = Window_::new();
    let mut app = app();
    app.style.effects.ripple = true;
    (app.forms.create.rows, app.forms.create.cols) = (9, 9);
    app.new_grid();
    app.pick_end((0, 0), false);
    app.forms.speed = 100_000.0;
    app.generate_maze(true);
    for _ in 0..200 {
        if !app.session.as_ref().unwrap().is_running() {
            break;
        }
        window.settle(&mut app, 1);
    }
    assert!(!app.session.as_ref().unwrap().is_running());
    assert_eq!(app.session.as_ref().unwrap().view.finale, None, "no band crosses a new maze");
    window.settle(&mut app, 150);
    assert!(app.lighting().1.is_none(), "the light goes out once the effects have faded");
}

#[test]
fn each_race_lane_has_its_own_light_which_holds_its_cell_while_paused_as_motion_goes_on() {
    let mut window = Window_::new();
    let mut app = solved(UnitShape::Square);
    app.style.effects.torch = true;
    app.style.effects.along.trail = true;
    go(&mut app, Tab::Solve);
    app.forms.speed = 20.0;
    app.forms.compare = vec![SolverKind::Bfs.into(), SolverKind::Dfs.into()];
    app.start_race();
    window.settle(&mut app, 8);
    let race = app.race.as_ref().unwrap();
    assert!(race.is_running() && !race.instant);
    assert!(
        race.lanes
            .iter()
            .all(|lane| lane.fade.fading().is_some() && lane.fade.level > 0.0)
    );
    app.race.as_mut().unwrap().paused = true;
    window.settle(&mut app, 1);
    let cells =
        |app: &App| -> Vec<_> { app.race.as_ref().unwrap().lanes.iter().map(|lane| lane.fade.fading()).collect() };
    let (time, motion, before) = (app.run_time, app.motion_time, cells(&app));
    window.settle(&mut app, 4);
    assert_eq!(app.run_time, time, "the run's clock stands still");
    assert!(app.motion_time > motion, "the motion clock goes on");
    assert_eq!(cells(&app), before, "each light stays on its lane's paused cell");
}

#[test]
fn a_paused_solve_keeps_its_newest_cell_pulsing_for_a_while_then_settles() {
    let mut window = Window_::new();
    let mut app = solved(UnitShape::Square);
    go(&mut app, Tab::Solve);
    (app.style.effects.torch, app.style.effects.ripple, app.style.effects.along.pop) = (true, true, true);
    app.forms.speed = 20.0;
    app.watch_solve();
    window.settle(&mut app, 8);
    app.session.as_mut().unwrap().toggle_pause();
    window.settle(&mut app, 2);
    let (effects, light) = app.lighting();
    assert!(app.paused_at.is_some() && app.moving(&effects), "the paused head pulses");
    assert!(light.is_some_and(|light| light.breath <= 1.0));
    // Long after pausing, once the last ripple has run, everything settles.
    let ring = crate::gui::effects::PULSE_SECONDS + 0.1;
    app.paused_at = Some(app.motion_time - lighting::PAUSED_PULSE_SECONDS - ring);
    app.motion_time += ring;
    window.settle(&mut app, 1);
    let (effects, light) = app.lighting();
    assert!(!app.moving(&effects), "nothing moves any more");
    assert_eq!(light.map(|light| light.breath), Some(1.0), "the torch is steady");
    app.session.as_mut().unwrap().toggle_pause();
    window.settle(&mut app, 1);
    assert!(app.paused_at.is_none(), "playing again forgets the pause");
}

#[test]
fn a_paused_solve_holds_its_trail_and_draws_frames_only_while_something_moves() {
    let mut window = Window_::new();
    let mut app = solved(UnitShape::Square);
    go(&mut app, Tab::Solve);
    app.style.effects.along.trail = true;
    app.forms.speed = 20.0;
    app.watch_solve();
    window.settle(&mut app, 8);
    app.session.as_mut().unwrap().toggle_pause();
    window.settle(&mut app, 1);
    let (time, motion) = (app.run_time, app.motion_time);
    window.settle(&mut app, 6);
    assert_eq!(app.run_time, time, "the trail's clock holds");
    assert!(app.motion_time > motion);
    let (effects, _) = app.lighting();
    assert!(!app.moving(&effects), "a trail alone has nothing to move while paused");
    app.style.effects.along.beacon = true;
    let (effects, _) = app.lighting();
    assert!(app.moving(&effects), "the beacon breathes on");
    app.style.effects.calm = true;
    let (effects, _) = app.lighting();
    assert!(!app.moving(&effects), "and holds still under Calm");
}

#[test]
fn a_wide_window_shows_the_hint_at_the_end_of_the_playback_row_and_the_maze_in_the_status() {
    let mut window = Window_::new();
    let mut app = solved(UnitShape::Square);
    go(&mut app, Tab::Solve);
    app.show_route();
    window.settle(&mut app, 2);
    let hint = app.hint(false);
    let texts = window.texts(&mut app);
    let reset = texts.iter().find(|(text, ..)| text == "Reset").expect("the playback row shows");
    // The hint may be cut short, but its start shows, whole, on the playback row and to its right.
    let start: String = hint.chars().take(12).collect();
    let shown = texts.iter().find(|(text, ..)| text.starts_with(&start));
    let &(_, rect, whole) = shown.unwrap_or_else(|| panic!("no hint in {texts:?}"));
    assert!(whole, "the hint is clipped");
    assert!((rect.center().y - reset.1.center().y).abs() < 4.0, "{rect:?} and {:?}", reset.1);
    assert!(rect.min.x > reset.1.max.x);
    // The status names the maze and gives the solve's result and the zoom.
    let maze = &app.session.as_ref().unwrap().canvas.maze;
    let grid = format!("Square {} x {}", maze.rows(), maze.cols());
    for wanted in [grid.as_str(), "route", "visited"] {
        assert!(texts.iter().any(|(text, ..)| text == wanted), "no {wanted} in the status");
    }
    assert!(texts.iter().any(|(text, ..)| text.ends_with('%')), "no zoom in the status");
}

#[test]
fn every_build_setting_shows_under_a_heading_without_opening_anything() {
    let mut app = app();
    go(&mut app, Tab::Build);
    app.forms.create.generator = GeneratorKind::Dfs;
    // Tall enough that the whole form is in view.
    let mut window = Window_::sized(1200.0, 1600.0);
    window.settle(&mut app, 2);
    let texts = window.texts(&mut app);
    let shown = |wanted: &str| texts.iter().any(|(text, ..)| text == wanted);
    for wanted in [
        "Maze",
        "Method",
        "Routes and loops",
        "Ground",
        "Alternate routes",
        "Extra loops",
        "Braid",
        "Sparse",
        "Terrain",
    ] {
        assert!(shown(wanted), "{wanted} is not shown");
    }
    assert!(!shown("More options"));
}

#[test]
fn a_changed_group_offers_its_defaults_and_they_reset_only_that_group() {
    let mut app = app();
    go(&mut app, Tab::Build);
    let mut window = Window_::sized(1200.0, 1600.0);
    window.settle(&mut app, 2);
    let defaults = |window: &mut Window_, app: &mut App| {
        window
            .texts(app)
            .into_iter()
            .filter(|(text, ..)| text == "Defaults")
            .map(|(_, rect, _)| rect.center())
            .collect::<Vec<_>>()
    };
    assert!(defaults(&mut window, &mut app).is_empty(), "nothing has changed");
    (app.forms.create.braid, app.forms.create.terrain) = (30, 10);
    let links = defaults(&mut window, &mut app);
    assert_eq!(links.len(), 2);
    // The first is the Routes and loops group's.
    window.click(&mut app, links[0], egui::Modifiers::NONE);
    assert_eq!((app.forms.create.braid, app.forms.create.terrain), (0, 10));
    assert_eq!(defaults(&mut window, &mut app).len(), 1);
}

#[test]
fn the_solve_tab_shows_its_paths_settings_under_a_heading() {
    let mut app = solved(UnitShape::Square);
    go(&mut app, Tab::Solve);
    let mut window = Window_::sized(1200.0, 1600.0);
    window.settle(&mut app, 2);
    let texts = window.texts(&mut app);
    for wanted in ["Paths", "Show every path", "Path limit"] {
        assert!(texts.iter().any(|(text, ..)| text == wanted), "{wanted} is not shown");
    }
}

#[test]
fn jumble_shows_only_for_a_generator_that_takes_a_heuristic() {
    let jumble = |generator| {
        let mut app = app();
        go(&mut app, Tab::Build);
        app.forms.create.generator = generator;
        let mut window = Window_::sized(1200.0, 1600.0);
        window.settle(&mut app, 2);
        window.texts(&mut app).iter().any(|(text, ..)| text == "Jumble")
    };
    assert!(jumble(GeneratorKind::AStar));
    assert!(!jumble(GeneratorKind::Dfs));
}

/// An app watching a 9 × 9 square maze being built, slowly enough that it is still going.
fn watching() -> (Window_, App) {
    let mut window = Window_::sized(1200.0, 1600.0);
    let mut app = app();
    (app.forms.create.shape, app.forms.create.rows, app.forms.create.cols) = (UnitShape::Square, 9, 9);
    app.new_grid();
    app.pick_end((0, 0), false);
    app.forms.speed = 1.0;
    app.generate_maze(true);
    window.settle(&mut app, 2);
    assert!(app.build_watched());
    (window, app)
}

#[test]
fn a_watched_build_locks_the_maze_settings_until_it_ends_or_is_reset() {
    let (mut window, mut app) = watching();
    let texts = window.texts(&mut app);
    assert!(texts.iter().any(|(text, ..)| text == panels::LOCKED), "the hint row says why");
    // A click on the shape picker opens nothing.
    let shape = texts.iter().find(|(text, ..)| text == "Square").unwrap().1.center();
    window.click(&mut app, shape, egui::Modifiers::NONE);
    window.settle(&mut app, 1);
    assert!(!egui::Popup::is_any_open(&window.ctx), "the shape picker is locked");
    assert!(app.build_refusal().is_some(), "Generate waits");

    // Pausing keeps the lock.
    app.session.as_mut().unwrap().toggle_pause();
    window.settle(&mut app, 2);
    assert!(app.build_watched());

    // Neither a preset nor another maze replaces the one being built, nor do clicks draw on it.
    let preset = Ok((Default::default(), Default::default(), app.look()));
    assert!(!app.apply_preset(preset));
    let before = app.session.as_ref().unwrap().canvas.maze.data.clone();
    app.request(&window.ctx.clone(), super::Discard::Sample("demo-square-ring-5x5.maze"));
    assert_eq!(app.session.as_ref().unwrap().canvas.maze.data, before);
    app.tool = Tool::Wall;
    assert!(!app.drags_cells());

    // Reset ends it.
    app.session.as_mut().unwrap().stop();
    assert!(!app.build_watched());
    // The refused sample's reason goes with the lock.
    window.settle(&mut app, 1);
    assert_eq!(app.prompts.error, None);
    assert!(!window.texts(&mut app).iter().any(|(text, ..)| text == panels::LOCKED));
}

#[test]
fn a_watched_build_unlocks_when_it_finishes() {
    let (mut window, mut app) = watching();
    app.forms.speed = 100_000.0;
    for _ in 0..200 {
        if !app.build_watched() {
            break;
        }
        window.settle(&mut app, 1);
    }
    assert!(!app.build_watched());
}

#[test]
fn a_build_drawn_at_once_never_locks_the_form() {
    let mut app = solved(UnitShape::Square);
    assert!(!app.build_watched());
    let mut window = Window_::new();
    window.settle(&mut app, 1);
    assert!(!app.build_watched());
}

#[test]
fn the_build_tab_lists_only_the_effects_a_build_shows() {
    let mut window = Window_::sized(SCREEN.0, SCREEN.1);
    let mut app = solved(UnitShape::Square);
    app.style.view_open = true;
    app.style.sheet_view = true;
    app.style.folded = false;
    app.set_effect_mode(EffectMode::Custom);
    app.style.effects.along.beacon = true;
    let listed = |window: &mut Window_, app: &mut App| {
        window.settle(app, 2);
        let texts = window.texts(app);
        ["Trail", "Reveal", "Frontier", "Beacon"].map(|name| texts.iter().any(|(text, ..)| text == name))
    };
    go(&mut app, Tab::Build);
    assert_eq!(listed(&mut window, &mut app), [true, false, false, false]);
    assert!(app.style.effects.along.beacon, "a hidden effect keeps its state");
    go(&mut app, Tab::Solve);
    assert_eq!(listed(&mut window, &mut app), [true; 4]);
}

/// A small town as PNG bytes: pale yellow roads every 20 pixels on beige, with a lake in one block.
fn town_png() -> Vec<u8> {
    let picture = image::RgbaImage::from_fn(120, 100, |x, y| {
        if x % 20 < 5 || y % 20 < 5 {
            image::Rgba([254, 240, 180, 255])
        } else if (25..40).contains(&x) && (25..40).contains(&y) {
            image::Rgba([170, 218, 255, 255])
        } else {
            image::Rgba([240, 235, 225, 255])
        }
    });
    let mut bytes = std::io::Cursor::new(vec![]);
    picture.write_to(&mut bytes, image::ImageFormat::Png).unwrap();
    bytes.into_inner()
}

#[test]
fn tune_picks_points_on_the_picture_and_applies_them() {
    use crate::engine::PickGround;
    let mut window = Window_::new();
    let mut app = mapped_town(&mut window);
    let press = |window: &mut Window_, app: &mut App, name: &str| {
        let texts = window.texts(app);
        // The last drawn: the popup is over the panel and its tools.
        let (_, rect, _) = texts
            .iter()
            .rev()
            .find(|(text, ..)| text.starts_with(name))
            .unwrap_or_else(|| panic!("no {name}"));
        window.click(app, rect.center(), egui::Modifiers::NONE);
    };
    press(&mut window, &mut app, "Tune…");
    window.settle(&mut app, 2);
    assert!(app.forms.create.map.tune.is_open());
    // A point on the picture, in its pixels of 120 x 100.
    let at = |app: &App, x: f32, y: f32| {
        let rect = app.forms.create.map.tune.picture_rect.expect("the picture");
        rect.min + egui::vec2(x / 120.0, y / 100.0) * rect.size()
    };
    app.forms.create.map.tune.ground = 2;
    let road = at(&app, 2.5, 50.0);
    window.click(&mut app, road, egui::Modifiers::NONE);
    // A second click on the marker takes it away; a third puts it back.
    window.click(&mut app, road, egui::Modifiers::NONE);
    window.click(&mut app, road, egui::Modifiers::NONE);
    app.forms.create.map.tune.ground = 1;
    let land = at(&app, 12.0, 12.0);
    window.click(&mut app, land, egui::Modifiers::NONE);
    assert!(app.forms.create.map.settings.points.is_empty(), "nothing changes before Apply");
    press(&mut window, &mut app, "Apply");
    window.settle(&mut app, 2);
    let points = &app.forms.create.map.settings.points;
    let grounds: Vec<_> = points.iter().map(|p| (p.ground, p.color)).collect();
    assert_eq!(grounds, [(PickGround::Wall, [254, 240, 180]), (PickGround::Water, [240, 235, 225])]);
    assert!(!app.forms.create.map.tune.is_open());
    // Roads and land alike are now walls and water: no streets are left.
    assert!(app.prompts.error.as_deref().is_some_and(|e| e.contains("no streets")), "{:?}", app.prompts.error);
}

#[test]
fn a_new_map_picture_lays_the_grid_out_at_a_fifth_zoom() {
    for shape in [UnitShape::Square, UnitShape::Hexagon] {
        let mut window = Window_::new();
        let mut app = app();
        app.forms.create.shape = shape;
        app.forms.create.map.on = true;
        window.settle(&mut app, 2);
        app.take_map_picture(std::path::Path::new("town.png"), Ok(town_png()));
        window.settle(&mut app, 2);
        let zoom = app.session.as_ref().unwrap().canvas.zoom();
        assert!(
            (0.17..0.23).contains(&zoom),
            "{shape}: zoom {zoom} at {} x {}",
            app.forms.create.rows,
            app.forms.create.cols
        );
    }
}

/// An app in Map with the town picture shown as streets.
fn mapped_town(window: &mut Window_) -> App {
    let mut app = app();
    (app.forms.create.shape, app.forms.create.rows, app.forms.create.cols) = (UnitShape::Square, 30, 36);
    app.forms.create.set_map_mode(true);
    assert!(app.build_refusal().is_some(), "no picture yet");
    window.settle(&mut app, 2);
    app.take_map_picture(std::path::Path::new("town.png"), Ok(town_png()));
    window.settle(&mut app, 2);
    app
}

#[test]
fn map_shows_streets_at_once_and_follows_every_change() {
    let mut window = Window_::new();
    let mut app = mapped_town(&mut window);
    let session = app.session.as_ref().expect("streets at once");
    let maze = &session.canvas.maze;
    let (start, goal) = session.selection.endpoints().expect("ends picked");
    assert!(start != goal && maze[start] == OPEN && maze[goal] == OPEN);
    assert!(!session.draft, "editable and solvable at once");
    assert!(app.maze_code().is_none(), "a map maze has no code");
    assert_eq!(app.forms.shown_grid, Some(app.grid_key()));
    // Nothing to generate or watch, and no kind to choose.
    let texts: Vec<String> = window.texts(&mut app).into_iter().map(|(text, ..)| text).collect();
    for gone in ["Watch", "Kind", "Method"] {
        assert!(!texts.iter().any(|text| text == gone), "{gone} shows in Map");
    }
    let generate = texts.iter().filter(|text| *text == "Generate").count();
    assert_eq!(generate, 1, "only the switch says Generate");
    assert!(texts.iter().any(|text| text == "Map"));
    // A setting, the shape and the size each show at once.
    let open = |app: &App| {
        app.session
            .as_ref()
            .unwrap()
            .canvas
            .maze
            .data
            .iter()
            .flatten()
            .filter(|&&c| c == OPEN)
            .count()
    };
    let before = open(&app);
    app.forms.create.map.settings.widen = 2;
    window.settle(&mut app, 2);
    assert!(open(&app) > before, "a wider road width opens more cells");
    app.forms.create.rows = 20;
    window.settle(&mut app, 2);
    assert_eq!(app.session.as_ref().unwrap().canvas.maze.rows(), 20);
    assert!(app.prompts.confirm.is_none());
}

#[test]
fn map_hand_edits_undo_and_ask_before_a_rebuild() {
    let mut window = Window_::new();
    let mut app = mapped_town(&mut window);
    window.settle(&mut app, 2);
    let session = app.session.as_ref().unwrap();
    let (start, _) = session.selection.endpoints().unwrap();
    // A road cell beside the start, walled with the Wall tool, as on any maze.
    let road = start
        .neighbours(&session.canvas.maze.unit_shape)
        .into_iter()
        .find(|&n| session.canvas.maze[n] == OPEN)
        .expect("a road beside the start");
    let at = session.canvas.screen_of(app.snapshot.area.min, road);
    app.tool = Tool::Wall;
    window.click(&mut app, at, egui::Modifiers::NONE);
    assert_eq!(app.session.as_ref().unwrap().canvas.maze[road], BLOCK, "walled by hand");
    app.session.as_mut().unwrap().undo();
    assert_eq!(app.session.as_ref().unwrap().canvas.maze[road], OPEN, "undone");
    app.session.as_mut().unwrap().redo();
    // Now a change to the map asks before the edit is lost; declining keeps it, and asks no more.
    app.forms.create.map.settings.tolerance = 25;
    window.settle(&mut app, 2);
    assert!(app.prompts.confirm.is_some(), "a rebuild asks first");
    app.prompts.confirm = None;
    window.settle(&mut app, 3);
    assert!(app.prompts.confirm.is_none(), "declined once, not asked again");
    assert_eq!(app.session.as_ref().unwrap().canvas.maze[road], BLOCK, "the edit stays");
}

#[test]
fn a_map_maze_is_solved_as_it_is() {
    let mut window = Window_::new();
    let mut app = mapped_town(&mut window);
    app.forms.solve.solver = SolverKind::Dijkstra;
    go(&mut app, Tab::Solve);
    window.settle(&mut app, 2);
    let shown = app.forms.shown_grid.clone();
    app.show_route();
    let session = app.session.as_ref().unwrap();
    assert!(session.path_len() > 1, "dijkstra finds a route");
    assert_eq!(app.forms.shown_grid, shown, "Solve keeps the map maze");
    // Walling a cell on the route changes it.
    let route: Vec<_> = session.flow_route().to_vec();
    let (before, cell) = (route.len(), route[route.len() / 2]);
    app.session
        .as_mut()
        .unwrap()
        .paint((cell.row, cell.col), BLOCK, crate::maze::Terrain::Plain);
    app.session.as_mut().unwrap().end_stroke();
    app.show_route();
    let after = app.session.as_ref().unwrap().flow_route().to_vec();
    assert!(!after.contains(&cell), "the route goes round the wall");
    assert!(after.len() != before || after != route);
}

#[test]
fn map_fits_its_picture_and_generate_gets_its_size_back() {
    let mut window = Window_::new();
    let mut app = app();
    window.settle(&mut app, 2);
    let generate = (app.forms.create.rows, app.forms.create.cols);
    app.forms.create.set_map_mode(true);
    app.take_map_picture(std::path::Path::new("town.png"), Ok(town_png()));
    window.settle(&mut app, 2);
    let fitted = (app.forms.create.rows, app.forms.create.cols);
    assert_ne!(fitted, generate, "Map lays the grid out to its picture");
    let zoom = app.session.as_ref().unwrap().canvas.zoom();
    assert!((0.17..0.23).contains(&zoom), "zoom {zoom}");
    // Back on Generate, its size returns; entering Map again fits again, as does a new shape there.
    app.forms.create.set_map_mode(false);
    assert_eq!((app.forms.create.rows, app.forms.create.cols), generate);
    app.forms.create.set_map_mode(true);
    window.settle(&mut app, 2);
    let again = (app.forms.create.rows, app.forms.create.cols);
    assert!(again.0.abs_diff(fitted.0) <= 3 && again.1.abs_diff(fitted.1) <= 3, "{again:?} against {fitted:?}");
    app.forms.create.shape = UnitShape::Square;
    app.forms.create.map.refit();
    window.settle(&mut app, 2);
    let zoom = app.session.as_ref().unwrap().canvas.zoom();
    assert!((0.17..0.23).contains(&zoom), "square zoom {zoom}");
    // A maze made in Generate is replaced by the map again on coming back.
    app.forms.create.set_map_mode(false);
    window.settle(&mut app, 2);
    app.generate_maze(false);
    window.settle(&mut app, 2);
    app.forms.create.set_map_mode(true);
    window.settle(&mut app, 2);
    assert_eq!(app.forms.shown_grid, Some(app.grid_key()), "the map is shown again");
    assert!(app.maze_code().is_none());
    // A size typed in Map stays.
    app.forms.create.rows = 50;
    window.settle(&mut app, 2);
    assert_eq!(app.forms.create.rows, 50);
}

#[test]
fn generate_cuts_its_maze_to_the_map_streets_or_land() {
    use crate::engine::MapKind;
    use crate::maze::VOID;
    let mut window = Window_::new();
    let mut app = app();
    let create = &mut app.forms.create;
    (create.shape, create.rows, create.cols, create.generator) = (UnitShape::Square, 20, 24, GeneratorKind::Dfs);
    create.map.set_picture("town.png", town_png()).unwrap();
    window.settle(&mut app, 2);
    let texts: Vec<String> = window.texts(&mut app).into_iter().map(|(text, ..)| text).collect();
    assert!(texts.iter().any(|text| text == "From map"));
    // At 5 pixels a cell, roads are every fourth row and column, and the lake covers cells 5..8.
    for (kind, inside, outside) in [(MapKind::InStreets, (4, 6), (6, 6)), (MapKind::InLand, (2, 2), (6, 6))] {
        app.forms.create.map.outline = Some(kind);
        app.generate_maze(false);
        window.settle(&mut app, 2);
        assert!(app.maze_code().is_none(), "{kind:?} has no code");
        let maze = &app.session.as_ref().unwrap().canvas.maze;
        assert_ne!(maze.data[inside.0][inside.1], VOID, "{kind:?}");
        assert_eq!(maze.data[outside.0][outside.1], VOID, "{kind:?}");
        // dfs carves a perfect maze: its open cells form a tree.
        let open: Vec<_> = (0..20)
            .flat_map(|r| (0..24).map(move |c| crate::maze::NodeFactory::new(20, 24).at(r, c).unwrap()))
            .filter(|&n| maze[n] == OPEN)
            .collect();
        assert!(open.len() > 20, "{kind:?} carved");
        let edges: usize = open
            .iter()
            .map(|n| n.neighbours(&maze.unit_shape).into_iter().filter(|&m| maze[m] == OPEN).count())
            .sum();
        assert_eq!(edges / 2, open.len() - 1, "{kind:?} perfect");
    }
    // Ground's Reset drops the outline.
    app.forms.create.reset_ground();
    assert!(app.forms.create.map.outline.is_none() && app.forms.create.map.key() == 0);
}

#[test]
fn map_builds_streets_from_openstreetmap_data() {
    use crate::engine::{CREDIT, OsmMap};
    use crate::gui::map_form::Source;
    let mut window = Window_::new();
    let mut app = app();
    app.forms.create.shape = UnitShape::Square;
    app.forms.create.set_map_mode(true);
    window.settle(&mut app, 2);
    app.forms.create.map.source = Source::Osm;
    window.settle(&mut app, 2);
    assert_eq!(app.build_refusal().as_deref(), Some("Fetch an area from OpenStreetMap first."));
    let texts: Vec<String> = window.texts(&mut app).into_iter().map(|(text, ..)| text).collect();
    for shown in ["Search", "Fetch", "OpenStreetMap"] {
        assert!(texts.iter().any(|text| text == shown), "no {shown}");
    }
    assert!(!texts.iter().any(|text| text.starts_with("Tune")), "no Tune for OpenStreetMap");
    // Data as a fetch gives it: streets at once, with the credit, at the most Detail that fits
    // and sized to keep blocks between the streets (about 20 columns here, so the fewest, 24).
    let (json, bbox) = crate::engine::osm_fixture();
    app.forms.create.map.osm.set_map(OsmMap::parse(&json, bbox).unwrap());
    window.settle(&mut app, 3);
    let session = app.session.as_ref().expect("streets");
    assert!(!session.draft && session.selection.endpoints().is_some());
    assert_eq!(app.forms.create.map.settings.detail, crate::engine::Detail::All);
    assert!((24..=28).contains(&app.forms.create.cols), "{}", app.forms.create.cols);
    assert_eq!(app.forms.shown_grid, Some(app.grid_key()));
    // Hexagons lay out fewer columns to the same width; they still get the columns wanted.
    app.forms.create.shape = UnitShape::Hexagon;
    app.forms.create.map.refit();
    window.settle(&mut app, 2);
    assert!(app.forms.create.cols >= 24, "{}", app.forms.create.cols);
    // A typed size stays, until Detail changes.
    app.forms.create.cols = 60;
    window.settle(&mut app, 2);
    assert_eq!(app.forms.create.cols, 60);
    let texts: Vec<String> = window.texts(&mut app).into_iter().map(|(text, ..)| text).collect();
    assert!(texts.iter().any(|text| text.starts_with("These streets want about")));
    app.forms.create.map.settings.detail = crate::engine::Detail::Major;
    app.forms.create.map.refit();
    window.settle(&mut app, 2);
    assert!(app.forms.create.cols >= 24, "{}", app.forms.create.cols);
    let texts: Vec<String> = window.texts(&mut app).into_iter().map(|(text, ..)| text).collect();
    assert!(texts.iter().any(|text| text == CREDIT));
    // Back to the picture side: nothing there yet, so nothing to build.
    app.forms.create.map.source = Source::Picture;
    assert!(app.build_refusal().is_some());
}
