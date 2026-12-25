//! The settings panel: what shows in it, where it sits in each window, and what closes it.

use super::bars::controls;
use super::bottom::{State, opened, stage};
use super::*;

/// Presses a key alone and lets a panel slide open or shut.
pub(super) fn press(window: &mut Window_, app: &mut App, key: egui::Key) {
    window.press(app, key, egui::Modifiers::NONE);
    window.settle(app, 8);
}

/// The middle of the control with this name.
pub(super) fn find(window: &mut Window_, app: &mut App, name: &str) -> Option<egui::Pos2> {
    let update = window.spoken(app);
    let controls = controls(&window.ctx, &update, ..);
    let control = controls.iter().find(|(_, own)| own == name)?;
    Some(control.0.center())
}

/// Clicks the control with this name and lets a panel slide open or shut.
pub(super) fn click(window: &mut Window_, app: &mut App, name: &str) {
    let at = find(window, app, name).unwrap_or_else(|| panic!("no {name} in {:?}", window.size));
    window.click(app, at, egui::Modifiers::NONE);
    window.settle(app, 8);
}

/// Whether this text is drawn.
pub(super) fn shows(window: &mut Window_, app: &mut App, name: &str) -> bool {
    window.texts(app).iter().any(|(text, ..)| text == name)
}

#[test]
fn b_closes_the_panel_and_v_swaps_the_view_into_it() {
    let mut window = opened((SCREEN.0, SCREEN.1, false));
    let mut app = solved(UnitShape::Square);
    go(&mut app, Tab::Build);
    window.settle(&mut app, 8);
    assert_eq!(app.page_shown(), Some(Page::Tab), "open the first time");
    let beside = app.snapshot.area.width();
    assert!(shows(&mut window, &mut app, "Shape"));

    press(&mut window, &mut app, egui::Key::B);
    let alone = app.snapshot.area.width();
    assert!(alone >= SCREEN.0 - 1.0 && beside < alone - 200.0, "{beside} then {alone}");
    assert!(!shows(&mut window, &mut app, "Shape"));

    // V opens a closed panel at the view, and leaves it for the tab's settings.
    press(&mut window, &mut app, egui::Key::V);
    assert!(app.view_shown() && (app.snapshot.area.width() - beside).abs() < 1.0, "one panel, of one width");
    assert!(shows(&mut window, &mut app, "Theme") && !shows(&mut window, &mut app, "Shape"));
    press(&mut window, &mut app, egui::Key::V);
    assert_eq!(app.page_shown(), Some(Page::Tab));

    // B closes whatever shows, and opens the tab's settings.
    press(&mut window, &mut app, egui::Key::V);
    press(&mut window, &mut app, egui::Key::B);
    assert_eq!(app.page_shown(), None);
    press(&mut window, &mut app, egui::Key::B);
    assert_eq!(app.page_shown(), Some(Page::Tab));
    // A tab brings its settings back in the view's place, and opens nothing by itself.
    press(&mut window, &mut app, egui::Key::V);
    click(&mut window, &mut app, "Solve");
    assert_eq!((app.page_shown(), app.tab), (Some(Page::Tab), Tab::Solve));
    press(&mut window, &mut app, egui::Key::B);
    click(&mut window, &mut app, "Build");
    assert_eq!((app.page_shown(), app.tab), (None, Tab::Build));
}

#[test]
fn the_panel_is_remembered_and_older_settings_open_it() {
    use settings::{Panel, Settings};
    let shown = |settings: Settings, width: f32| {
        let mut window = Window_::sized(width, 900.0);
        let mut app = remembering(settings);
        window.settle(&mut app, 8);
        (app.page_shown(), app.view_shown(), app.current_settings().panel)
    };
    let with = |panel, view_panel| Settings {
        panel,
        view_panel,
        ..Default::default()
    };
    let (tab, view) = (Some(Page::Tab), Some(Page::View));
    // Files from before the panel could close hold only the view panel, which counts where there is room for both.
    assert_eq!(shown(with(None, None), 1200.0), (tab, false, Some(Panel::Tab)));
    assert_eq!(shown(with(None, Some(true)), 1200.0), (tab, false, Some(Panel::Tab)));
    assert_eq!(shown(with(None, Some(true)), 1600.0), (tab, true, Some(Panel::Tab)));
    assert_eq!(shown(with(None, Some(false)), 1600.0), (tab, false, Some(Panel::Tab)));
    assert_eq!(shown(with(Some(Panel::Closed), None), 1200.0), (None, false, Some(Panel::Closed)));
    assert_eq!(shown(with(Some(Panel::View), None), 1200.0), (view, true, Some(Panel::View)));
    // A phone's settings start closed and leave the choice alone.
    assert_eq!(shown(with(Some(Panel::View), None), 390.0), (None, false, Some(Panel::View)));

    let mut window = Window_::new();
    let mut app = app();
    window.settle(&mut app, 2);
    for (key, panel) in [(egui::Key::V, Panel::View), (egui::Key::B, Panel::Closed), (egui::Key::B, Panel::Tab)] {
        press(&mut window, &mut app, key);
        assert_eq!(app.current_settings().panel, Some(panel));
    }
}

