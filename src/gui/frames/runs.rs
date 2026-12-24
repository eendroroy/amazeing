//! Runs and their results, new grids, opening, goals, comparing and statistics.

use super::*;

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
    app.session_mut().toggle_pause();
    window.settle(&mut app, 2);
    assert_eq!(app.watched(), [true], "nor while paused");
    app.session_mut().toggle_pause();
    for _ in 0..200 {
        if !app.session().is_running() {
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
    let maze = app.session().canvas.maze();
    assert_eq!((maze.rows(), maze.cols()), (create.rows, create.cols));
    assert!(create.cols > create.rows, "a wide canvas gets more columns: {}×{}", create.rows, create.cols);
    let kept = create.rows * create.cols;
    assert!(kept.abs_diff(cells) * 5 < cells, "about as many cells: {kept} for {cells}");

    let mut app = solved(UnitShape::Square);
    window.settle(&mut app, 3);
    assert_eq!((app.forms.create.rows, app.forms.create.cols), (11, 11));
}

/// The rows and columns on the canvas, once the panels have settled.
fn grid(window: &mut Window_, app: &mut App) -> (usize, usize) {
    window.settle(app, 12);
    let maze = app.session().canvas.maze();
    assert_eq!((maze.rows(), maze.cols()), (app.forms.create.rows, app.forms.create.cols));
    (maze.rows(), maze.cols())
}

#[test]
fn an_untouched_start_grid_follows_the_canvas() {
    let mut window = Window_::new();
    let mut app = app();
    app.style.view_open = true;
    let beside_view = grid(&mut window, &mut app);
    app.toggle_view();
    let alone = grid(&mut window, &mut app);
    assert!(alone.1 > beside_view.1, "a wider canvas gets more columns: {alone:?} after {beside_view:?}");
    let area = app.snapshot.area.size();
    let shown = app.session().canvas.extent();
    let scale = (area.x / shown.x).min(area.y / shown.y);
    let bands = area - shown * scale;
    assert!(bands.max_elem() < 0.1 * area.min_elem(), "bands of {bands:?} in {area:?}");
    // The same canvas gives the same grid, however often it changed.
    app.toggle_view();
    assert_eq!(grid(&mut window, &mut app), beside_view);
    window.size = egui::vec2(700.0, 1000.0);
    let tall = grid(&mut window, &mut app);
    assert!(tall.0 > tall.1, "a tall canvas gets more rows: {tall:?}");
}

#[test]
fn a_grid_someone_has_touched_keeps_its_size() {
    type Touch = fn(&mut App);
    let touches: [(&str, Touch); 6] = [
        ("an end picked", |app| app.pick_end((1, 1), false)),
        ("drawn on", |app| app.session_mut().draw_by_hand()),
        ("generated", |app| app.generate_maze(false)),
        ("zoomed", |app| {
            let canvas = &mut app.session_mut().canvas;
            let node = canvas.node(1, 1).unwrap();
            canvas.look_at(node, 40.0, egui::vec2(SCREEN.0, SCREEN.1));
        }),
        ("another size", |app| {
            app.forms.create.rows += 1;
            app.new_grid();
        }),
        ("opened", |app| {
            app.show(PathBuf::from("shown.maze"), Maze::new(UnitShape::Square, 5, 5, OPEN));
        }),
    ];
    for (touch, make) in touches {
        let mut window = Window_::new();
        let mut app = app();
        app.style.view_open = true;
        grid(&mut window, &mut app);
        make(&mut app);
        let maze = |app: &App| (app.session().canvas.maze().rows(), app.session().canvas.maze().cols());
        let before = maze(&app);
        app.toggle_view();
        window.settle(&mut app, 12);
        assert_eq!(maze(&app), before, "{touch}");
    }
}

#[test]
fn a_close_request_asks_before_discarding() {
    let mut window = Window_::new();
    let mut app = solved(UnitShape::Square);
    app.session_mut().mark_unsaved();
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
        let session = app.session();
        for node in session.selection().sources.iter().chain(&session.selection().destination) {
            assert_eq!(session.canvas.maze()[*node], OPEN, "{shape}");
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
            assert!(app.session().draft(), "{generator}");
            continue;
        }
        assert_eq!(app.build_refusal(), None, "{generator}");
        app.generate_maze(false);
        let session = app.session();
        let maze = session.canvas.maze();
        let (start, goal) = session.selection().endpoints().unwrap_or_else(|| panic!("{generator}"));
        assert!(start != goal && maze[start] == OPEN && maze[goal] == OPEN, "{generator}");
        assert!(session.auto_goal() && session.message.is_none(), "{generator}");
        go(&mut app, Tab::Solve);
        assert_eq!(app.session().path_len(), 0, "the route waits for Solve");
        app.show_route();
        assert!(app.session().path_len() > 1, "{generator}");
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
        let session = app.session();
        let (start, goal) = session.selection().endpoints().unwrap();
        assert_eq!(Some(goal), farthest_from(session.canvas.maze(), start), "seed {seed}");
        assert!(session.auto_goal() && session.message.is_none(), "seed {seed}");
    }

    // A goal picked on Solve is kept when the same maze is made again.
    go(&mut app, Tab::Solve);
    let session = app.session();
    let (start, goal) = session.selection().endpoints().unwrap();
    let maze = session.canvas.maze();
    let picked = (0..maze.rows() * maze.cols())
        .map(|index| (index / maze.cols(), index % maze.cols()))
        .find(|&(row, col)| maze.data[row][col] == OPEN && (row, col) != (start.row, start.col))
        .filter(|&(row, col)| (row, col) != (goal.row, goal.col))
        .unwrap();
    app.pick_end(picked, true);
    assert!(!app.session().auto_goal());
    go(&mut app, Tab::Build);
    app.generate_maze(false);
    let session = app.session();
    let goal = session.selection().destination.unwrap();
    assert_eq!((goal.row, goal.col), picked);
    assert!(!session.auto_goal() && session.message.is_none());
}

#[test]
fn a_light_custom_scheme_draws_light_panels_and_dark_pin_outlines() {
    let mut window = Window_::new();
    let mut app = solved(UnitShape::Square);
    app.style.custom = Some(crate::cli::light_example());
    app.set_theme(crate::gui::themes::CUSTOM);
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
    for (solver, _) in &app.session().view.compared {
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
    let compared = &app.session().view.compared;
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
    let compared = &app.session().view.compared;
    assert_eq!(compared[1].0.to_string(), "a-star (auto)");
}
