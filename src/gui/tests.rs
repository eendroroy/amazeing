use super::frame::effect_advance;
use super::*;
use crate::engine::{SolverKind, Symmetry};
use crate::maze::{OPEN, UnitShape};
use clap::ValueEnum;

fn app() -> App {
    let options = Options {
        maze: None,
        scheme: None,
        launch: Launch::Open,
    };
    App::new(options, settings::Settings::default())
}

#[test]
fn the_folder_and_theme_are_remembered() {
    let folder = std::env::temp_dir().display().to_string();
    let remembered = settings::Settings {
        folder: Some(folder.clone()),
        theme: Some("parchment-night".to_owned()),
        view_panel: Some(true),
        themes_open: Some(false),
        icon_follows: Some(false),
        mouse_text: Some(true),
        mouse_reveal: Some(true),
        ..Default::default()
    };
    let options = Options {
        maze: None,
        scheme: None,
        launch: Launch::Open,
    };
    let mut app = App::new(options, remembered.clone());
    assert_eq!((app.library.folder.as_str(), app.style.theme.as_str()), (folder.as_str(), "parchment-night"));
    assert!(!app.style.themes_open);
    assert_eq!(app.icon_wanted(), app_icon::Look::fixed());
    assert_eq!(app.current_settings(), remembered);
    app.set_theme("parchment-night");
    assert_eq!(app.current_settings().theme.as_deref(), Some("parchment-night"));
    // A theme no longer bundled leaves the current one in place.
    app.set_theme("rose-day");
    assert_eq!(app.current_settings().theme.as_deref(), Some("parchment-night"));

    let given = Options {
        maze: None,
        scheme: Some(ColorScheme::default()),
        launch: Launch::Open,
    };
    assert_eq!(App::new(given, remembered).style.theme, themes::CUSTOM);
}

/// Lays out every panel once, without a window.
fn draw(app: &mut App) {
    for tab in [Tab::Build, Tab::Solve, Tab::Snake, Tab::Mouse] {
        app.tab = tab;
        egui::__run_test_ui(|ui| {
            app.top_bar(ui);
            app.tool_strip(ui, f32::INFINITY);
            app.tab_actions(ui, 40.0);
            app.windows(ui.ctx());
            app.settings_page(ui);
            app.playback(ui, playback::Buttons::All);
            app.status_row(ui, Some((0, 0)), None, None);
            app.shortcuts(ui);
        });
    }
}

/// Makes a maze from Build's settings and returns its code and cells.
fn made(app: &mut App) -> (String, Vec<Vec<i8>>) {
    app.generate_maze(false);
    let code = app.maze_code().expect("a plain grid has a code").to_owned();
    (code, app.session().canvas.maze().data.clone())
}

#[test]
fn a_maze_code_makes_the_same_maze_again_in_another_app() {
    let cases: [fn(&mut forms::CreateForm); 4] = [
        |form| (form.shape, form.rows, form.cols) = (crate::maze::UnitShape::Square, 15, 21),
        |form| {
            (form.shape, form.rows, form.cols) = (crate::maze::UnitShape::Voronoi(42), 12, 16);
            form.generator = crate::engine::GeneratorKind::AStar;
            form.heuristic = crate::cli::ArgHeuristic::Manhattan;
            form.jumble = 7;
        },
        |form| {
            (form.shape, form.rows, form.cols) = (crate::maze::UnitShape::Hexagon, 13, 17);
            (form.braid, form.terrain) = (30, 20);
        },
        |form| {
            (form.shape, form.rows, form.cols) = (crate::maze::UnitShape::Square, 11, 11);
            form.generator = crate::engine::GeneratorKind::Prim;
            form.alternates = 2;
        },
    ];
    for (index, set) in cases.into_iter().enumerate() {
        let mut first = app();
        set(&mut first.forms.create);
        first.new_grid();
        let session = first.session_mut();
        if index == 1 {
            // A* heads for a goal: the first and last cells of the layout.
            let canvas = &session.canvas;
            let (rows, cols) = (canvas.maze().rows(), canvas.maze().cols());
            let cells: Vec<_> = (0..rows)
                .flat_map(|row| (0..cols).map(move |col| (row, col)))
                .filter(|&(row, col)| canvas.node(row, col).is_some())
                .collect();
            session.pick_for_generation(cells[0], false);
            session.pick_for_generation(cells[cells.len() - 1], true);
        }
        if index == 3 {
            // Picked ends, two starts and a goal, go into the code.
            session.pick_for_generation((1, 1), false);
            session.pick_for_generation((9, 1), false);
            session.pick_for_generation((5, 9), true);
        }
        let (code, cells) = made(&mut first);
        let mut second = app();
        second.forms.create.keep_seed = true;
        second.make_from_code(&maze_code::decode(&code).unwrap());
        assert_eq!(second.maze_code(), Some(code.as_str()), "case {index}");
        assert_eq!(second.session().canvas.maze().data, cells, "case {index}: {code}");
        assert!(second.forms.create.keep_seed, "the user's Keep stays");
    }
}