#[test]
fn a_wide_window_has_a_panel_at_each_side() {
    let mut window = Window_::sized(1600.0, 900.0);
    let mut app = solved(UnitShape::Square);
    window.settle(&mut app, 8);
    let area = |app: &App| (app.snapshot.area.left(), app.snapshot.area.right());
    let (left, right) = area(&app);
    assert!(left > 200.0 && right >= 1599.0);
    press(&mut window, &mut app, egui::Key::V);
    assert!(app.view_shown() && app.page_shown() == Some(Page::Tab), "both at once");
    assert!(area(&app).0 == left && area(&app).1 < right - 200.0);
    assert_eq!(app.current_settings().view_panel, Some(true));
    // B closes the one at the left alone.
    press(&mut window, &mut app, egui::Key::B);
    assert!(app.view_shown() && app.page_shown().is_none() && area(&app).0 < 1.0);
    // A narrower window has the left one only, and the right one comes back with the room.
    window.size.x = 1599.0;
    window.settle(&mut app, 8);
    assert!(!app.view_shown() && area(&app) == (0.0, 1599.0), "{:?}", area(&app));
    window.size.x = 1600.0;
    window.settle(&mut app, 8);
    assert!(app.view_shown());

    // The view moves to its own panel when the window grows around it.
    press(&mut window, &mut app, egui::Key::V);
    window.size.x = 1200.0;
    window.settle(&mut app, 2);
    press(&mut window, &mut app, egui::Key::V);
    assert_eq!(app.page_shown(), Some(Page::View));
    window.size.x = 1600.0;
    window.settle(&mut app, 8);
    assert!(app.page_shown() == Some(Page::Tab) && app.view_shown());
}

#[test]
fn a_low_window_slides_the_settings_over_the_maze() {
    for (width, height) in [(844.0, 390.0), (1200.0, 450.0), (568.0, 320.0)] {
        let mut window = opened((width, height, true));
        let mut app = solved(UnitShape::Square);
        go(&mut app, Tab::Build);
        app.tool = Tool::Wall;
        window.settle(&mut app, 4);
        assert_eq!((app.style.layout, app.page_shown()), (Layout::Low, None), "closed until asked for");
        let area = app.snapshot.area;
        let placed = app.session().canvas.maze_rect(area);
        let cells = app.session().canvas.maze().data.clone();
        assert!(area.left() < 1.0 && area.right() > width - 1.0);

        for page in [Page::Tab, Page::View] {
            match page {
                Page::View => app.toggle_view(),
                _ => click(&mut window, &mut app, "Settings"),
            }
            window.settle(&mut app, 4);
            assert_eq!(app.page_shown(), Some(page));
            let over = egui::Id::unique("sheet settings");
            let over = window.ctx.memory(|memory| memory.area_rect(over)).unwrap();
            assert!(area.contains_rect(over.shrink(1.0)), "between the bars: {over:?} in {area:?}");
            assert!(over.left() < 1.0 && over.width() <= 0.71 * width, "{over:?}");
            assert_eq!(app.session().canvas.maze_rect(app.snapshot.area), placed, "the maze stays where it is");
            // A click on the maze beside it only closes it.
            let beside = egui::pos2(f32::midpoint(over.right(), placed.right()), placed.center().y);
            window.click(&mut app, beside, egui::Modifiers::NONE);
            window.settle(&mut app, 2);
            assert_eq!(app.page_shown(), None);
            assert_eq!(app.session().canvas.maze().data, cells, "and draws nothing");
        }
        click(&mut window, &mut app, "Settings");
        press(&mut window, &mut app, egui::Key::Escape);
        assert_eq!(app.page_shown(), None, "Esc closes it");
        // Then the maze takes clicks again.
        window.click(&mut app, placed.center(), egui::Modifiers::NONE);
        assert_ne!(app.session().canvas.maze().data, cells);
    }
}

