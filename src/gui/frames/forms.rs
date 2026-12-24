//! The forms and playback row: headings, defaults, locks while watched, and play.

use super::*;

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
    let maze = app.session().canvas.maze();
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
    let mut app = app_with_grid();
    app.pick_end((0, 0), false);
    app.forms.speed = 1.0;
    app.generate_maze(true);
    window.settle(&mut app, 2);
    assert!(app.build_watched());
    (window, app)
}

/// Clicks the tab named `name`, and gives the tab shown after.
fn click_tab(window: &mut Window_, app: &mut App, name: &str) -> Tab {
    window.settle(app, 2);
    let texts = window.texts(app);
    let tab = texts.iter().find(|(text, ..)| text == name).unwrap().1.center();
    window.click(app, tab, egui::Modifiers::NONE);
    window.settle(app, 1);
    app.tab
}

#[test]
fn solve_and_snake_open_only_once_a_maze_is_made() {
    let (mut window, mut app) = watching();
    for name in ["Solve", "Snake"] {
        assert_eq!(click_tab(&mut window, &mut app, name), Tab::Build, "{name} while a build is watched");
    }
    for (width, height) in [SCREEN, (375.0, 812.0)] {
        let mut window = Window_::sized(width, height);
        let mut app = app_with_grid();
        for name in ["Solve", "Snake"] {
            assert_eq!(click_tab(&mut window, &mut app, name), Tab::Build, "{name} on a blank grid");
        }
        app.generate_maze(false);
        assert_eq!(click_tab(&mut window, &mut app, "Solve"), Tab::Solve);
        // A new blank grid leaves nothing to solve.
        app.new_grid();
        window.settle(&mut app, 1);
        assert_eq!(app.tab, Tab::Build);
    }
}

#[test]
fn mouse_opens_on_a_blank_canvas_until_it_has_a_maze_to_run() {
    use crate::gui::text;
    let mut window = Window_::new();
    let mut app = app_with_grid();
    let shows = |window: &mut Window_, app: &mut App, what: &str| {
        window.settle(app, 2);
        window.texts(app).iter().any(|(text, ..)| text == what)
    };
    assert!(shows(&mut window, &mut app, "Square 9 x 9"), "Build shows its grid");
    assert_eq!(click_tab(&mut window, &mut app, "Mouse"), Tab::Mouse);
    assert!(shows(&mut window, &mut app, text::no_maze_yet()));
    assert!(!shows(&mut window, &mut app, "Square 9 x 9"), "nor does the status row speak of the grid");

    // A maze made for the other tabs is kept, and is on the canvas again there.
    assert_eq!(click_tab(&mut window, &mut app, "Build"), Tab::Build);
    app.forms.create.shape = UnitShape::Hexagon;
    app.new_grid();
    app.generate_maze(false);
    let made = app.session().canvas.maze().data.clone();
    assert_eq!(click_tab(&mut window, &mut app, "Mouse"), Tab::Mouse);
    assert!(app.on_canvas().is_none() && !shows(&mut window, &mut app, text::no_maze_yet()));
    window.press(&mut app, egui::Key::Z, egui::Modifiers::COMMAND);
    assert_eq!(click_tab(&mut window, &mut app, "Solve"), Tab::Solve);
    assert!(app.on_canvas().is_some_and(|session| session.canvas.maze().data == made));

    // A maze the mouse can run shows at once.
    assert_eq!(click_tab(&mut window, &mut app, "Mouse"), Tab::Mouse);
    app.show_contest_maze(16, 4);
    assert!(app.on_canvas().is_some() && app.tab == Tab::Mouse);
}

/// An app on a blank 9 × 9 square grid.
fn app_with_grid() -> App {
    let mut app = app();
    (app.forms.create.shape, app.forms.create.rows, app.forms.create.cols) = (UnitShape::Square, 9, 9);
    app.new_grid();
    app
}