#[test]
fn every_shape_makes_the_same_maze_and_start_again_from_its_code() {
    // Triangles, herringbone and others lay out more rows or columns than asked for.
    for shape in crate::maze::UnitShape::ALL {
        let mut first = app();
        (first.forms.create.shape, first.forms.create.rows, first.forms.create.cols) = (shape, 12, 14);
        first.new_grid();
        first.generate_maze(false);
        let code = first.maze_code().expect("a plain grid has a code").to_owned();
        let mut second = app();
        second.make_from_code(&maze_code::decode(&code).unwrap());
        let (one, two) = (first.session.unwrap(), second.session.unwrap());
        assert_eq!(two.selection().sources, one.selection().sources, "{code}");
        assert!(two.canvas.maze().data == one.canvas.maze().data, "{code}");
    }
}

#[test]
fn a_maze_with_an_outline_or_hand_drawn_walls_has_no_code() {
    let mut app = app();
    (app.forms.create.rows, app.forms.create.cols) = (9, 9);
    app.new_grid();
    let session = app.session_mut();
    let cell = session.canvas.maze().data[4][4];
    session
        .canvas
        .set_cell((4, 4), if cell == OPEN { crate::maze::BLOCK } else { OPEN });
    app.generate_maze(false);
    assert_eq!(app.maze_code(), None);
    assert!(maze_code::decode("square 9x9 nope").is_err());
}

#[test]
fn the_recorder_starts_only_with_a_watched_run_and_holds_it_through_the_lead_in() {
    let ctx = egui::Context::default();
    let mut app = app();
    (app.forms.create.rows, app.forms.create.cols) = (9, 9);
    app.generate_maze(false);
    app.recorder.on = true;
    app.record(&ctx);
    // Picking ends and showing comparisons are not runs.
    let options = app.forms.solve.options();
    let session = app.session_mut();
    let open: Vec<(usize, usize)> = (0..9)
        .flat_map(|r| (0..9).map(move |c| (r, c)))
        .filter(|&(r, c)| session.canvas.maze().data[r][c] == OPEN)
        .collect();
    session.pick_for_solving(open[0], false, options);
    session.pick_for_solving(open[open.len() - 1], true, options);
    app.forms.compare = vec![crate::engine::SolverKind::Dfs.into()];
    app.show_comparison();
    for _ in 0..3 {
        app.record(&ctx);
    }
    assert_eq!(app.recorder.phase(), recorder::Phase::Idle);

    // Watching a solve records it, and the run waits.
    app.forms.compare.clear();
    app.race = None;
    app.watch_solve();
    app.record(&ctx);
    assert!(matches!(app.recorder.phase(), recorder::Phase::LeadIn(_)));
    let options = app.forms.solve.options();
    let session = app.session_mut();
    for _ in 0..5 {
        session.tick(1000.0, options);
    }
    assert_eq!(session.view.steps, 0, "the lead-in holds the run");
    app.abort_recording();
    assert_eq!(app.recorder.phase(), recorder::Phase::Idle);
    assert!(!app.session().is_paused(), "the run plays on");
}

