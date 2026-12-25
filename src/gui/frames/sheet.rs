//! An upright window's settings, which come up over the maze from the bottom to two heights.

use super::bottom::{State, opened, stage};
use super::panel::{click, find, press};
use super::*;
use crate::gui::text;

const PHONE: (f32, f32, bool) = (390.0, 844.0, true);

/// A phone with a made maze on it, its settings shut.
fn phone(tab: Tab) -> (Window_, App) {
    let mut window = opened(PHONE);
    let mut app = solved(UnitShape::Square);
    go(&mut app, tab);
    app.style.folded = true;
    window.settle(&mut app, 4);
    assert_eq!((app.style.layout, app.page_shown()), (Layout::Portrait, None));
    (window, app)
}

/// Where the settings over the canvas are, or were last.
fn over(window: &Window_) -> egui::Rect {
    let settings = egui::Id::unique("sheet settings");
    window.ctx.memory(|memory| memory.area_rect(settings)).unwrap()
}

/// The grip at the top of the settings.
fn grip(window: &Window_) -> egui::Pos2 {
    over(window).center_top() + egui::vec2(0.0, 8.0)
}

/// Pulls the settings by their grip, this far down in points.
fn pull(window: &mut Window_, app: &mut App, down: f32) {
    let from = grip(window);
    window.drag(app, &[from, from + egui::vec2(0.0, down / 2.0), from + egui::vec2(0.0, down)]);
    window.settle(app, 8);
}

/// Where the maze is drawn.
fn drawn(window: &mut Window_, app: &mut App) -> egui::Rect {
    let shapes = window.clipped_shapes(app);
    let canvas = app.snapshot.area;
    let settings = app.page_shown().map(|_| over(window));
    let meshes = shapes.iter().filter_map(|clipped| match &clipped.shape {
        // The settings and the bars have icons, which are meshes too.
        _ if !canvas.contains_rect(clipped.clip_rect) => None,
        _ if settings.is_some_and(|settings| settings.contains_rect(clipped.clip_rect)) => None,
        egui::Shape::Mesh(mesh) => Some(mesh.calc_bounds()),
        _ => None,
    });
    let maze = meshes.fold(egui::Rect::NOTHING, egui::Rect::union);
    assert!(maze.is_positive());
    maze
}

/// A tap whose press and release come in one frame, as a browser may send them.
fn quick_tap(window: &mut Window_, app: &mut App, at: egui::Pos2) {
    let button = |pressed| egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    window.frame(app, vec![egui::Event::PointerMoved(at), button(true), button(false)], egui::Modifiers::NONE);
    window.settle(app, 8);
}

#[test]
fn an_upright_windows_settings_change_page_at_a_tap() {
    for quick in [false, true] {
        let tap = |window: &mut Window_, app: &mut App, at: egui::Pos2| {
            if quick {
                quick_tap(window, app, at);
            } else {
                window.click(app, at, egui::Modifiers::NONE);
                window.settle(app, 8);
            }
        };
        let mut window = opened((390.0, 844.0, true));
        let mut app = solved(UnitShape::Square);
        window.settle(&mut app, 4);
        for round in 0..3 {
            let place = format!("quick {quick}, round {round}");
            let settings = find(&mut window, &mut app, "Settings").unwrap();
            tap(&mut window, &mut app, settings);
            let half = over(&window);
            tap(&mut window, &mut app, half.center_top() + egui::vec2(0.0, 8.0));
            let full = over(&window);
            assert!(full.height() > 1.9 * half.height(), "{place}: {half:?} then {full:?}");
            tap(&mut window, &mut app, egui::pos2(195.0, 60.0));
            assert_eq!(app.page_shown(), None, "{place}: a tap on the dimmed maze");
            tap(&mut window, &mut app, settings);
            assert_eq!(over(&window), half, "{place}: half open again");
            let view = find(&mut window, &mut app, "View").unwrap();
            tap(&mut window, &mut app, view);
            assert_eq!(app.page_shown(), Some(Page::View), "{place}");
            let close = find(&mut window, &mut app, "Close").unwrap();
            tap(&mut window, &mut app, close);
            assert_eq!(app.page_shown(), None, "{place}: closed");
        }
    }
}