#[test]
fn a_watched_build_locks_the_maze_settings_until_it_ends_or_is_reset() {
    let (mut window, mut app) = watching();
    let texts = window.texts(&mut app);
    assert!(texts.iter().any(|(text, ..)| text == crate::gui::text::locked()), "the hint row says why");
    // A click on the shape picker opens nothing.
    let shape = texts.iter().find(|(text, ..)| text == "Square").unwrap().1.center();
    window.click(&mut app, shape, egui::Modifiers::NONE);
    window.settle(&mut app, 1);
    assert!(!egui::Popup::is_any_open(&window.ctx), "the shape picker is locked");
    assert!(app.build_refusal().is_some(), "Generate waits");

    // Pausing keeps the lock.
    app.session_mut().toggle_pause();
    window.settle(&mut app, 2);
    assert!(app.build_watched());

    // Neither a preset nor another maze replaces the one being built, nor do clicks draw on it.
    let preset = Ok((Default::default(), Default::default(), app.look()));
    assert!(!app.apply_preset(preset));
    let before = app.session().canvas.maze().data.clone();
    app.request(&window.ctx.clone(), crate::gui::Discard::Sample("demo-square-ring-5x5.maze"));
    assert_eq!(app.session().canvas.maze().data, before);
    app.tool = Tool::Wall;
    assert!(!app.drags_cells());

    // Reset ends it.
    app.session_mut().stop();
    assert!(!app.build_watched());
    // The refused sample's reason goes with the lock.
    window.settle(&mut app, 1);
    assert_eq!(app.prompts.error, None);
    assert!(
        !window
            .texts(&mut app)
            .iter()
            .any(|(text, ..)| text == crate::gui::text::locked())
    );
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
        ["Trail", "Cell transitions", "Reveal", "Frontier", "Beacon"]
            .map(|name| texts.iter().any(|(text, ..)| text == name))
    };
    go(&mut app, Tab::Build);
    assert_eq!(listed(&mut window, &mut app), [true, true, false, false, false]);
    assert!(app.style.effects.along.beacon, "a hidden effect keeps its state");
    go(&mut app, Tab::Solve);
    assert_eq!(listed(&mut window, &mut app), [true; 5]);
    for tab in [Tab::Snake, Tab::Mouse] {
        go(&mut app, tab);
        let mouse = tab == Tab::Mouse;
        assert_eq!(listed(&mut window, &mut app), [true, false, mouse, false, false]);
    }
}

#[test]
fn a_race_keeps_the_frontier_and_flow_as_chosen_for_the_next_single_solve() {
    let mut window = Window_::new();
    let mut app = solved(UnitShape::Square);
    (app.style.view_open, app.style.sheet_view, app.style.folded) = (true, true, false);
    app.style.themes_open = false;
    app.set_effect_mode(EffectMode::Custom);
    go(&mut app, Tab::Solve);
    let click = |window: &mut Window_, app: &mut App, name: &str| {
        let texts = window.texts(app);
        // The last of a name: All is a quick pick too, above the toggles.
        let (_, rect, _) = texts
            .iter()
            .rfind(|(text, ..)| text == name)
            .unwrap_or_else(|| panic!("{name}"));
        window.click(app, rect.center(), egui::Modifiers::NONE);
    };
    let along = |app: &App| app.style.effects.along;
    window.settle(&mut app, 5);
    click(&mut window, &mut app, "Frontier");
    assert!(along(&app).frontier, "one solver runs alone");
    app.forms.speed = 1.0;
    app.forms.compare = vec![SolverKind::Bfs.into(), SolverKind::Dfs.into()];
    app.start_race();
    window.settle(&mut app, 2);
    let before = along(&app);
    click(&mut window, &mut app, "Frontier");
    click(&mut window, &mut app, "Flow");
    assert_eq!(along(&app), before, "a race leaves both as they are");
    click(&mut window, &mut app, crate::gui::text::all_effects());
    let after = along(&app);
    assert!(after.trail && after.beacon && after.frontier && !after.flow, "{after:?}");
    app.race = None;
    window.settle(&mut app, 1);
    click(&mut window, &mut app, "Flow");
    assert!(along(&app).flow, "and it can be picked again after the race");
}