#[test]
fn settings_over_the_maze_work_again_after_a_click_beside_them_closed_them() {
    // Half open on an upright window they leave the maze to be worked with, so only the full height closes this way.
    for (size, beside) in [((844.0, 390.0, true), (700.0, 200.0)), ((390.0, 844.0, true), (195.0, 100.0))] {
        let mut window = opened(size);
        let mut app = solved(UnitShape::Square);
        window.settle(&mut app, 4);
        app.style.themes_open = false;
        for _ in 0..2 {
            press(&mut window, &mut app, egui::Key::V);
            app.style.sheet.full = true;
            window.settle(&mut app, 4);
            let (before, over) = (app.style.effects_mode, egui::Id::unique("sheet settings"));
            let texts = window.texts(&mut app);
            let sheet = window.ctx.memory(|memory| memory.area_rect(over)).unwrap();
            let other = if before == EffectMode::Calm { "None" } else { "Calm" };
            let (_, at, _) = texts
                .iter()
                .find(|(text, at, _)| text == other && sheet.contains_rect(*at))
                .unwrap();
            window.click(&mut app, at.center(), egui::Modifiers::NONE);
            assert_ne!(app.style.effects_mode, before, "{size:?}: a control takes its click");
            assert!(app.view_shown(), "{size:?}: and the settings stay");
            window.click(&mut app, egui::pos2(beside.0, beside.1), egui::Modifiers::NONE);
            window.settle(&mut app, 4);
            assert_eq!(app.page_shown(), None, "{size:?}");
        }
    }
}

#[test]
fn every_page_opens_from_the_controls_of_every_window() {
    for (width, height, touch) in [
        (1920.0, 1080.0, false),
        (1440.0, 900.0, false),
        (1200.0, 800.0, false),
        (1024.0, 768.0, true),
        (768.0, 1024.0, true),
        (700.0, 1000.0, false),
        (1200.0, 450.0, false),
        (844.0, 390.0, true),
        (568.0, 320.0, true),
        (390.0, 844.0, true),
        (360.0, 640.0, true),
    ] {
        let place = format!("{width} x {height}");
        let mut window = opened((width, height, touch));
        let mut app = solved(UnitShape::Square);
        go(&mut app, Tab::Build);
        window.settle(&mut app, 4);
        if app.page_shown().is_some() {
            click(&mut window, &mut app, "Settings");
            assert_eq!(app.page_shown(), None, "{place}");
        }
        for (tab, named) in [(Tab::Build, "Shape"), (Tab::Solve, "Solver")] {
            app.choose_tab(tab);
            click(&mut window, &mut app, "Settings");
            assert!(shows(&mut window, &mut app, named), "{place}: {named}");
            click(&mut window, &mut app, "Settings");
            assert_eq!(app.page_shown(), None, "{place}");
        }
        // The view has a button, or its place in the menu: under More in the lowest windows.
        let ways = ["View", "More", "Menu"];
        let way = ways.into_iter().find(|way| find(&mut window, &mut app, way).is_some());
        let way = way.unwrap_or_else(|| panic!("{place}: no way to the view"));
        click(&mut window, &mut app, way);
        if way != "View" {
            click(&mut window, &mut app, "View settings");
        }
        assert!(app.view_shown() && shows(&mut window, &mut app, "Theme"), "{place}");
        // The record button arms the recorder; its settings open at once, or from the chip where they would hide
        // much of the maze.
        app.close_over();
        window.settle(&mut app, 2);
        click(&mut window, &mut app, "Record");
        assert!(app.recorder.on, "{place}");
        let after = if app.style.layout.compact() { None } else { Some(Page::Tab) };
        if app.style.layout == Layout::Portrait {
            assert_eq!(app.page_shown(), Some(Page::Video), "{place}");
            click(&mut window, &mut app, "View");
            assert_eq!(app.page_shown(), Some(Page::View), "{place}");
            click(&mut window, &mut app, "Video");
            assert_eq!(app.page_shown(), Some(Page::Video), "{place}");
            click(&mut window, &mut app, "Close");
        } else {
            let settings = &app.recorder.settings;
            let chip = format!("{} · {}", settings.resolution.label(), settings.shape.label());
            if after.is_some() {
                assert_eq!(app.page_shown(), Some(Page::Video), "{place}");
                click(&mut window, &mut app, "Done");
            }
            assert_eq!(app.page_shown(), after, "{place}: nothing opens over a low window's maze unasked");
            click(&mut window, &mut app, &chip);
            assert_eq!(app.page_shown(), Some(Page::Video), "{place}");
            assert!(shows(&mut window, &mut app, "Video"), "{place}");
            click(&mut window, &mut app, "Done");
        }
        assert_eq!(app.page_shown(), after, "{place}");
        // Turning the recorder off leaves no page behind.
        app.open_page(Page::Video);
        app.recorder.on = false;
        window.settle(&mut app, 8);
        assert_eq!(app.page_shown(), after, "{place}");
    }
}