#[test]
fn settings_slide_to_their_place_and_with_reduced_motion_are_there_at_once() {
    let mut window = opened((390.0, 844.0, true));
    let mut app = solved(UnitShape::Square);
    window.settle(&mut app, 4);
    click(&mut window, &mut app, "Settings");
    let place = |window: &mut Window_, app: &mut App| {
        let texts = window.texts(app);
        texts.into_iter().find(|(text, ..)| text == "View").map(|(_, rect, _)| rect)
    };
    window.wait(&mut app, 1.0);
    let half = place(&mut window, &mut app);
    assert!(half.is_some());
    let down = |place: Option<egui::Rect>| place.unwrap().top();
    app.style.sheet.full = true;
    window.settle(&mut app, 1);
    let above = down(place(&mut window, &mut app));
    window.wait(&mut app, 1.0);
    let full = place(&mut window, &mut app);
    assert!(down(full) < above && above < down(half), "{full:?}, {above}, {half:?}");
    app.style.sheet.full = false;
    window.wait(&mut app, 1.0);
    assert_eq!(place(&mut window, &mut app), half);

    // Closed they slide out, and take no more taps.
    app.close_over();
    window.settle(&mut app, 1);
    assert!(down(place(&mut window, &mut app)) > down(half));
    window.wait(&mut app, 1.0);
    assert_eq!(place(&mut window, &mut app), None);

    window.ctx.all_styles_mut(|style| style.animation_time = 0.0);
    app.open_page(Page::Tab);
    assert_eq!(place(&mut window, &mut app), half);
    app.style.sheet.full = true;
    assert_eq!(place(&mut window, &mut app), full);
    app.close_over();
    assert_eq!(place(&mut window, &mut app), None);
}

#[test]
fn a_pull_takes_the_settings_to_the_next_height_or_shut() {
    let (mut window, mut app) = phone(Tab::Build);
    click(&mut window, &mut app, "Settings");
    let canvas = app.snapshot.area;
    let half = over(&window);
    assert!((half.height() - 0.45 * canvas.height()).abs() < 1.5 && half.bottom() == canvas.bottom(), "{half:?}");
    // A little way, and they go back.
    pull(&mut window, &mut app, -15.0);
    assert_eq!(over(&window), half);
    pull(&mut window, &mut app, 15.0);
    assert_eq!(over(&window), half);
    // Further, and they go on that way.
    pull(&mut window, &mut app, -60.0);
    let full = over(&window);
    assert!((full.height() - 0.9 * canvas.height()).abs() < 1.5, "{full:?}");
    pull(&mut window, &mut app, 60.0);
    assert_eq!(over(&window), half);
    pull(&mut window, &mut app, 60.0);
    assert_eq!(app.page_shown(), None);
    // All the way down from the top, and from a page tab too.
    click(&mut window, &mut app, "Settings");
    assert_eq!(over(&window), half, "half open each time");
    pull(&mut window, &mut app, -60.0);
    pull(&mut window, &mut app, 500.0);
    assert_eq!(app.page_shown(), None);
    click(&mut window, &mut app, "Settings");
    let tab = find(&mut window, &mut app, "View").unwrap();
    window.drag(&mut app, &[tab, tab - egui::vec2(0.0, 40.0), tab - egui::vec2(0.0, 80.0)]);
    window.settle(&mut app, 8);
    assert_eq!((app.page_shown(), over(&window)), (Some(Page::Tab), full), "pulled, not picked");
}

#[test]
fn escape_and_the_settings_button_shut_the_settings_at_either_height() {
    let (mut window, mut app) = phone(Tab::Build);
    for taller in [false, true] {
        for escape in [false, true] {
            click(&mut window, &mut app, "Settings");
            app.style.sheet.full = taller;
            window.settle(&mut app, 4);
            if escape {
                press(&mut window, &mut app, egui::Key::Escape);
            } else {
                click(&mut window, &mut app, "Settings");
            }
            assert_eq!(app.page_shown(), None, "taller {taller}, escape {escape}");
        }
    }
}

