//! **Fill the canvas**: from the bar, the key and beside **Size**, whatever is on the canvas.

use super::bottom::{State, opened, stage};
use super::panel::{click, find, press, shows};
use super::*;
use crate::gui::text;
use clap::ValueEnum;

const TALL: (f32, f32, bool) = (390.0, 844.0, true);
const LOW: (f32, f32, bool) = (844.0, 390.0, true);
const WIDE: (f32, f32, bool) = (1200.0, 800.0, false);

/// Build with its settings hidden, showing a blank grid of 400 cells or the maze made of it.
fn hidden((width, height, touch): (f32, f32, bool), shape: UnitShape, made: bool) -> (Window_, App) {
    let mut window = opened((width, height, touch));
    let mut app = app();
    // A tall window gets a wide grid.
    let (rows, cols) = if width > height { (20, 20) } else { (16, 25) };
    (app.forms.create.shape, app.forms.create.rows, app.forms.create.cols) = (shape, rows, cols);
    app.new_grid();
    if made {
        app.generate_maze(false);
    }
    window.settle(&mut app, 4);
    if app.page_shown().is_some() {
        press(&mut window, &mut app, egui::Key::B);
    }
    assert_eq!(app.page_shown(), None);
    (window, app)
}

/// How much of the canvas the fitted maze leaves empty, as a share.
fn empty(app: &App) -> f32 {
    let (area, maze) = (app.snapshot.area.size(), app.session().canvas.extent());
    let scale = (area.x / maze.x).min(area.y / maze.y);
    1.0 - (maze.x * maze.y * scale * scale) / (area.x * area.y)
}

fn size(app: &App) -> (usize, usize) {
    let maze = app.session().canvas.maze();
    (maze.rows(), maze.cols())
}

/// Whether this is drawn, whole.
fn says(window: &mut Window_, app: &mut App, said: &str) -> bool {
    window.settle(app, 1);
    let whole = |shape: &egui::Shape| match shape {
        egui::Shape::Text(text) => text.galley.text() == said && !text.galley.elided,
        _ => false,
    };
    window.shapes(app).iter().any(whole)
}

#[test]
fn one_key_or_two_clicks_fill_the_canvas_with_the_settings_hidden() {
    type Ask = fn(&mut Window_, &mut App);
    let key: Ask = |window, app| press(window, app, egui::Key::F);
    let bar: Ask = |window, app| {
        // Where the bar has no room for Fit, both ways are in its menu.
        let first = [text::fit_or_fill(), text::menu(), text::more()];
        let first = first.into_iter().find(|name| find(window, app, name).is_some()).unwrap();
        click(window, app, first);
        let update = window.spoken(app);
        let fill = super::bars::controls(&window.ctx, &update, ..)
            .into_iter()
            .find(|(_, name)| name.starts_with(text::fill_canvas()))
            .unwrap_or_else(|| panic!("not under {first}"));
        window.click(app, fill.0.center(), egui::Modifiers::NONE);
        window.settle(app, 8);
    };
    for window in [WIDE, LOW, TALL, (768.0, 1024.0, true), (360.0, 640.0, true)] {
        for shape in [UnitShape::Square, UnitShape::Hexagon, UnitShape::Triangle] {
            for (made, ask) in [(false, key), (true, key), (false, bar), (true, bar)] {
                let (mut window, mut app) = hidden(window, shape, made);
                let place = format!("{shape}, {:?}, made {made}", window.size);
                assert!(empty(&app) > 0.15, "{place}: nothing to fill");
                ask(&mut window, &mut app);
                assert!(empty(&app) < 0.1, "{place}: {} of the canvas is empty", empty(&app));
                assert_eq!(app.session().draft(), !made, "{place}: a made maze gives a maze, a blank grid a blank one");
                let (rows, cols) = (app.forms.create.rows, app.forms.create.cols);
                assert!((rows * cols).abs_diff(400) < 100, "{place}: {rows} × {cols} for 400 cells");
                assert!(app.prompts.confirm.is_none() && app.prompts.error.is_none(), "{place}");
                assert_eq!(app.page_shown(), None, "{place}");
            }
        }
    }
}

