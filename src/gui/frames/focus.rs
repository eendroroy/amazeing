//! Focus: only the maze and one bar, and everything else as it was on the way back.

use super::bottom::{State, opened, stage};
use super::panel::{click, find, press, shows};
use super::*;
use crate::gui::snake::SnakeMsg;
use crate::gui::{PlayMsg, text};

/// Every kind of window, with whether fingers touch it.
const WINDOWS: [(f32, f32, bool); 8] = [
    (1600.0, 900.0, false),
    (1200.0, 800.0, false),
    (1024.0, 768.0, true),
    (768.0, 1024.0, true),
    (700.0, 1000.0, false),
    (844.0, 390.0, true),
    (390.0, 844.0, true),
    (360.0, 640.0, true),
];

/// A way into Focus or out of it.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Way {
    Key,
    Button,
    Escape,
}

fn go_by(window: &mut Window_, app: &mut App, way: Way) {
    match way {
        Way::Key => {
            window.press(app, egui::Key::B, egui::Modifiers::SHIFT);
            window.settle(app, 8);
        }
        Way::Button if app.style.focus => click(window, app, text::focus_leave()),
        Way::Button => click(window, app, text::focus()),
        Way::Escape => press(window, app, egui::Key::Escape),
    }
}

/// The panels, the canvas, and where the maze is on it at what scale.
fn seen(app: &App) -> (Option<Page>, bool, egui::Rect, egui::Pos2, f32) {
    let (canvas, area) = (&app.session().canvas, app.snapshot.area);
    let corner = canvas.screen_of(area.min, canvas.node(0, 0).unwrap());
    (app.page_shown(), app.view_shown(), area, corner, canvas.scale())
}

/// An app with a solved maze, in a window of this size.
fn at_rest(size: (f32, f32, bool)) -> (Window_, App) {
    let mut window = opened(size);
    let mut app = stage(&mut window, Tab::Solve, State::Idle, "English");
    window.settle(&mut app, 4);
    (window, app)
}

#[test]
fn a_key_a_button_and_escape_all_bring_back_the_same_panel_zoom_and_pan() {
    let look_at = |size: (f32, f32, bool)| {
        let (mut window, mut app) = at_rest(size);
        for page in [None, Some(Page::Tab), Some(Page::View)] {
            for zoomed in [false, true] {
                // Settings over a low window's maze would take the zoom.
                (app.style.folded, app.style.panel_open) = (true, false);
                app.fit();
                window.settle(&mut app, 8);
                if zoomed {
                    let on = app.snapshot.area.right_top() + egui::vec2(-60.0, 60.0);
                    let zoom = vec![egui::Event::PointerMoved(on), egui::Event::Zoom(1.7)];
                    window.frame(&mut app, zoom, egui::Modifiers::NONE);
                }
                if let Some(page) = page {
                    app.open_page(page);
                }
                window.settle(&mut app, 8);
                assert_eq!(app.session().canvas.is_fitted(), !zoomed, "{size:?}, {page:?}");
                let before = seen(&app);
                let kept = app.current_settings();
                for (enter, leave) in [
                    (Way::Key, Way::Key),
                    (Way::Key, Way::Escape),
                    (Way::Button, Way::Button),
                    (Way::Button, Way::Escape),
                ] {
                    let place = format!("{size:?}, {page:?}, zoomed {zoomed}, {enter:?} and {leave:?}");
                    go_by(&mut window, &mut app, enter);
                    assert!(app.style.focus && app.page_shown().is_none() && !app.view_shown(), "{place}");
                    let area = app.snapshot.area;
                    assert!(area.min == egui::Pos2::ZERO && area.right() == size.0, "{place}: {area:?}");
                    let settings = app.current_settings();
                    assert!((settings.panel, settings.view_panel) == (kept.panel, kept.view_panel), "{place}");
                    go_by(&mut window, &mut app, leave);
                    assert!(!app.style.focus, "{place}");
                    assert_eq!(seen(&app), before, "{place}");
                }
            }
        }
    };
    std::thread::scope(|scope| {
        for size in WINDOWS {
            scope.spawn(move || look_at(size));
        }
    });
}