#[test]
fn reveal_on_mouse_is_a_choice_of_its_own() {
    let mut window = Window_::new();
    let mut app = solved(UnitShape::Square);
    (app.style.view_open, app.style.sheet_view, app.style.folded) = (true, true, false);
    app.style.themes_open = false;
    let click = |window: &mut Window_, app: &mut App, name: &str, last: bool| {
        window.settle(app, 2);
        let texts = window.texts(app);
        let mut named = texts.iter().filter(|(text, ..)| text == name);
        let (_, rect, _) = if last { named.next_back() } else { named.next() }.unwrap_or_else(|| panic!("{name}"));
        window.click(app, rect.center(), egui::Modifiers::NONE);
    };
    let look = |app: &App| app.sides_look();
    // Effects a preset or another tab brings leave it off.
    app.set_effect_mode(EffectMode::All);
    go(&mut app, Tab::Mouse);
    assert!(app.style.effects.along.reveal && !app.style.mouse_reveal && look(&app).is_none());
    click(&mut window, &mut app, "Reveal", true);
    assert!(app.style.mouse_reveal && look(&app).is_some_and(|look| !look.still));
    assert_eq!(app.effect_mode(), EffectMode::All, "the other effects stay as they are");
    assert_eq!(app.current_settings().mouse_reveal, Some(true), "it is remembered");
    click(&mut window, &mut app, "Reveal", true);
    assert!(!app.style.mouse_reveal && app.style.effects.along.reveal, "Solve keeps its own");
    // Calm picked here switches it on, and holds it still; None never shows it.
    click(&mut window, &mut app, "Calm", false);
    assert!(look(&app).is_some_and(|look| look.still));
    click(&mut window, &mut app, "None", false);
    assert!(app.style.mouse_reveal && look(&app).is_none());
    click(&mut window, &mut app, "Reveal", true);
    assert!(app.style.mouse_reveal, "its switch is off with the rest");
    // The box over the switches takes it along, and it goes no further than Mouse.
    click(&mut window, &mut app, "Custom", false);
    assert!(look(&app).is_some());
    click(&mut window, &mut app, crate::gui::text::all_effects(), true);
    assert!(app.style.effects.torch && app.style.effects.along.trail && app.style.mouse_reveal);
    click(&mut window, &mut app, crate::gui::text::all_effects(), true);
    assert!(!app.style.effects.torch && !app.style.mouse_reveal);
    app.style.mouse_reveal = true;
    go(&mut app, Tab::Solve);
    assert!(look(&app).is_none());
}

#[test]
fn play_takes_the_keys_and_clicks_and_leaves_the_tools_alone() {
    let mut window = Window_::new();
    let mut app = solved(UnitShape::Square);
    go(&mut app, Tab::Solve);
    app.tool = Tool::Start;
    window.settle(&mut app, 2);
    let texts = window.texts(&mut app);
    assert!(texts.iter().any(|(text, ..)| text == "Play"), "Solve offers Play");
    assert!(texts.iter().any(|(text, ..)| text == "difficulty"), "the status row rates the walk");
    app.play_update(crate::gui::PlayMsg::Start(window.time));
    let start = app.game.as_ref().unwrap().play.position();

    // W would pick the Wall tool; while playing it walks up, if there is a way.
    for key in [egui::Key::W, egui::Key::A, egui::Key::S, egui::Key::D, egui::Key::ArrowRight] {
        window.press(&mut app, key, egui::Modifiers::NONE);
    }
    assert_eq!(app.tool, Tool::Start, "letters walk instead of choosing tools");
    let moved = app.game.as_ref().unwrap().play.moves;

    // A click on a neighbour steps there; the start stays picked where it was.
    let next = {
        let (game, session) = (app.game.as_ref().unwrap(), app.session());
        game.play.next_on_route(session.canvas.maze()).unwrap()
    };
    let at = app.session().canvas.screen_of(app.snapshot.area.min, next);
    window.click(&mut app, at, egui::Modifiers::NONE);
    let game = app.game.as_ref().unwrap();
    assert_eq!(game.play.position(), next);
    assert_eq!(game.play.moves, moved + 1);
    assert_eq!(app.session().selection().source(), Some(start));
    let texts = window.texts(&mut app);
    assert!(texts.iter().any(|(text, ..)| text == "Moves"), "the play panel stands in for the form");

    window.press(&mut app, egui::Key::Escape, egui::Modifiers::NONE);
    assert!(app.game.is_none());
}

#[test]
fn a_maze_keeps_changing_in_the_window_by_its_key_and_says_when_it_cannot() {
    for (generator, can) in [(GeneratorKind::OriginShift, true), (GeneratorKind::Dfs, false)] {
        for size in [(1200.0, 800.0), (390.0, 844.0)] {
            let mut window = Window_::sized(size.0, size.1);
            let mut app = solved(UnitShape::Square);
            app.forms.create.generator = generator;
            app.generate_maze(false);
            go(&mut app, Tab::Solve);
            window.settle(&mut app, 2);
            let own = app.session().canvas.maze().data.clone();
            app.play_update(crate::gui::PlayMsg::Start(window.time));
            window.press(&mut app, egui::Key::C, egui::Modifiers::NONE);
            window.settle(&mut app, 200);
            let canvas = &app.session().canvas;
            assert_eq!(canvas.shown_maze().data != own, can, "{generator}, {size:?}");
            assert_eq!(canvas.maze().data, own);
            if size.0 > 1000.0 {
                let texts = window.texts(&mut app);
                let says = |wanted: &str| texts.iter().any(|(text, ..)| text == wanted);
                assert!(says("Keep changing"));
                assert_eq!((says("Steps left"), says("Shortest"), says("Score")), (can, !can, false));
            }
        }
    }
}

