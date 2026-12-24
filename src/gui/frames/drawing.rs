//! Every tab, shape, menu and window draws; shortcuts, clicks and strokes reach the maze.

use super::*;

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
    app.session_mut().toggle_pause();
    window.settle(&mut app, 2);
    app.session_mut().toggle_pause();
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
            app.session_mut().clear_selection();
            run(&window.ctx, egui::RawInput::default(), |ui| app.edit_menu(ui));
        }
    }
}

#[test]
fn every_window_draws() {
    let mut window = Window_::new();
    for made in [false, true] {
        let mut app = if made { solved(UnitShape::Square) } else { app() };
        for open in [Window::Library, Window::Save, Window::Print, Window::Presets, Window::Statistics, Window::Help] {
            app.window = Some(open);
            window.settle(&mut app, 2);
        }
        app.printing.count = 3;
        app.window = Some(Window::Print);
        window.settle(&mut app, 2);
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
    let selection = &app.session().selection();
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
            .maze()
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
    let mut window = Window_::touched(PHONE.0, PHONE.1);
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
                height = ui.horizontal_wrapped(|ui| app.tool_strip(ui, line)).response.rect.height();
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