#[test]
fn a_new_window_is_not_in_focus() {
    let (_, app) = at_rest(WINDOWS[1]);
    assert!(!app.style.focus);
}

#[test]
fn a_recording_starts_in_focus_and_holds_it() {
    for size in WINDOWS {
        let (mut window, mut app) = at_rest(size);
        go_by(&mut window, &mut app, Way::Key);
        let area = app.snapshot.area;
        click(&mut window, &mut app, text::record());
        assert!(app.recorder.on && app.style.focus, "{size:?}: its settings wait outside");
        app.forms.speed = 5.0;
        app.recorder.settings.lead_in = 0.2;
        click(&mut window, &mut app, text::watch());
        for _ in 0..12 {
            assert!(app.view_locked() && app.snapshot.area == area, "{size:?}");
            window.press(&mut app, egui::Key::B, egui::Modifiers::SHIFT);
            assert!(app.style.focus, "{size:?}: locked");
        }
        click(&mut window, &mut app, text::focus_leave());
        assert!(app.style.focus, "{size:?}: the button too");
        // Esc asks whether to throw the video away, and does not leave.
        press(&mut window, &mut app, egui::Key::Escape);
        assert!(app.recorder.asking_abort && app.style.focus, "{size:?}");
        app.abort_recording();
        app.recorder.on = false;
        window.settle(&mut app, 2);
        assert_eq!(app.snapshot.area, area, "{size:?}");
        go_by(&mut window, &mut app, Way::Key);
        assert!(!app.style.focus, "{size:?}");
    }
}

#[test]
fn nothing_enters_focus_while_recording() {
    for state in [State::LeadIn, State::Recording] {
        for size in WINDOWS {
            let mut window = opened(size);
            let mut app = stage(&mut window, Tab::Solve, state, "English");
            let area = app.snapshot.area;
            for way in [Way::Key, Way::Button] {
                go_by(&mut window, &mut app, way);
                assert!(!app.style.focus && app.snapshot.area == area, "{size:?}, {state:?}, {way:?}");
            }
            assert!(app.view_locked(), "{size:?}, {state:?}: still recording");
            app.abort_recording();
        }
    }
}

#[test]
fn escape_does_its_other_work_before_it_leaves_focus() {
    let (mut window, mut app) = at_rest(WINDOWS[1]);
    go_by(&mut window, &mut app, Way::Key);

    // The list of statistics, then a game.
    app.play_update(PlayMsg::Start(window.time));
    window.settle(&mut app, 2);
    let status = window.ctx.read_response(egui::Id::unique("status")).unwrap().rect.center();
    window.click(&mut app, status, egui::Modifiers::NONE);
    window.settle(&mut app, 2);
    assert!(crate::gui::status::list_open(&window.ctx));
    press(&mut window, &mut app, egui::Key::Escape);
    assert!(!crate::gui::status::list_open(&window.ctx) && app.game.is_some() && app.style.focus);
    press(&mut window, &mut app, egui::Key::Escape);
    assert!(app.game.is_none() && app.style.focus, "the game stops first");
    press(&mut window, &mut app, egui::Key::Escape);
    assert!(!app.style.focus);

    // A snake's food.
    go(&mut app, Tab::Snake);
    window.settle(&mut app, 2);
    go_by(&mut window, &mut app, Way::Key);
    app.snake_update(SnakeMsg::DropRandom);
    window.settle(&mut app, 1);
    assert!(app.snake_has_food());
    press(&mut window, &mut app, egui::Key::Escape);
    assert!(!app.snake_has_food() && app.style.focus, "the food goes first");
    press(&mut window, &mut app, egui::Key::Escape);
    assert!(!app.style.focus);
}

#[test]
fn a_game_is_played_in_focus_and_the_key_works_in_it() {
    let (mut window, mut app) = at_rest(WINDOWS[6]);
    app.play_update(PlayMsg::Start(window.time));
    window.settle(&mut app, 2);
    for focus in [true, false] {
        go_by(&mut window, &mut app, Way::Key);
        assert!(app.game.is_some() && app.style.focus == focus);
    }
}