#[test]
fn the_snakes_maze_keeps_changing_by_the_same_key_and_says_when_it_cannot() {
    for (generator, can) in [(GeneratorKind::OriginShift, true), (GeneratorKind::Dfs, false)] {
        for size in [(1200.0, 800.0), (390.0, 844.0)] {
            let mut window = Window_::sized(size.0, size.1);
            let mut app = solved(UnitShape::Square);
            app.forms.create.generator = generator;
            app.generate_maze(false);
            go(&mut app, Tab::Snake);
            window.settle(&mut app, 2);
            let own = app.session().canvas.maze().data.clone();
            window.press(&mut app, egui::Key::C, egui::Modifiers::NONE);
            window.settle(&mut app, 200);
            let canvas = &app.session().canvas;
            assert_eq!(canvas.shown_maze().data != own, can, "{generator}, {size:?}");
            assert_eq!(canvas.maze().data, own);
            if size.0 > 1000.0 {
                let texts = window.texts(&mut app);
                assert!(texts.iter().any(|(text, ..)| text == "Keep changing"));
            }
            window.press(&mut app, egui::Key::C, egui::Modifiers::NONE);
            assert!(!app.snake.keep_changing);
        }
    }
}

#[test]
fn the_maze_keeps_its_size_between_build_solve_and_play() {
    for size in [(1200.0, 800.0), (390.0, 844.0), (844.0, 390.0)] {
        let mut window = Window_::sized(size.0, size.1);
        let mut app = solved(UnitShape::Square);
        let area = |app: &mut App, window: &mut Window_| {
            window.settle(app, 3);
            app.snapshot.area
        };
        go(&mut app, Tab::Build);
        let build = area(&mut app, &mut window);
        go(&mut app, Tab::Solve);
        assert_eq!(area(&mut app, &mut window), build, "Solve, {size:?}");
        app.play_update(crate::gui::PlayMsg::Start(window.time));
        assert_eq!(area(&mut app, &mut window), build, "playing, {size:?}");
    }
}

#[test]
fn a_map_is_filtered_opened_and_run_from_the_mouse_tab() {
    let folder = std::env::temp_dir().join(format!("amazeing-mouse-maps-{}", std::process::id()));
    std::fs::create_dir_all(folder.join("classic")).unwrap();
    let map = "+---+---+\n|       |\n+   +---+\n| S | G |\n+---+---+\n";
    let way = "+---+---+\n|       |\n+   +   +\n| S | G |\n+---+---+\n";
    std::fs::write(folder.join("classic/closed.txt"), map).unwrap();
    std::fs::write(folder.join("classic/open.txt"), way).unwrap();

    let mut window = Window_::new();
    let mut app = app();
    app.settings.map_folder = Some(folder.display().to_string());
    go(&mut app, Tab::Mouse);
    window.settle(&mut app, 3);
    let spot = |window: &mut Window_, app: &mut App, name: &str| {
        let texts = window.texts(app);
        texts.iter().find(|(text, ..)| text == name).map(|(_, rect, _)| rect.center())
    };
    let name = |file: &str| std::path::Path::new("classic").join(file).display().to_string();
    let open = spot(&mut window, &mut app, &name("open")).expect("the map in the folder's folder is listed");
    assert!(spot(&mut window, &mut app, &name("closed")).is_some());

    window.click(&mut app, open, egui::Modifiers::NONE);
    window.settle(&mut app, 2);
    assert_eq!(app.session().path(), Some(folder.join("classic/open.txt").as_path()));
    assert_eq!(app.tab, Tab::Mouse, "it stays here");

    let start = spot(&mut window, &mut app, "Start").unwrap();
    window.click(&mut app, start, egui::Modifiers::NONE);
    assert!(app.walker_started());
    window.settle(&mut app, 60);
    assert!(spot(&mut window, &mut app, "Finished").is_some());
    std::fs::remove_dir_all(&folder).unwrap();
}