#[test]
fn a_generated_maze_can_be_exported_as_a_gif_until_it_is_changed_by_hand() {
    let folder = std::env::temp_dir().join(format!("amazeing-app-gen-gif-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let mut app = app();
    (app.forms.create.rows, app.forms.create.cols) = (9, 9);
    app.generate_maze(false);
    app.library.save_as = folder.join("made.maze").display().to_string();
    app.export_generation_gif();
    let written = app.snapshot.saved.1.recv_timeout(std::time::Duration::from_secs(30)).unwrap();
    assert_eq!(written, Ok(folder.join("made.gif")));

    let session = app.session_mut();
    let open = (0..9)
        .flat_map(|r| (0..9).map(move |c| (r, c)))
        .find(|&(r, c)| session.canvas.maze().data[r][c] == OPEN);
    session.paint(open.unwrap(), crate::maze::BLOCK, crate::maze::Terrain::Plain);
    assert!(session.recipe.is_none(), "a maze changed by hand cannot be made again");
}

#[test]
fn the_icon_follows_the_theme_and_the_maze_unless_fixed() {
    let mut app = app();
    let hexagon = app.icon_wanted();
    app.forms.create.shape = UnitShape::Square;
    (app.forms.create.rows, app.forms.create.cols) = (9, 9);
    app.generate_maze(false);
    let square = app.icon_wanted();
    assert_ne!(square, hexagon);
    app.set_theme("fjord");
    assert_ne!(app.icon_wanted(), square);
    assert_eq!(app.style.view_update(view_panel::ViewMsg::IconFollows(false)), view_panel::ViewThen::Keep);
    assert_eq!(app.icon_wanted(), app_icon::Look::fixed());
    assert_eq!(app.current_settings().icon_follows, Some(false));
}

#[test]
fn a_maze_of_rooms_is_saved_as_a_micromouse_map_and_opens_with_its_ends() {
    let folder = std::env::temp_dir().join(format!("amazeing-app-map-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let mut app = app();
    app.forms.create.shape = crate::maze::UnitShape::Square;
    (app.forms.create.rows, app.forms.create.cols) = (17, 17);
    app.forms.create.generator = crate::engine::GeneratorKind::Eller;
    app.generate_maze(false);
    assert!(app.fits_micromouse());
    let path = folder.join("made.txt");
    app.library.save_as = path.display().to_string();
    app.save();
    assert_eq!(app.prompts.error, None);
    let map = std::fs::read_to_string(&path).unwrap();
    assert!(map.starts_with("+---+"), "{map}");

    app.load(path.clone());
    let session = app.session();
    let ends = session
        .selection()
        .endpoints()
        .map(|(start, goal)| ((start.row, start.col), (goal.row, goal.col)));
    assert_eq!(ends, session.canvas.maze().ends.as_ref().map(|ends| (ends.start, ends.goals[0])));
    assert!(ends.is_some() && session.auto_start() && session.auto_goal() && !session.unsaved());
    app.show_route();
    assert!(app.session().path_len() > 0, "the middle can be reached");
    app.save();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), map, "saving again changes nothing");

    // A maze without rooms is refused, and the file stays as it was.
    app.show(path.clone(), Maze::new(crate::maze::UnitShape::Hexagon, 5, 5, OPEN));
    assert!(!app.fits_micromouse());
    app.save();
    assert!(app.prompts.error.as_deref().unwrap().contains(".maze"));
    assert_eq!(std::fs::read_to_string(&path).unwrap(), map);
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn a_solve_can_be_exported_as_a_gif() {
    let folder = std::env::temp_dir().join(format!("amazeing-app-gif-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let mut app = app();
    app.export_gif();
    app.show(folder.join("m.maze"), Maze::new(crate::maze::UnitShape::Square, 4, 4, OPEN));
    app.export_gif();
    assert!(app.prompts.notice.is_none(), "nothing to animate without both ends");

    let options = app.forms.solve.options();
    let session = app.session_mut();
    session.pick_for_solving((0, 0), false, options);
    session.pick_for_solving((3, 3), true, options);
    app.export_gif();
    let written = app.snapshot.saved.1.recv_timeout(std::time::Duration::from_secs(30)).unwrap();
    assert_eq!(written, Ok(folder.join("m.gif")));
    app.export_gif();
    assert!(app.prompts.error.as_deref().unwrap().contains("exists"));

    // With a race on screen, the GIF holds every lane side by side.
    app.forms.compare = vec![crate::engine::SolverKind::Dfs.into()];
    app.start_race();
    app.library.save_as = folder.join("r.maze").display().to_string();
    app.export_gif();
    let written = app.snapshot.saved.1.recv_timeout(std::time::Duration::from_secs(30)).unwrap();
    assert_eq!(written, Ok(folder.join("r.gif")));
    let single = image::image_dimensions(folder.join("m.gif")).unwrap();
    let raced = image::image_dimensions(folder.join("r.gif")).unwrap();
    assert!(raced.0 > single.0 && raced.1 <= single.1, "{raced:?} {single:?}");
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn effect_time_stands_still_while_paused_and_moves_a_step_at_a_time() {
    assert_eq!(effect_advance(true, 0.016, 0, 200.0), 0.0);
    assert!((effect_advance(true, 0.016, 1, 200.0) - 0.005).abs() < 1e-6);
    assert_eq!(effect_advance(true, 0.016, 5, 1.0), 0.1, "a slow step moves at most a frame's worth");
    assert_eq!(effect_advance(false, 0.016, 3, 200.0), 0.016);
}

#[test]
fn effects_along_the_run_end_with_it_and_flow_goes_on() {
    let mut app = app();
    (app.forms.create.rows, app.forms.create.cols) = (9, 9);
    app.new_grid();
    app.pick_end((0, 0), false);
    app.pick_end((8, 8), true);
    app.generate_maze(false);
    app.style.effects.along = lighting::Along {
        reveal: true,
        flow: true,
        frontier: true,
        ..Default::default()
    };
    let options = app.forms.solve.options();
    let session = app.session_mut();
    session.animate_solve(options);
    session.tick(3.0, options);
    let (effects, light) = app.lighting();
    assert!(light.is_some() && effects.along().reveal && effects.along().frontier);

    let session = app.session_mut();
    while session.is_busy() {
        session.tick(1000.0, options);
        std::thread::yield_now();
    }
    let (effects, light) = app.lighting();
    let along = effects.along();
    assert!(!along.reveal && !along.frontier, "nothing stays dimmed once the run ends");
    assert!(along.flow);
    let end = light.expect("the band goes on along the route").cell;
    assert_eq!(Some(&end), app.session().flow_route().last());

    app.style.effects.along.flow = false;
    assert!(app.lighting().1.is_none());
}

#[test]
fn the_route_waits_for_solve_and_then_follows_the_ends() {
    let mut app = app();
    (app.forms.create.rows, app.forms.create.cols) = (9, 9);
    app.new_grid();
    app.generate_maze(false);
    app.tab = Tab::Solve;
    app.enter_tab();
    let route = |app: &App| app.session().path_len();
    assert_eq!(route(&app), 0, "entering Solve shows no route");
    let cells: Vec<(usize, usize)> = {
        let maze = app.session().canvas.maze();
        (0..9)
            .flat_map(|r| (0..9).map(move |c| (r, c)))
            .filter(|&(r, c)| maze.data[r][c] == OPEN)
            .collect()
    };
    app.pick_end(cells[0], false);
    app.pick_end(cells[cells.len() - 1], true);
    assert_eq!(route(&app), 0, "picking the ends shows no route");
    app.show_route();
    assert!(route(&app) > 0);
    app.pick_end(cells[1], false);
    assert!(route(&app) > 0, "once asked for, the route follows the ends");
    app.tab = Tab::Build;
    app.enter_tab();
    app.tab = Tab::Solve;
    app.enter_tab();
    assert_eq!(route(&app), 0, "and waits again on coming back");
}

#[test]
fn comparisons_show_as_soon_as_they_are_added_or_removed() {
    let mut app = app();
    (app.forms.create.rows, app.forms.create.cols) = (9, 9);
    app.new_grid();
    app.pick_end((0, 0), false);
    app.pick_end((8, 8), true);
    app.generate_maze(false);
    app.tab = Tab::Solve;
    app.show_route();

    app.forms.compare = vec![SolverKind::Dfs.into()];
    app.resolve();
    let race = app.race.as_ref().unwrap();
    assert!(race.instant && !race.is_running() && race.lanes.len() == 2);
    egui::__run_test_ui(|ui| {
        app.results_ui(ui);
        app.statistics_ui(ui);
    });

    app.forms.compare.clear();
    app.resolve();
    assert!(app.race.is_none());
}

#[test]
fn a_race_starts_draws_and_closes_with_its_maze() {
    let mut app = app();
    let maze = || Maze::new(crate::maze::UnitShape::Hexagon, 5, 5, OPEN);
    app.show(PathBuf::from("r.maze"), maze());
    app.tab = Tab::Solve;
    app.start_race();
    assert!(app.race.is_none() && app.prompts.error.is_some());

    let options = app.forms.solve.options();
    let session = app.session_mut();
    session.pick_for_solving((0, 0), false, options);
    session.pick_for_solving((4, 4), true, options);
    app.forms.compare = SolverKind::value_variants()[1..4].iter().map(|&solver| solver.into()).collect();
    app.forms.solve.solver = SolverKind::value_variants()[0];
    app.start_race();
    assert_eq!(app.race.as_ref().unwrap().lanes.len(), 4);
    let view = canvas::View {
        perimeter: true,
        seam_marks: true,
        thin_walls: true,
        walls_only: false,
        text: None,
        draft: false,
        wall_width: crate::geometry::walls::WALL_WIDTH,
        painting: false,
        locked: false,
        swipes: false,
        margin: None,
        covered: 0.0,
        effects: app.style.effects.options(app.style.effect_strength),
        light: None,
        pins: app.session.as_ref().map(Session::pins).unwrap_or_default(),
    };
    egui::__run_test_ui(|ui| {
        app.solve_tab(ui);
        app.playback(ui, playback::Buttons::All);
        app.show_race(ui, &view);
    });
    app.set_theme("parchment-night");
    app.show(PathBuf::from("other.maze"), maze());
    assert!(app.race.is_none());
}

#[test]
fn an_overlay_replaces_the_lanes_once_a_race_ends_and_follows_its_solver() {
    let mut app = app();
    app.show(PathBuf::from("o.maze"), Maze::new(crate::maze::UnitShape::Square, 6, 6, OPEN));
    app.tab = Tab::Solve;
    let options = app.forms.solve.options();
    let session = app.session_mut();
    session.pick_for_solving((0, 0), false, options);
    session.pick_for_solving((5, 5), true, options);
    app.forms.solve.solver = SolverKind::Bfs;
    app.forms.compare = vec![SolverKind::Dfs.into(), SolverKind::AStar.into()];
    app.forms.overlay = Some(2);
    // A watched race keeps its results, and so the overlay, until it ends.
    app.start_race();
    assert_eq!(app.forms.overlay, None, "Watch ends on the routes");
    app.forms.overlay = Some(2);
    app.sync_overlay();
    assert!(app.race.as_ref().unwrap().overlay.is_none());
    app.resolve();
    app.sync_overlay();
    let race = app.race.as_ref().unwrap();
    assert_eq!(race.overlay.as_ref().map(|overlay| race.lanes[overlay.with].contender.solver), Some(SolverKind::AStar));
    let view = canvas::View {
        perimeter: true,
        seam_marks: true,
        thin_walls: false,
        walls_only: false,
        text: None,
        draft: false,
        wall_width: crate::geometry::walls::WALL_WIDTH,
        painting: false,
        locked: false,
        swipes: false,
        margin: None,
        covered: 0.0,
        effects: app.style.effects.options(app.style.effect_strength),
        light: None,
        pins: app.session.as_ref().map(Session::pins).unwrap_or_default(),
    };
    egui::__run_test_ui(|ui| {
        app.solve_tab(ui);
        app.show_race(ui, &view);
    });
    app.set_theme("parchment-night");
    // Removing the solver before it moves the overlay with its own.
    app.forms.compare.remove(0);
    app.forms.overlay = Some(1);
    app.resolve();
    app.sync_overlay();
    let race = app.race.as_ref().unwrap();
    assert_eq!(race.overlay.as_ref().map(|overlay| race.lanes[overlay.with].contender.solver), Some(SolverKind::AStar));
    app.forms.overlay = None;
    app.sync_overlay();
    assert!(app.race.as_ref().unwrap().overlay.is_none());
}

#[test]
fn a_bad_mask_keeps_the_maze() {
    let mut app = app();
    app.show(PathBuf::from("p.maze"), Maze::new(crate::maze::UnitShape::Square, 3, 3, OPEN));
    app.forms.create.mask = "/no/such/mask.png".to_owned();
    app.new_grid();
    assert!(app.prompts.error.is_some());
    assert!(!app.session().draft());
}

#[test]
fn built_in_samples_open_from_anywhere_and_save_into_the_folder() {
    let mut app = app();
    let folder = std::env::temp_dir();
    app.library.folder = folder.display().to_string();
    let ctx = egui::Context::default();
    for name in crate::samples::names() {
        app.perform(&ctx, Discard::Sample(name));
        let session = app.session();
        assert_eq!(session.path(), Some(Path::new(name)));
        assert!(!session.unsaved() && !session.draft() && app.prompts.error.is_none(), "{name}");
        assert_eq!(app.title().as_deref(), Some(name));
        assert_eq!(PathBuf::from(&app.library.save_as), folder.join(name));
    }
    // Saving asks where rather than writing beside wherever the app was started.
    app.save_or_ask();
    assert_eq!(app.window, Some(menus::Window::Save));
}

#[test]
fn a_file_the_browser_read_asks_before_it_replaces_a_drawing() {
    let ctx = egui::Context::default();
    let mut app = app();
    app.new_grid();
    let read = |contents: &str| Discard::Read("mine.maze".into(), contents.as_bytes().to_vec());
    let maze = "square\n1 1 1\n0 0 1\n1 1 1\n";
    app.request(&ctx, read(maze));
    assert!(app.prompts.confirm.is_none(), "a blank grid is nothing to lose");
    assert_eq!((app.tab, app.session().canvas.maze().rows()), (Tab::Solve, 3));
    assert_eq!(app.title().as_deref(), Some("mine.maze"));

    app.session_mut().paint((0, 0), crate::maze::BLOCK, crate::maze::Terrain::Plain);
    app.session_mut().end_stroke();
    app.request(&ctx, read("square\n1 1\n1 1\n"));
    assert!(app.prompts.confirm.is_some());
    assert_eq!(app.session().canvas.maze().rows(), 3, "not before the user agrees");
    let agreed = app.prompts.confirm.take().unwrap();
    app.perform(&ctx, agreed);
    assert_eq!(app.session().canvas.maze().rows(), 2);

    app.request(&ctx, read("not a maze"));
    assert!(app.prompts.error.as_ref().is_some_and(|error| error.contains("mine.maze")));
    assert_eq!(app.session().canvas.maze().rows(), 2);
}

#[test]
fn an_opened_maze_goes_to_solve_from_any_tab() {
    let ctx = egui::Context::default();
    for tab in [Tab::Build, Tab::Solve] {
        let mut app = app();
        app.tab = tab;
        app.perform(&ctx, Discard::Sample("demo-square-ring-5x5.maze"));
        assert_eq!(app.tab, Tab::Solve, "from {tab:?}");
    }
    let mut app = app();
    app.new_grid();
    assert_eq!(app.tab, Tab::Build, "a new grid is for building");
}

#[test]
fn the_title_names_the_file() {
    let mut app = app();
    (app.forms.create.rows, app.forms.create.cols) = (9, 9);
    app.new_grid();
    assert_eq!(app.title().as_deref(), Some("Untitled"));
    app.generate_maze(false);
    assert_eq!(app.title().as_deref(), Some("Untitled  (unsaved)"));
    app.show(PathBuf::from("dir/kept.maze"), Maze::new(crate::maze::UnitShape::Square, 5, 5, OPEN));
    assert_eq!(app.title().as_deref(), Some("kept.maze"));
}

#[test]
fn race_lanes_stack_on_a_tall_canvas_and_sit_side_by_side_on_a_wide_one() {
    let square = egui::vec2(100.0, 100.0);
    // A phone held upright stacks two lanes, and a wide window keeps them side by side.
    assert_eq!(lane_columns(2, egui::vec2(375.0, 500.0), square), 1);
    assert_eq!(lane_columns(2, egui::vec2(900.0, 700.0), square), 2);
    // A wide maze stacks even on a wide window, where side by side would shrink it.
    assert_eq!(lane_columns(2, egui::vec2(900.0, 700.0), egui::vec2(300.0, 100.0)), 1);
    // Nine lanes on a wide window keep the usual three columns.
    assert_eq!(lane_columns(9, egui::vec2(1000.0, 700.0), square), 3);
    // Nine on a phone take fewer columns than three only if that clearly helps; never more than lanes.
    assert!((1..=9).contains(&lane_columns(9, egui::vec2(375.0, 500.0), square)));
    assert_eq!(lane_columns(1, egui::vec2(375.0, 500.0), square), 1);
}

#[test]
fn the_status_row_drops_pieces_rather_than_overflow() {
    let mut app = app();
    app.show(PathBuf::from("w.maze"), Maze::new(crate::maze::UnitShape::Square, 25, 25, OPEN));
    let options = app.forms.solve.options();
    let session = app.session_mut();
    session.pick_for_solving((0, 0), false, options);
    session.pick_for_solving((24, 24), true, options);
    session.seed = Some(4_000_000_000);
    let stats = session.maze_stats();
    for room in [900.0, 400.0, 200.0] {
        let mut width = 0.0;
        egui::__run_test_ui(|ui| {
            let area = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(room, 40.0));
            ui.scope_builder(egui::UiBuilder::new().max_rect(area), |ui| {
                app.status_row(ui, Some((0, 0)), stats, None);
                width = ui.min_rect().width();
            });
        });
        assert!(width <= room + 0.5, "{width} wide in {room}");
    }
}

#[test]
fn no_view_section_makes_the_side_panel_wider() {
    // The panel's width less its margins.
    const CONTENT_WIDTH: f32 = SIDE_WIDTH - 16.0;
    let mut app = app();
    app.show(PathBuf::from("w.maze"), Maze::new(crate::maze::UnitShape::Square, 5, 5, OPEN));
    app.style.thin_walls = true;
    app.style.page = pages::Page::View;
    for (language, touch) in text::languages().into_iter().flat_map(|(id, _)| [(id, false), (id, true)]) {
        text::set_language(language);
        let ctx = egui::Context::default();
        set_fonts(&ctx);
        for themes_open in [true, false] {
            app.style.themes_open = themes_open;
            let mut width = 0.0;
            for _ in 0..2 {
                let mut shown = ctx.run_ui(egui::RawInput::default(), |ui| {
                    look::dress(ui.ctx(), &app.style.scheme, touch);
                    ui.set_style(ui.ctx().global_style());
                    let area = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(CONTENT_WIDTH, 2000.0));
                    ui.scope_builder(egui::UiBuilder::new().max_rect(area), |ui| {
                        app.settings_page(ui);
                        width = ui.min_rect().width();
                    });
                });
                shown.textures_delta.clear();
            }
            let place = format!("{language}, touch {touch}, Theme open {themes_open}");
            assert!(width <= CONTENT_WIDTH + 0.5, "{place}: {width} wide");
        }
    }
    text::set_language("English");
}

#[test]
fn no_tab_makes_the_side_panel_wider() {
    // The panel's width less its margins.
    const CONTENT_WIDTH: f32 = SIDE_WIDTH - 16.0;
    let mut app = app();
    app.show(PathBuf::from("w.maze"), Maze::new(crate::maze::UnitShape::Square, 5, 5, OPEN));
    let options = app.forms.solve.options();
    let session = app.session_mut();
    session.pick_for_solving((0, 0), false, options);
    session.pick_for_solving((4, 4), true, options);
    app.forms.solve.solver = SolverKind::WeightedAStar;
    app.forms.compare = vec![SolverKind::Bfs.into()];
    app.start_race();
    let draft = |app: &mut App| {
        app.forms.create.rows = 9;
        app.forms.create.cols = 9;
        app.new_grid();
    };
    let check = |app: &mut App, tabs: &[Tab]| {
        for &tab in tabs {
            app.tab = tab;
            let mut width = 0.0;
            egui::__run_test_ui(|ui| {
                // Packed as on a wide window, where the side panel shows.
                look::dress(ui.ctx(), &app.style.scheme, false);
                ui.set_style(ui.ctx().global_style());
                let area = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(CONTENT_WIDTH, 2000.0));
                ui.scope_builder(egui::UiBuilder::new().max_rect(area), |ui| {
                    app.settings_page(ui);
                    width = ui.min_rect().width();
                });
            });
            assert!(width <= CONTENT_WIDTH + 0.5, "tab {} is {width} wide", tab as u8);
        }
    };
    check(&mut app, &[Tab::Build, Tab::Solve, Tab::Snake, Tab::Mouse]);
    draft(&mut app);
    check(&mut app, &[Tab::Build]);
    // However long the outline picture's name.
    app.forms.create.mask = format!("/pictures/{}.png", "a-very-long-outline-name".repeat(8));
    check(&mut app, &[Tab::Build]);
}

#[test]
fn symmetry_moves_a_start_nobody_picked_and_says_why_it_cannot_be() {
    let mut app = app();
    let create = &mut app.forms.create;
    (create.shape, create.rows, create.cols, create.keep_seed) = (UnitShape::Square, 21, 31, true);
    app.new_grid();
    let ends = |app: &App| app.session().selection().endpoints().unwrap();
    app.generate_maze(false);
    let middle = ends(&app).0;
    assert_eq!((middle.row, middle.col), (10, 15));
    for symmetry in [Symmetry::Mirrored, Symmetry::HalfTurn] {
        app.forms.create.symmetry = symmetry;
        assert!(app.build_refusal().is_none(), "{symmetry}");
        app.generate_maze(false);
        let (start, goal) = ends(&app);
        assert!(start.col < 15 && goal.col > 15, "{symmetry}: {start:?} to {goal:?}");
    }
    app.forms.create.symmetry = Symmetry::None;
    app.generate_maze(false);
    assert_eq!(ends(&app).0, middle, "back in the middle");

    // A picked start stays, and a half turn refuses one on the middle line.
    app.new_grid();
    app.pick_end((3, 15), false);
    app.forms.create.symmetry = Symmetry::Mirrored;
    app.generate_maze(false);
    assert_eq!((ends(&app).0.row, ends(&app).0.col), (3, 15));
    app.new_grid();
    app.pick_end((3, 15), false);
    app.forms.create.symmetry = Symmetry::HalfTurn;
    assert!(app.build_refusal().unwrap().contains("middle line"));
    app.generate_maze(false);
    assert!(app.session().draft() && app.prompts.error.take().unwrap().contains("middle line"));
    (app.forms.create.rows, app.forms.create.cols) = (20, 30);
    assert!(app.build_refusal().unwrap().contains("odd number"));
    // A shape that cannot leaves the setting out.
    app.forms.create.shape = UnitShape::Voronoi(0);
    assert!(app.build_refusal().is_none());
}

#[test]
fn symmetry_trims_the_blank_grid_and_leaves_the_picks_that_are_still_in_it() {
    let ctx = egui::Context::default();
    let mut app = app();
    let create = &mut app.forms.create;
    (create.shape, create.rows, create.cols) = (UnitShape::Hexagon, 20, 31);
    app.new_grid();
    let cells = |app: &App| {
        let maze = app.session().canvas.maze();
        maze.data.iter().flatten().filter(|&&cell| cell != crate::maze::VOID).count()
    };
    let whole = cells(&app);
    let last = app.session().canvas.maze().cols() - 1;
    app.pick_end((4, 4), false);
    app.pick_end((2, last), true);
    let set = |app: &mut App, symmetry: Symmetry| {
        let form = crate::gui::forms::CreateForm {
            symmetry,
            ..app.forms.create.clone()
        };
        app.build_update(&ctx, crate::gui::panels::BuildMsg::Form(form));
    };
    set(&mut app, Symmetry::Mirrored);
    let trimmed = cells(&app);
    assert!(app.session().draft() && trimmed < whole, "{trimmed} of {whole}");
    let ends = |app: &App| {
        let picks = app.session().selection();
        (picks.source().map(|node| (node.row, node.col)), picks.destination.map(|node| (node.row, node.col)))
    };
    assert_eq!(ends(&app).0, Some((4, 4)));
    // The goal's cell is gone only if the mirror trims it.
    let gone = app.session().canvas.maze().data[2][last] == crate::maze::VOID;
    assert_eq!(ends(&app).1, (!gone).then_some((2, last)));
    app.generate_maze(false);
    assert_eq!((cells(&app), ends(&app).0), (trimmed, Some((4, 4))));
    assert!(app.maze_code().unwrap().contains("symmetry=mirrored"));

    // A maze already made stays until the next is generated.
    set(&mut app, Symmetry::None);
    assert!(!app.session().draft() && cells(&app) == trimmed);
    app.generate_maze(false);
    assert_eq!((cells(&app), ends(&app).0), (whole, Some((4, 4))));
}

#[test]
fn generate_works_again_and_again_and_asks_only_after_drawing() {
    let mut app = app();
    (app.forms.create.rows, app.forms.create.cols) = (9, 9);
    let ctx = egui::Context::default();
    app.new_grid();
    assert!(app.build_refusal().is_none(), "no picks are needed");
    app.pick_end((4, 4), false);
    assert!(app.build_refusal().is_none(), "nor a goal");
    app.pick_end((4, 4), true);
    assert!(app.build_refusal().unwrap().contains("apart"));
    app.pick_end((8, 8), true);
    assert!(app.build_refusal().is_none());
    for _ in 0..2 {
        app.request_unless_replaceable(&ctx, Discard::Generate(false));
        let session = app.session();
        assert!(app.prompts.confirm.is_none() && !session.draft() && session.selection().sources.len() == 1);
    }
    let session = app.session_mut();
    let wall = (0, 0);
    let value = if session.canvas.maze().data[0][0] == crate::maze::OPEN {
        crate::maze::BLOCK
    } else {
        crate::maze::OPEN
    };
    session.paint(wall, value, crate::maze::Terrain::Plain);
    session.end_stroke();
    session.undo();
    session.redo();
    assert_eq!(session.canvas.maze().data[0][0], value);
    app.request_unless_replaceable(&ctx, Discard::Generate(false));
    assert!(app.prompts.confirm.is_some(), "drawing would be lost");
}

#[test]
fn only_build_offers_drawing_tools() {
    let mut app = app();
    for (tab, count) in [(Tab::Build, 7), (Tab::Solve, 2), (Tab::Snake, 0), (Tab::Mouse, 0)] {
        (app.tab, app.tool) = (tab, Tool::Wall);
        assert_eq!(app.tools().count(), count);
        egui::__run_test_ui(|ui| app.tool_strip(ui, f32::INFINITY));
        assert_eq!(app.tool == Tool::Wall, tab == Tab::Build);
    }
}

#[test]
fn a_watched_build_shows_only_the_effects_a_build_has() {
    let mut app = app();
    app.forms.create.rows = 9;
    app.forms.create.cols = 9;
    app.new_grid();
    app.style.effects.along = lighting::Along::every(true);
    let options = app.forms.create.next_options();
    let session = app.session_mut();
    session.pick_for_generation((4, 4), false);
    session.animate_generate(options, None);
    let options = app.forms.solve.options();
    app.session_mut().tick(0.2, options);
    let (effects, light) = app.lighting();
    let along = effects.along();
    assert!(light.is_some() && along.trail && along.pop && along.backtrack && along.flow);
    assert!(!along.reveal && !along.frontier && !along.beacon, "{along:?}");
}

#[test]
fn panels_draw_in_every_state() {
    let mut app = app();
    draw(&mut app);
    app.forms.create.rows = 9;
    app.forms.create.cols = 9;
    app.new_grid();
    draw(&mut app);

    let options = app.forms.create.next_options();
    let session = app.session_mut();
    session.pick_for_generation((4, 4), false);
    session.animate_generate(options, None);
    session.toggle_pause();
    draw(&mut app);

    let maze = Maze::new(crate::maze::UnitShape::Square, 4, 4, OPEN);
    app.show(PathBuf::from("open.maze"), maze);
    app.forms.solve.heatmap = Some(crate::engine::HeatKind::Order);
    app.forms.solve.all_paths = true;
    let options = app.forms.solve.options();
    let session = app.session_mut();
    session.pick_for_solving((0, 0), false, options);
    session.pick_for_solving((3, 3), true, options);
    draw(&mut app);
}

#[test]
fn a_wrapped_grid_is_built_coded_and_kept_only_for_shapes_that_wrap() {
    use crate::maze::{UnitShape, Wrap};
    let mut app = app();
    (app.forms.create.shape, app.forms.create.rows, app.forms.create.cols) = (UnitShape::Square, 9, 9);
    app.forms.create.wrap = Wrap::Both;
    (app.forms.create.seed, app.forms.create.keep_seed) = (4, true);
    assert!(app.new_grid());
    app.generate_maze(false);
    assert_eq!(app.session().canvas.maze().wrap(), Wrap::Both);
    assert!(app.maze_code().is_some_and(|code| code.ends_with("wrap=both")), "{:?}", app.maze_code());
    // A generator that needs a flat grid is refused, not run.
    app.forms.create.generator = crate::engine::GeneratorKind::BinaryTree;
    assert_eq!(
        app.forms.create.generator.refusal(app.session().canvas.maze(), 1),
        Some("needs a flat grid, not a wrapped one")
    );
    // A circle cannot wrap: its grid is flat, whatever was picked.
    app.forms.create.shape = UnitShape::Circular;
    assert!(app.new_grid());
    assert_eq!(app.session().canvas.maze().wrap(), Wrap::None);
    // A size a torus of triangles cannot take is refused with a message.
    (app.forms.create.shape, app.forms.create.cols) = (UnitShape::Triangle, 3);
    assert!(!app.new_grid());
    assert!(app.prompts.error.as_deref().is_some_and(|error| error.contains("columns")));
}

#[test]
fn the_chosen_themes_group_is_the_open_one() {
    use themes::Category;
    let mut app = app();
    assert_eq!(app.style.theme_group, Some(Category::Night));
    app.set_theme("paper-day");
    assert_eq!(app.style.theme_group, Some(Category::Light));
    // Closing every group keeps the theme.
    app.style.theme_group = None;
    assert_eq!(app.style.theme, "paper-day");
    let options = Options {
        maze: None,
        scheme: themes::bundled("grayscale"),
        launch: Launch::Open,
    };
    let custom = App::new(options, settings::Settings::default());
    assert_eq!(custom.style.theme_group, Some(Category::Custom));
    assert_eq!(custom.theme_groups()[0].0, Category::Custom);
    assert!(app.theme_groups().iter().all(|(category, _)| *category != Category::Custom));
    assert_eq!(app.theme_groups().iter().map(|(_, group)| group.len()).sum::<usize>(), 21);
}

#[test]
fn opening_the_theme_section_opens_the_chosen_themes_group() {
    use themes::Category;
    let mut app = app();
    app.style.themes_open = false;
    app.set_theme("grayscale");
    app.style.theme_group = Some(Category::Light);
    app.toggle_themes();
    assert!(app.style.themes_open);
    assert_eq!(app.style.theme_group, Some(Category::SingleHue));
    // Closing leaves the group as it was.
    app.style.theme_group = None;
    app.toggle_themes();
    assert!(!app.style.themes_open);
    assert_eq!((app.style.theme_group, app.style.theme.as_str()), (None, "grayscale"));
}

#[test]
fn the_look_takes_wall_and_effect_choices_by_its_rules_without_a_window() {
    use view_panel::{ViewMsg, ViewThen};
    let mut style = app().style;
    assert_eq!(style.view_update(ViewMsg::ThinWalls(true)), ViewThen::Nothing);
    assert!(style.thin_walls && !style.walls_only);
    style.view_update(ViewMsg::WallsOnly(true));
    assert!(style.walls_only && !style.thin_walls, "one way of drawing walls at a time");

    style.view_update(ViewMsg::EffectMode(lighting::EffectMode::All));
    let mut effects = style.effects;
    effects.torch = !effects.torch;
    style.view_update(ViewMsg::Effects(effects));
    assert_eq!(style.effects_mode, lighting::EffectMode::Custom, "a change by hand is Custom");
    assert_eq!(style.effects.torch, effects.torch);

    assert_eq!(style.view_update(ViewMsg::Theme("grayscale".into())), ViewThen::Theme("grayscale".into()));
    assert_eq!(style.view_update(ViewMsg::Heatmap(None)), ViewThen::Heatmap(None));
}