#[test]
fn half_open_settings_leave_the_whole_maze_above_them() {
    let (mut window, mut app) = phone(Tab::Solve);
    app.tool = Tool::Start;
    let (canvas, whole) = (app.snapshot.area, drawn(&mut window, &mut app));
    click(&mut window, &mut app, "Settings");
    let (sheet, above) = (over(&window), drawn(&mut window, &mut app));
    assert_eq!(app.snapshot.area, canvas, "a recording and Fill go by the whole canvas");
    assert!(app.session().canvas.is_fitted() && above.bottom() <= sheet.top(), "{above:?} above {sheet:?}");
    assert!(above.height() < whole.height() && above.height() > 0.9 * (sheet.top() - canvas.top()), "{above:?}");
    // A tap on the maze picks a cell there, and the settings stay.
    let before = app.session().selection().endpoints().unwrap().0;
    window.click(&mut app, above.center(), egui::Modifiers::NONE);
    window.settle(&mut app, 4);
    assert_ne!(app.session().selection().endpoints().unwrap().0, before);
    assert_eq!(app.page_shown(), Some(Page::Tab));
    // Taller they cover it, without another change to the maze.
    app.style.sheet.full = true;
    window.settle(&mut app, 4);
    assert_eq!(drawn(&mut window, &mut app), above);
    press(&mut window, &mut app, egui::Key::Escape);
    assert_eq!(drawn(&mut window, &mut app), whole, "and shut they give all of it back");
}

#[test]
fn settings_leave_a_maze_that_was_moved_where_it_is() {
    let (mut window, mut app) = phone(Tab::Build);
    let node = app.session().canvas.node(1, 1).unwrap();
    let size = app.snapshot.area.size();
    app.session_mut().canvas.look_at(node, 60.0, size);
    window.settle(&mut app, 2);
    let before = drawn(&mut window, &mut app);
    click(&mut window, &mut app, "Settings");
    assert!(!app.session().canvas.is_fitted());
    assert_eq!(drawn(&mut window, &mut app), before);
}

#[test]
fn fill_goes_by_the_whole_canvas_under_open_settings() {
    let filled = |opens: bool| {
        let (mut window, mut app) = phone(Tab::Build);
        if opens {
            click(&mut window, &mut app, "Settings");
        }
        press(&mut window, &mut app, egui::Key::F);
        (app.forms.create.rows, app.forms.create.cols)
    };
    assert_ne!(filled(false), (11, 11));
    assert_eq!(filled(true), filled(false));
}

#[test]
fn a_theme_is_seen_undimmed_as_it_is_picked() {
    let (mut window, mut app) = phone(Tab::Build);
    app.open_page(Page::View);
    app.style.themes_open = true;
    window.settle(&mut app, 8);
    let veiled = |window: &mut Window_, app: &mut App| {
        let canvas = app.snapshot.area;
        window.shapes(app).iter().any(|shape| match shape {
            egui::Shape::Rect(shape) => {
                let black = shape.fill.r() == 0 && shape.fill.g() == 0 && shape.fill.b() == 0;
                let clear = shape.fill.a() > 0 && shape.fill.a() < 255;
                black && clear && shape.rect.top() <= canvas.top() + 1.0 && shape.rect.width() >= canvas.width() - 1.0
            }
            _ => false,
        })
    };
    let texts = window.texts(&mut app);
    let themes = crate::gui::themes::all().iter().filter(|(name, _)| *name != app.style.theme);
    let shown = themes.map(|(name, scheme)| (*name, text::theme_name(scheme.name_key())));
    let in_sight = |shown: &str| texts.iter().find(|(text, _, whole)| *whole && text == shown);
    let (theme, at) = shown
        .into_iter()
        .find_map(|(name, shown)| Some((name, in_sight(shown)?.1)))
        .unwrap();
    window.click(&mut app, at.center(), egui::Modifiers::NONE);
    window.settle(&mut app, 4);
    assert_eq!(app.style.theme, theme);
    assert!(app.view_shown() && !veiled(&mut window, &mut app), "nothing over the maze");
    app.style.sheet.full = true;
    window.settle(&mut app, 4);
    assert!(veiled(&mut window, &mut app), "at their tallest the rest is dimmed");
}

#[test]
fn half_open_settings_stay_clear_of_a_race() {
    let mut window = opened(PHONE);
    let mut app = stage(&mut window, Tab::Solve, State::Racing, "English");
    app.open_page(Page::Tab);
    window.settle(&mut app, 8);
    let sheet = over(&window);
    let lanes = &app.race.as_ref().unwrap().lanes;
    let titles: Vec<String> = lanes.iter().map(|lane| lane.contender.title()).collect();
    let maze = drawn(&mut window, &mut app);
    assert!(maze.bottom() <= sheet.top(), "{maze:?} above {sheet:?}");
    let texts = window.texts(&mut app);
    for title in titles {
        let above = |(text, rect, _): &(String, egui::Rect, bool)| *text == title && rect.bottom() < sheet.top();
        assert!(texts.iter().any(above), "{title}");
    }
}