#[test]
fn filling_again_keeps_the_maze_and_says_that_it_is_full() {
    let (mut window, mut app) = hidden(WIDE, UnitShape::Square, true);
    press(&mut window, &mut app, egui::Key::F);
    let maze = app.session().canvas.maze().clone();
    let node = app.session().canvas.node(1, 1).unwrap();
    app.session_mut().canvas.look_at(node, 40.0, egui::vec2(WIDE.0, WIDE.1));
    press(&mut window, &mut app, egui::Key::F);
    assert_eq!(app.session().canvas.maze().data, maze.data, "the same maze");
    assert!(app.session().canvas.is_fitted(), "all of it in view again");
    assert!(says(&mut window, &mut app, text::fill_full()));
    // Also with the pointer on a cell, whose place the status shows otherwise.
    window.wait(&mut app, 5.0);
    let cell = egui::Event::PointerMoved(app.snapshot.area.center());
    window.frame(&mut app, vec![cell], egui::Modifiers::NONE);
    assert!(!says(&mut window, &mut app, text::fill_full()));
    press(&mut window, &mut app, egui::Key::F);
    assert!(says(&mut window, &mut app, text::fill_full()));
    // It says so for a while only.
    window.wait(&mut app, 5.0);
    assert!(!says(&mut window, &mut app, text::fill_full()));
}

#[test]
fn the_ends_and_the_kept_seed_carry_over_to_the_maze_that_fills() {
    let (mut window, mut app) = hidden(WIDE, UnitShape::Square, false);
    app.pick_end((2, 3), false);
    app.pick_end((19, 19), true);
    (app.forms.create.keep_seed, app.forms.create.seed) = (true, 77);
    app.generate_maze(false);
    press(&mut window, &mut app, egui::Key::F);
    let session = app.session();
    let start = session.selection().sources[0];
    assert_eq!((start.row, start.col), (2, 3));
    assert!(size(&app).0 < 19, "row 19 is gone");
    assert!(session.selection().destination.is_some() && session.auto_goal(), "another goal is chosen");
    assert_eq!((session.seed, session.draft()), (Some(77), false));

    // A method that heads for the goal keeps it, as near as the new size allows.
    let (mut window, mut app) = hidden(WIDE, UnitShape::Square, false);
    app.forms.create.generator = crate::engine::GeneratorKind::value_variants()
        .iter()
        .copied()
        .find(|generator| generator.needs_destination())
        .unwrap();
    app.pick_end((2, 3), false);
    app.pick_end((19, 19), true);
    app.generate_maze(false);
    assert!(!app.session().draft());
    press(&mut window, &mut app, egui::Key::F);
    let (rows, _) = size(&app);
    let goal = app.session().selection().destination.unwrap();
    assert_eq!((goal.row, goal.col), (rows - 1, 19));
    assert!(!app.session().draft(), "{:?}", app.prompts.notice);
}

#[test]
fn hand_drawing_is_asked_about_and_cancel_changes_nothing() {
    for made in [false, true] {
        let (mut window, mut app) = hidden(WIDE, UnitShape::Square, made);
        app.session_mut().draw_by_hand();
        let wall = app.session().canvas.maze().data[1][1] != OPEN;
        let value = if wall { OPEN } else { crate::maze::BLOCK };
        app.session_mut().paint((1, 1), value, crate::maze::Terrain::Plain);
        let drawn = app.session().canvas.maze().clone();
        for (answer, kept) in [(text::cancel(), true), (text::discard(), false)] {
            press(&mut window, &mut app, egui::Key::F);
            assert!(shows(&mut window, &mut app, text::discard_ask()));
            assert_eq!(size(&app), (20, 20), "nothing changes before the answer");
            assert_eq!((app.forms.create.rows, app.forms.create.cols), (20, 20));
            click(&mut window, &mut app, answer);
            assert!(app.prompts.confirm.is_none());
            if kept {
                assert_eq!(app.session().canvas.maze().data, drawn.data);
                assert_eq!((app.forms.create.rows, app.forms.create.cols), (20, 20));
            }
        }
        assert!(app.session().draft() && empty(&app) < 0.1, "a blank grid that fills");
    }
}