#[test]
fn a_recording_keeps_the_panel_as_it_was_and_the_canvas_with_it() {
    let sizes = [(1600.0, 900.0, false), (1200.0, 800.0, false), (844.0, 390.0, true), (390.0, 844.0, true)];
    for size in sizes {
        for state in [State::LeadIn, State::Recording] {
            let mut window = opened(size);
            let mut app = stage(&mut window, Tab::Solve, state, "English");
            let place = format!("{size:?}, {state:?}");
            assert!(app.view_locked(), "{place}");
            let held = |app: &App| (app.page_shown(), app.view_shown(), app.snapshot.area);
            let before = held(&app);
            for key in [egui::Key::B, egui::Key::V] {
                press(&mut window, &mut app, key);
                assert_eq!(held(&app), before, "{place}, {key:?}");
            }
            for name in ["Settings", "View"] {
                if let Some(at) = find(&mut window, &mut app, name) {
                    window.click(&mut app, at, egui::Modifiers::NONE);
                    window.settle(&mut app, 8);
                }
                assert_eq!(held(&app), before, "{place}, {name}");
            }
            assert!(app.view_locked(), "{place}: still recording");
            app.abort_recording();
        }
    }
}

#[test]
fn a_run_clears_the_settings_off_the_maze_before_it_is_recorded() {
    for size in [(844.0, 390.0, true), (390.0, 844.0, true)] {
        for record in [false, true] {
            let mut window = opened(size);
            let mut app = solved(UnitShape::Square);
            go(&mut app, Tab::Solve);
            app.forms.speed = 5.0;
            app.recorder.on = record;
            app.recorder.settings.lead_in = 0.0;
            window.settle(&mut app, 3);
            app.open_page(Page::Tab);
            window.settle(&mut app, 3);
            app.watch_solve();
            window.settle(&mut app, 1);
            assert_eq!((app.page_shown(), app.view_locked()), (None, record), "{size:?}: gone in the first frame");
            // They can be opened again over a run nobody records.
            press(&mut window, &mut app, egui::Key::B);
            assert_eq!(app.page_shown().is_some(), !record, "{size:?}");
            window.settle(&mut app, 3);
            assert_eq!(app.page_shown().is_some(), !record, "{size:?}: and they stay");
            app.abort_recording();
        }
        // Docked, they stay through a run.
        let mut window = Window_::new();
        let mut app = solved(UnitShape::Square);
        go(&mut app, Tab::Solve);
        app.forms.speed = 5.0;
        app.watch_solve();
        window.settle(&mut app, 3);
        assert!(app.run_going() && app.page_shown() == Some(Page::Tab));
    }
}

#[test]
fn a_picture_of_the_maze_leaves_out_the_settings_over_it() {
    for (size, page) in [((844.0, 390.0, true), Page::Tab), ((390.0, 844.0, true), Page::View)] {
        let mut window = opened(size);
        let mut app = solved(UnitShape::Square);
        go(&mut app, Tab::Build);
        window.settle(&mut app, 3);
        app.open_page(page);
        window.settle(&mut app, 3);
        let named = if page == Page::Tab { "Shape" } else { "Theme" };
        assert!(shows(&mut window, &mut app, named));
        app.save_image(&window.ctx);
        // The picture is of the frame that asks for it or the one after.
        assert!(!shows(&mut window, &mut app, named) && !shows(&mut window, &mut app, named), "{size:?}");
        window.settle(&mut app, 2);
        assert!(shows(&mut window, &mut app, named), "{size:?}: and they come back as they were");
        assert_eq!(app.page_shown(), Some(page));
    }
}