#[test]
fn the_settings_keys_leave_focus_with_what_they_name() {
    for size in WINDOWS {
        for (key, page) in [(egui::Key::B, Page::Tab), (egui::Key::V, Page::View)] {
            let (mut window, mut app) = at_rest(size);
            (app.style.folded, app.style.panel_open) = (true, false);
            window.settle(&mut app, 8);
            go_by(&mut window, &mut app, Way::Key);
            press(&mut window, &mut app, key);
            assert!(!app.style.focus, "{size:?}, {key:?}");
            let shown = if page == Page::View {
                app.view_shown()
            } else {
                app.page_shown() == Some(page)
            };
            assert!(shown, "{size:?}, {key:?}");
        }
    }
}

#[test]
fn the_canvas_keys_work_in_focus() {
    let (mut window, mut app) = at_rest(WINDOWS[1]);
    go(&mut app, Tab::Build);
    go_by(&mut window, &mut app, Way::Key);
    let before = (app.session().canvas.maze().rows(), app.session().canvas.maze().cols());
    press(&mut window, &mut app, egui::Key::F);
    let filled = (app.session().canvas.maze().rows(), app.session().canvas.maze().cols());
    assert!(filled != before && app.style.focus, "{before:?} then {filled:?}");
    window.frame(&mut app, vec![egui::Event::Zoom(1.7)], egui::Modifiers::NONE);
    press(&mut window, &mut app, egui::Key::Num0);
    assert!(app.session().canvas.is_fitted() && app.style.focus);
}

#[test]
fn a_maze_opened_in_focus_is_not_drawn_on() {
    for size in [WINDOWS[1], WINDOWS[4]] {
        let (mut window, mut app) = at_rest(size);
        go(&mut app, Tab::Build);
        app.tool = Tool::Wall;
        go_by(&mut window, &mut app, Way::Key);
        app.show("shown.maze".into(), Maze::new(UnitShape::Square, 9, 9, OPEN));
        window.settle(&mut app, 2);
        assert_eq!((app.tab, app.tool, app.style.focus), (Tab::Solve, Tool::Start, true), "{size:?}");
        let at = |app: &App, row, col| {
            let canvas = &app.session().canvas;
            canvas.screen_of(app.snapshot.area.min, canvas.node(row, col).unwrap())
        };
        let across = [at(&app, 2, 2), at(&app, 2, 4), at(&app, 2, 6)];
        window.drag(&mut app, &across);
        assert!(app.session().canvas.maze().data.iter().flatten().all(|&cell| cell == OPEN), "{size:?}");
        let cell = at(&app, 4, 4);
        window.click(&mut app, cell, egui::Modifiers::NONE);
        let starts = &app.session().selection().sources;
        assert_eq!(starts.iter().map(|node| (node.row, node.col)).collect::<Vec<_>>(), [(4, 4)], "{size:?}");
    }
}

#[test]
fn hiding_the_settings_with_focus_says_nothing_of_fill() {
    for size in [WINDOWS[1], WINDOWS[6]] {
        let (mut window, mut app) = at_rest(size);
        go(&mut app, Tab::Build);
        app.open_page(Page::Tab);
        window.settle(&mut app, 8);
        for _ in 0..2 {
            go_by(&mut window, &mut app, Way::Key);
            let tip = app.fill_tip();
            assert!(!shows(&mut window, &mut app, &tip), "{size:?}");
        }
        assert!(find(&mut window, &mut app, text::focus()).is_some(), "{size:?}");
    }
}

#[test]
fn a_window_too_narrow_for_the_button_has_focus_in_its_menu() {
    let (mut window, mut app) = at_rest((568.0, 320.0, true));
    assert_eq!(find(&mut window, &mut app, text::focus()), None);
    let before = seen(&app);
    click(&mut window, &mut app, text::more());
    click(&mut window, &mut app, text::focus());
    assert!(app.style.focus);
    go_by(&mut window, &mut app, Way::Escape);
    assert!(!app.style.focus, "the menu that is gone does not take Esc");
    assert_eq!(seen(&app), before);
}