#[test]
fn fill_is_off_with_its_reason_where_it_cannot_help() {
    type Make = fn(&mut App);
    type Reason = fn() -> &'static str;
    let cases: [(&str, Make, Reason); 6] = [
        (
            "opened",
            |app| {
                app.show("opened.maze".into(), Maze::new(UnitShape::Square, 9, 9, OPEN));
                app.tab = Tab::Build;
            },
            text::fill_opened,
        ),
        (
            "a sample",
            |app| {
                app.perform(&egui::Context::default(), crate::gui::Discard::Sample("demo-square-ring-5x5.maze"));
                app.tab = Tab::Build;
            },
            text::fill_opened,
        ),
        (
            "a circle",
            |app| {
                app.forms.create.shape = UnitShape::Circular;
                app.new_grid();
            },
            text::fill_keeps_outline,
        ),
        (
            "a watched build",
            |app| {
                app.generate_maze(true);
                app.session_mut().toggle_pause();
            },
            text::locked,
        ),
        (
            "on Solve",
            |app| {
                app.generate_maze(false);
                app.choose_tab(Tab::Solve);
            },
            text::fill_needs_build,
        ),
        (
            "on Snake",
            |app| {
                app.generate_maze(false);
                app.choose_tab(Tab::Snake);
            },
            text::fill_needs_build,
        ),
    ];
    for (name, make, reason) in cases {
        let (mut window, mut app) = hidden(WIDE, UnitShape::Square, false);
        make(&mut app);
        window.settle(&mut app, 4);
        let before = (size(&app), app.forms.create.rows, app.forms.create.cols);
        assert_eq!(app.fill_refusal(), Some(reason()), "{name}");
        // The key means something else on the other tabs.
        press(&mut window, &mut app, egui::Key::F);
        assert_eq!(says(&mut window, &mut app, reason()), app.tab == Tab::Build, "{name}");
        click(&mut window, &mut app, text::fit_or_fill());
        let update = window.spoken(&mut app);
        let (_, node) = update
            .nodes
            .iter()
            .find(|(_, node)| node.label().is_some_and(|label| label.starts_with(text::fill_canvas())))
            .unwrap_or_else(|| panic!("{name}: no Fill"));
        assert!(node.is_disabled(), "{name}");
        assert_eq!((size(&app), app.forms.create.rows, app.forms.create.cols), before, "{name}");
    }
}

#[test]
fn a_recording_holds_the_maze_at_its_size_and_opens_no_list_over_it() {
    for (state, at) in [(State::LeadIn, WIDE), (State::Recording, WIDE), (State::Recording, LOW)] {
        let mut window = opened(at);
        let mut app = stage(&mut window, Tab::Build, state, "English");
        let before = size(&app);
        press(&mut window, &mut app, egui::Key::F);
        assert_eq!(size(&app), before, "{state:?}");
        assert!(says(&mut window, &mut app, text::locked_recording()), "{state:?}");
        click(&mut window, &mut app, text::fit_or_fill());
        assert!(!egui::Popup::is_any_open(&window.ctx), "{state:?}");
        assert!(app.view_locked(), "{state:?}: still recording");
        app.abort_recording();
    }
}

#[test]
fn the_button_beside_size_does_the_same() {
    for made in [false, true] {
        let (mut window, mut app) = hidden(WIDE, UnitShape::Hexagon, made);
        press(&mut window, &mut app, egui::Key::B);
        click(&mut window, &mut app, text::fill());
        assert!(empty(&app) < 0.1, "{}", empty(&app));
        assert_eq!(app.session().draft(), !made);
    }
}

