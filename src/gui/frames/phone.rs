//! The view panel and the phone layouts: sheets, drawers, taps and pinches.

use super::*;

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
    assert_eq!(app.style.scheme.color_bg, crate::gui::themes::bundled("fjord").unwrap().color_bg);
    assert!(
        crate::gui::themes::all()
            .iter()
            .all(|(name, _)| *name != crate::gui::themes::CUSTOM),
        "custom only when given"
    );
}

#[test]
fn a_phone_shows_the_view_settings_as_a_tab_of_the_sheet() {
    let mut window = Window_::touched(375.0, 812.0);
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
fn a_phones_tabs_leave_room_for_the_settings_button() {
    for width in [360.0, 375.0, 430.0] {
        let mut window = Window_::touched(width, 812.0);
        let mut app = solved(UnitShape::Square);
        window.settle(&mut app, 3);
        let texts = window.texts(&mut app);
        let names = ["Build", "Solve", "Snake", "Mouse", "View", "Settings"];
        let spots = names.map(|name| texts.iter().find(|(text, ..)| text == name).expect(name).1);
        for (at, pair) in spots.windows(2).enumerate() {
            assert!(pair[0].right() < pair[1].left(), "{} runs into {} at {width}", names[at], names[at + 1]);
        }
        assert!(spots[5].right() < width);
    }
}

#[test]
fn a_phone_gives_the_maze_most_of_the_screen_and_opens_the_settings_over_it() {
    let mut window = Window_::touched(375.0, 812.0);
    let mut app = solved(UnitShape::Square);
    window.settle(&mut app, 3);
    assert_eq!(app.style.layout, crate::gui::Layout::Portrait);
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
    let mut window = Window_::touched(375.0, 812.0);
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

/// How tall controls are.
fn control_height(window: &Window_) -> f32 {
    window.ctx.global_style().spacing.interact_size.y
}

#[test]
fn a_tablet_gets_room_for_fingers_at_the_first_tap_and_a_narrow_window_with_a_mouse_does_not() {
    for (width, height) in [(1024.0, 768.0), (768.0, 1024.0)] {
        let mut window = Window_::sized(width, height);
        let mut app = solved(UnitShape::Square);
        app.tool = Tool::Start;
        window.settle(&mut app, 4);
        assert_eq!(control_height(&window), 24.0, "nothing has touched it yet");
        let session = app.session();
        let maze = session.canvas.maze();
        let cells = (0..11).flat_map(|row| (0..11).map(move |col| (row, col)));
        let mut nodes = cells.filter_map(|(row, col)| session.canvas.node(row, col));
        let cell = nodes
            .find(|node| maze[*node] == OPEN && !session.selection().sources.contains(node))
            .unwrap();
        let at = session.canvas.screen_of(app.snapshot.area.min, cell);
        tap(&mut window, &mut app, at);
        assert_eq!(control_height(&window), 24.0, "nothing moves in the frame the tap ends");
        assert_eq!(app.session().selection().sources, [cell], "the tap picked the cell under it");
        window.settle(&mut app, 4);
        assert_eq!(control_height(&window), 36.0);
        // A mouse used after it changes nothing back.
        window.frame(&mut app, vec![egui::Event::PointerMoved(at)], egui::Modifiers::NONE);
        window.settle(&mut app, 4);
        assert_eq!(control_height(&window), 36.0);
    }

    let mut window = Window_::sized(600.0, 900.0);
    let mut app = solved(UnitShape::Square);
    window.settle(&mut app, 4);
    assert_eq!(app.style.layout, crate::gui::Layout::Portrait);
    let at = app.snapshot.area.center();
    let button = |pressed| egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    window.frame(&mut app, vec![egui::Event::PointerMoved(at), button(true)], egui::Modifiers::NONE);
    window.frame(&mut app, vec![button(false)], egui::Modifiers::NONE);
    window.settle(&mut app, 4);
    assert_eq!(control_height(&window), 24.0);
}

#[test]
fn controls_keep_their_size_under_a_finger_and_in_a_recording() {
    let mut window = Window_::sized(1024.0, 768.0);
    let mut app = solved(UnitShape::Square);
    go(&mut app, Tab::Solve);
    app.recorder.on = true;
    window.settle(&mut app, 4);
    app.watch_solve();
    window.settle(&mut app, 4);
    assert!(app.view_locked());
    let area = app.snapshot.area;
    tap(&mut window, &mut app, area.center());
    window.settle(&mut app, 4);
    assert_eq!((control_height(&window), app.snapshot.area), (24.0, area), "a recording keeps its frame");
    app.abort_recording();
    app.recorder.on = false;
    window.settle(&mut app, 4);
    assert_eq!(control_height(&window), 36.0, "and the sizes follow once it ends");

    let mut window = Window_::sized(1024.0, 768.0);
    window.settle(&mut app, 1);
    app.style.touch = false;
    let start = egui::Event::Touch {
        device_id: egui::TouchDeviceId(1),
        id: egui::TouchId(1),
        phase: egui::TouchPhase::Start,
        pos: egui::pos2(500.0, 400.0),
        force: None,
    };
    window.frame(&mut app, vec![start], egui::Modifiers::NONE);
    window.settle(&mut app, 4);
    assert_eq!(control_height(&window), 24.0, "the finger is still down");
}

#[test]
fn a_dropdown_in_a_phones_settings_opens_and_keeps_them_open() {
    let mut window = Window_::touched(375.0, 812.0);
    let mut app = solved(UnitShape::Square);
    window.settle(&mut app, 3);
    app.style.folded = false;
    window.settle(&mut app, 3);
    let spot = |window: &mut Window_, app: &mut App, name: &str| {
        let texts = window.texts(app);
        texts.iter().find(|(text, ..)| text == name).expect(name).1.center()
    };
    // The shape picker, showing the shape chosen.
    let picker = spot(&mut window, &mut app, "Square");
    tap(&mut window, &mut app, picker);
    window.settle(&mut app, 3);
    assert!(!app.style.folded, "the settings stay open");
    assert!(egui::Popup::is_any_open(&window.ctx), "the shape list is open");
    let first = spot(&mut window, &mut app, "Triangle");
    tap(&mut window, &mut app, first);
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
    let mut window = Window_::touched(812.0, 375.0);
    let mut app = solved(UnitShape::Square);
    window.settle(&mut app, 3);
    assert_eq!(app.style.layout, crate::gui::Layout::Landscape);
    let area = app.snapshot.area;
    assert!(area.height() >= 0.6 * 375.0, "{area:?}");
    assert!(area.left() > 150.0, "the drawer is at the left: {area:?}");
    assert_eq!(crate::gui::Layout::of(egui::vec2(SCREEN.0, SCREEN.1)), crate::gui::Layout::Desktop);
}

#[test]
fn two_fingers_pinch_the_maze_without_painting() {
    let mut window = Window_::touched(375.0, 812.0);
    let mut app = solved(UnitShape::Square);
    app.tool = Tool::Wall;
    window.settle(&mut app, 3);
    let area = app.snapshot.area;
    let before = app.session().canvas.maze().data.clone();
    let scale = app.session().canvas.scale();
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
    let session = app.session();
    assert!(session.canvas.scale() > scale * 1.5, "{} from {scale}", session.canvas.scale());
    assert_eq!(session.canvas.maze().data, before, "nothing painted");
}

#[test]
fn a_phones_labels_are_in_the_bundled_fonts() {
    let mut window = Window_::touched(375.0, 812.0);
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
    let mut window = Window_::touched(375.0, 812.0);
    let mut app = solved(UnitShape::Square);
    app.tool = Tool::Mud;
    window.settle(&mut app, 3);
    let before = app.session().canvas.maze().data.clone();
    let undo = app.session().can_undo();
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
    assert_ne!(app.session().canvas.maze().data, before, "the first finger draws");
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
    let session = app.session();
    assert_eq!(session.canvas.maze().data, before, "the stroke is taken back");
    assert_eq!(session.can_undo(), undo);
}

#[test]
fn a_tap_on_an_off_control_says_why_in_a_phones_status_row() {
    let mut window = Window_::touched(375.0, 812.0);
    let mut app = app();
    window.settle(&mut app, 3);
    app.open_code();
    window.settle(&mut app, 3);
    let reason = crate::gui::text::copy_link_needs_code();
    let shown = |window: &mut Window_, app: &mut App| {
        window
            .texts(app)
            .iter()
            .any(|(text, _, _)| reason.starts_with(text.trim_end_matches('…')) && text.len() > 8)
    };
    assert!(!shown(&mut window, &mut app));
    let (_, place, _) = window
        .texts(&mut app)
        .into_iter()
        .find(|(text, _, _)| *text == crate::gui::text::copy_link())
        .expect("Copy link in the code box");
    window.click(&mut app, place.center(), egui::Modifiers::NONE);
    window.press(&mut app, egui::Key::Escape, egui::Modifiers::NONE);
    // A finger lifts: nothing is under the pointer after it.
    window.frame(&mut app, vec![egui::Event::PointerGone], egui::Modifiers::NONE);
    window.settle(&mut app, 3);
    assert!(!app.code_box.open);
    assert!(shown(&mut window, &mut app), "the reason shows for a while");
}

#[test]
fn a_swipe_in_play_on_a_phone_steps_the_way_it_goes_and_does_not_pan() {
    let mut window = Window_::touched(375.0, 812.0);
    let mut app = solved(UnitShape::Square);
    app.tab = Tab::Solve;
    app.enter_tab();
    window.settle(&mut app, 3);
    app.play_update(crate::gui::PlayMsg::Start(window.time));
    window.settle(&mut app, 3);
    let maze = app.session().canvas.maze().clone();
    let play = &app.game.as_ref().unwrap().play;
    let (here, next) = (play.position(), play.next_on_route(&maze).unwrap());
    let way = egui::vec2(next.col as f32 - here.col as f32, next.row as f32 - here.row as f32);
    // A cell and a bit, as drawn: one step.
    let area = app.snapshot.area;
    let cell = (area.width() / maze.cols() as f32).min(area.height() / maze.rows() as f32);
    let from = area.center();
    let points: Vec<_> = (0..=12).map(|i| from + way * cell * 1.3 * i as f32 / 12.0).collect();
    let placed = app.session().canvas.maze_rect(area);
    window.drag(&mut app, &points);
    assert_eq!(app.game.as_ref().unwrap().play.position(), next, "one step toward {way:?}");
    assert_eq!(app.session().canvas.maze_rect(area), placed, "a swipe does not pan");
}

#[test]
fn cell_transitions_can_be_toggled_in_both_layouts() {
    for (width, height) in [(375.0, 812.0), SCREEN] {
        let mut window = Window_::sized(width, height);
        let mut app = solved(UnitShape::Square);
        assert!(!app.style.effects.along.transitions);
        app.style.view_open = true;
        app.style.sheet_view = true;
        app.style.folded = false;
        app.style.themes_open = false;
        app.set_effect_mode(EffectMode::All);
        for tab in [Tab::Build, Tab::Solve] {
            go(&mut app, tab);
            window.settle(&mut app, 5);
            let before = app.style.effects.along.transitions;
            let (_, rect, visible) = window
                .texts(&mut app)
                .into_iter()
                .find(|(label, ..)| label == "Cell transitions")
                .expect("Cell transitions checkbox");
            assert!(visible, "{width} × {height}, {tab:?}, {rect:?}");
            window.click(&mut app, rect.center(), egui::Modifiers::NONE);
            assert_eq!(app.style.effects.along.transitions, !before);
            assert_eq!(app.effect_mode(), EffectMode::Custom);
        }
    }
}