#[test]
fn closing_the_settings_points_fill_out_once_if_it_would_help() {
    for (at, tip) in [(WIDE, text::fill_tip()), (LOW, text::fill_tip_touch()), (TALL, text::fill_tip_touch())] {
        let shut = |window: &mut Window_, app: &mut App| {
            app.open_page(Page::Tab);
            window.settle(app, 20);
            press(window, app, egui::Key::B);
            window.settle(app, 20);
        };
        let place = format!("{at:?}");
        let started = |full: bool| {
            let mut window = opened(at);
            let mut app = app();
            (app.forms.create.rows, app.forms.create.cols) = (20, 20);
            app.new_grid();
            app.generate_maze(false);
            window.settle(&mut app, 4);
            app.style.fill_tip = crate::gui::fill::Tip::default();
            if full {
                app.close_over();
                app.style.panel_open = false;
                window.settle(&mut app, 20);
                app.fill_canvas(&window.ctx.clone());
                window.wait(&mut app, 5.0);
            }
            (window, app)
        };
        let (mut window, mut app) = started(false);
        shut(&mut window, &mut app);
        assert!(says(&mut window, &mut app, tip), "{place}");
        app.fill_canvas(&window.ctx.clone());
        assert!(!says(&mut window, &mut app, tip), "{place}: it is done");

        let (mut window, mut app) = started(false);
        shut(&mut window, &mut app);
        window.wait(&mut app, 5.0);
        assert!(!says(&mut window, &mut app, tip), "{place}: for a while only");
        shut(&mut window, &mut app);
        assert!(!says(&mut window, &mut app, tip), "{place}: once");

        let (mut window, mut app) = started(true);
        shut(&mut window, &mut app);
        assert!(!says(&mut window, &mut app, tip), "{place}: it fills the canvas already");
    }
    // The grid shown at start follows the canvas by itself.
    let mut window = opened(WIDE);
    let mut app = app();
    window.settle(&mut app, 12);
    press(&mut window, &mut app, egui::Key::B);
    window.settle(&mut app, 20);
    assert!(!says(&mut window, &mut app, text::fill_tip()));
}

#[test]
fn a_method_with_a_least_size_still_gets_a_maze() {
    // This labyrinth needs 14 rows, more than a maze of its size has that is as wide as this window.
    let mut window = opened((1600.0, 330.0, false));
    let mut app = app();
    let create = &mut app.forms.create;
    (create.shape, create.rows, create.cols) = (UnitShape::Square, 14, 18);
    create.generator = crate::engine::GeneratorKind::Classical;
    app.new_grid();
    app.generate_maze(false);
    window.settle(&mut app, 4);
    press(&mut window, &mut app, egui::Key::F);
    assert!(!app.session().draft() && size(&app).0 == 14, "{:?}", size(&app));
    assert!(empty(&app) < 0.1, "{}", empty(&app));
}

#[test]
fn what_fill_says_fits_the_status_of_every_phone_in_every_language() {
    let mut cut = vec![];
    for (width, height) in [(360.0, 640.0), (390.0, 844.0), (844.0, 390.0), (740.0, 360.0), (568.0, 320.0)] {
        // The smallest phone on its side has room for a few words only; a tap on the status shows the rest.
        let small = width < 600.0 && height < width;
        for (language, _) in text::languages() {
            let mut window = opened((width, height, true));
            crate::gui::set_fonts(&window.ctx);
            let mut app = app();
            assert!(text::set_language(language));
            window.settle(&mut app, 4);
            for said in [
                text::fill_full(),
                text::fill_keeps_outline(),
                text::fill_needs_build(),
                text::fill_opened(),
                &app.fill_tip(),
            ] {
                crate::gui::reasons::say(&window.ctx, said);
                if !says(&mut window, &mut app, said) && !small {
                    cut.push(format!("{width} x {height}, {language}: {said}"));
                }
            }
            // The tip names a button that is there and has it.
            let tip = app.fill_tip();
            let places =
                [(text::fit(), text::fit_or_fill()), (text::menu(), text::menu()), (text::more(), text::more())];
            let (_, button) = places.into_iter().find(|(place, _)| tip.contains(place)).unwrap();
            click(&mut window, &mut app, button);
            let update = window.spoken(&mut app);
            let has = |name: &str| name.starts_with(text::fill_canvas());
            assert!(
                super::bars::controls(&window.ctx, &update, ..)
                    .iter()
                    .any(|(_, name)| has(name)),
                "{width} x {height}, {language}: {tip}"
            );
        }
    }
    assert!(cut.is_empty(), "{cut:#?}");
}
