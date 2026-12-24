//! The top bar: one row that fits at every width, what gives way first, and where it goes.

use super::mouse_text::MAP;
use super::*;
use crate::gui::mouse::MouseMsg;
use crate::gui::recorder::Phase;
use crate::gui::snake::SnakeMsg;
use crate::gui::{Layout, text};

/// A control's place, and what a screen reader calls it.
type Control = (egui::Rect, String);

/// The controls that take focus above `bottom`, from left to right. `update` is what a screen reader was told.
fn controls(ctx: &egui::Context, update: &egui::accesskit::TreeUpdate, bottom: f32) -> Vec<Control> {
    let mut controls = ctx.viewport(|viewport| {
        let layers = viewport.prev_pass.widgets.layers();
        let controls = layers.flat_map(|(_, controls)| controls.iter());
        let controls = controls.filter(|control| control.visible && control.sense.is_focusable());
        controls
            .filter(|control| control.rect.center().y < bottom)
            .map(|control| {
                let node = update.nodes.iter().find(|(id, _)| *id == control.id.accesskit_id());
                let name = node.and_then(|(_, node)| node.label()).unwrap_or_default();
                (control.rect, name.to_owned())
            })
            .collect::<Vec<_>>()
    });
    controls.sort_by(|a, b| a.0.left().total_cmp(&b.0.left()));
    controls
}

fn overlap(controls: &[Control]) -> Option<String> {
    let pair = controls.windows(2).find(|pair| pair[0].0.right() > pair[1].0.left() + 0.5)?;
    Some(format!("{:?} runs into {:?}", pair[0], pair[1]))
}

/// Looks at the bar of windows of these widths and this height, on every tab.
fn look_at(touch: bool, language: &str, widths: std::ops::RangeInclusive<usize>, height: f32) {
    for width in widths.step_by(28) {
        let mut window = if touch {
            Window_::touched(width as f32, height)
        } else {
            Window_::sized(width as f32, height)
        };
        crate::gui::set_fonts(&window.ctx);
        window.ctx.enable_accesskit();
        let mut app = app();
        assert!(text::set_language(language));
        let name = "a-maze-with-quite-a-long-name-of-its-own.txt";
        app.show(name.into(), crate::file::parse_maze(MAP).unwrap());
        let mut kept: Option<(f32, Vec<Control>)> = None;
        for tab in Tab::ALL {
            go(&mut app, tab);
            window.settle(&mut app, 3);
            let place = format!("{width} x {height}, touch {touch}, {language}, {}", tab.name());
            let update = window.spoken(&mut app);
            let bottom = app.snapshot.area.top();
            assert_eq!(bottom, if touch { 46.0 } else { 40.0 }, "{place}");
            let controls = controls(&window.ctx, &update, bottom);
            for (rect, name) in &controls {
                assert!(!name.is_empty(), "{place}: a control at {rect:?} has no name");
                let inside = rect.left() >= 7.5 && rect.right() <= width as f32 - 7.5 && rect.top() >= 0.0;
                assert!(inside && rect.bottom() <= bottom, "{place}: {name} is at {rect:?}");
            }
            assert_eq!(overlap(&controls), None, "{place}");
            let line = controls[0].0.center().y;
            let off = controls.iter().find(|(rect, _)| (rect.center().y - line).abs() > 0.6);
            assert_eq!(off, None, "{place}: off the line at {line}");
            // Only the tools change from tab to tab: the tabs stay under the pointer that picks them.
            let mut tools = crate::gui::Tool::ALL.map(|(_, name, _)| name()).to_vec();
            tools.extend([text::other_tools(), text::snake_clear(), text::snake_random()]);
            let fixed = controls.into_iter().filter(|(_, name)| !tools.contains(&name.as_str()));
            let fixed: Vec<Control> = fixed.collect();
            match &kept {
                Some((height, before)) => assert_eq!((*height, before), (bottom, &fixed), "{place}"),
                None => kept = Some((bottom, fixed)),
            }
        }
    }
}

#[test]
fn the_top_bar_is_one_row_that_fits_at_every_width() {
    let windows = [
        (false, 700..=1600, 700.0),
        (true, 700..=1600, 700.0),
        (true, 568..=908, 320.0),
        (true, 340..=680, 800.0),
        (false, 340..=680, 800.0),
    ];
    std::thread::scope(|scope| {
        for (language, _) in text::languages() {
            for (touch, widths, height) in windows.clone() {
                scope.spawn(move || look_at(touch, language, widths, height));
            }
        }
    });
}

/// The bar alone, as a phone on its side has it, at any width: narrower than any window that has it.
struct Bar {
    window: Window_,
    app: App,
}

impl Bar {
    fn new() -> Self {
        let window = Window_::sized(1400.0, 600.0);
        crate::gui::set_fonts(&window.ctx);
        window.ctx.enable_accesskit();
        let mut app = solved(UnitShape::Square);
        go(&mut app, Tab::Build);
        Self { window, app }
    }

    fn frame(&mut self, events: Vec<egui::Event>) -> Vec<Control> {
        self.window.time += 0.05;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, self.window.size)),
            time: Some(self.window.time),
            events,
            ..Default::default()
        };
        let app = &mut self.app;
        let mut output = self.window.ctx.run_ui(input, |ui| {
            crate::gui::look::dress(ui.ctx(), &app.style.scheme, false);
            app.style.layout = Layout::Landscape;
            app.top_bar(ui);
        });
        output.textures_delta.clear();
        controls(&self.window.ctx, &output.platform_output.accesskit_update.unwrap(), f32::INFINITY)
    }

    fn at(&mut self, width: f32) -> Vec<Control> {
        self.window.size.x = width;
        self.frame(vec![]);
        self.frame(vec![])
    }

    /// Clicks a control by its name, and returns what is then shown.
    fn click(&mut self, name: &str) -> Vec<Control> {
        let shown = self.frame(vec![]);
        let at = shown.iter().find(|(_, own)| own == name);
        let at = at.unwrap_or_else(|| panic!("no {name} in {shown:?}")).0.center();
        let button = |pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        self.frame(vec![egui::Event::PointerMoved(at)]);
        self.frame(vec![button(true)]);
        self.frame(vec![button(false)]);
        self.frame(vec![]);
        self.frame(vec![])
    }
}

#[test]
fn the_bar_folds_its_least_used_parts_first() {
    let mut bar = Bar::new();
    let has = |controls: &[Control], name: &str| controls.iter().any(|(_, own)| own == name);
    // The widest bar without each part, in the order they are to give way.
    let mut without = [0.0_f32; 7];
    for width in (300..=1400).rev().step_by(5) {
        let shown = bar.at(width as f32);
        assert_eq!(overlap(&shown), None, "{width} wide");
        assert!(shown.last().unwrap().0.right() <= width as f32, "{width} wide: {shown:?}");
        let fit = shown.iter().find(|(_, name)| name == "Fit");
        let kept = [
            has(&shown, "Erase"),
            has(&shown, "Maze code"),
            has(&shown, "File"),
            fit.is_some_and(|(rect, _)| rect.width() > 31.0),
            has(&shown, "Start") && has(&shown, "Goal"),
            fit.is_some(),
            has(&shown, "Solve"),
        ];
        for (kept, without) in kept.into_iter().zip(&mut without) {
            if !kept {
                *without = without.max(width as f32);
            }
        }
    }
    assert!(without.iter().all(|width| (300.0..1400.0).contains(width)), "each folds in time: {without:?}");
    assert!(without.is_sorted_by(|a, b| a > b), "one after the other: {without:?}");
}

#[test]
fn what_the_bar_has_no_room_for_is_under_more() {
    let mut bar = Bar::new();
    bar.at(1400.0);
    let shown = bar.click("More");
    let top = |name: &str| shown.iter().find(|(_, own)| own == name).unwrap().0;
    let gap = top("Shortcuts").top() - top("More").bottom();
    assert!(gap < 14.0, "nothing folded, so no line above the first item: {gap}");
    bar.click("More");

    bar.at(300.0);
    let shown = bar.click("More");
    for name in ["File", "Edit", "Maze code…", "Fit the maze to the screen", "Shortcuts", "Language"] {
        assert!(shown.iter().any(|(_, own)| own.starts_with(name)), "no {name} in {shown:?}");
    }
    bar.click("Shortcuts");
    assert_eq!(bar.app.window, Some(Window::Help));

    // The tabs are behind the open one's name, and picking another opens it.
    bar.click("Build");
    bar.click("Snake");
    assert_eq!(bar.app.tab, Tab::Snake);
    let shown = bar.click("Snake");
    assert!(shown.iter().any(|(_, name)| name == "Mouse"), "{shown:?}");
}

#[test]
fn folded_tools_show_the_one_in_hand_and_list_the_rest() {
    let mut bar = Bar::new();
    bar.at(760.0);
    bar.click("Other tools");
    bar.click("Mud");
    assert_eq!(bar.app.tool, Tool::Mud);
    let shown = bar.at(760.0);
    assert!(shown.iter().any(|(_, name)| name == "Mud"), "{shown:?}");
    // It stays there while Start is in hand.
    bar.click("Start");
    let shown = bar.at(760.0);
    assert_eq!(bar.app.tool, Tool::Start);
    assert!(shown.iter().any(|(_, name)| name == "Mud"), "{shown:?}");
    assert!(!shown.iter().any(|(_, name)| name == "Wall"), "{shown:?}");
}

#[test]
fn a_phone_on_its_side_swaps_the_views_settings_with_the_tabs_from_the_bar() {
    let mut window = Window_::touched(844.0, 390.0);
    let mut app = solved(UnitShape::Square);
    window.ctx.enable_accesskit();
    go(&mut app, Tab::Solve);
    app.recorder.on = true;
    window.settle(&mut app, 3);
    let spot = |window: &mut Window_, app: &mut App, name: &str| {
        let update = window.spoken(app);
        let controls = controls(&window.ctx, &update, app.snapshot.area.top());
        let control = controls.iter().find(|(_, own)| own == name).expect(name);
        control.0.center()
    };
    let view = spot(&mut window, &mut app, "View");
    window.click(&mut app, view, egui::Modifiers::NONE);
    assert!(app.view_shown());
    // The video's settings cover the view's, and View brings its own back.
    app.toggle_video_page();
    assert!(!app.view_shown());
    window.click(&mut app, view, egui::Modifiers::NONE);
    assert!(app.view_shown() && !app.video_page_shown());
    let solve = spot(&mut window, &mut app, "Solve");
    window.click(&mut app, solve, egui::Modifiers::NONE);
    assert!(!app.view_shown() && app.tab == Tab::Solve);
}

#[test]
fn the_mazes_name_moves_no_tab_and_says_when_it_is_unsaved() {
    let mut window = Window_::new();
    window.ctx.enable_accesskit();
    let mut app = solved(UnitShape::Square);
    window.settle(&mut app, 3);
    let mut look = |app: &mut App| {
        let update = window.spoken(app);
        let heard = update.nodes.iter().any(|(_, node)| {
            let said = node.label().or(node.value()).unwrap_or_default();
            said == app.title().unwrap()
        });
        let controls = controls(&window.ctx, &update, app.snapshot.area.top());
        (controls.into_iter().find(|(_, name)| name == "Build").unwrap().0, heard)
    };
    let (unnamed, heard) = look(&mut app);
    assert!(app.title().unwrap().ends_with("(unsaved)") && heard);
    let name = "a-maze-with-quite-a-long-name-of-its-own.txt";
    app.show(name.into(), crate::file::parse_maze(MAP).unwrap());
    let (named, heard) = look(&mut app);
    assert!(app.title().unwrap() == name && heard);
    assert_eq!(unnamed, named);
}

#[test]
fn every_tabs_name_has_room_around_it_in_every_language() {
    for (language, _) in text::languages() {
        let mut window = Window_::new();
        crate::gui::set_fonts(&window.ctx);
        window.ctx.enable_accesskit();
        let mut app = solved(UnitShape::Square);
        assert!(text::set_language(language));
        window.settle(&mut app, 3);
        let update = window.spoken(&mut app);
        let controls = controls(&window.ctx, &update, app.snapshot.area.top());
        let texts = window.texts(&mut app);
        for tab in Tab::ALL {
            let (place, _) = controls.iter().find(|(_, name)| name == tab.name()).unwrap();
            let inside = |rect: &egui::Rect| place.contains(rect.center());
            let (_, name, _) = texts.iter().find(|(_, rect, _)| inside(rect)).unwrap();
            let side = (name.left() - place.left()).min(place.right() - name.right());
            assert!(side >= 5.0, "{language}: {} has {side} beside it", tab.name());
        }
    }
}

/// What the recorder follows, on the tab that starts it.
#[derive(Debug, Clone, Copy)]
enum Run {
    Build,
    Solve,
    Race,
    Snake,
    Mouse,
}

/// Records a run in a window of this size, and returns the canvas just before it, then every one it had while recorded.
fn recorded(run: Run, (width, height, touch): (f32, f32, bool), language: &str, lead_in: f32) -> Vec<egui::Rect> {
    let mut window = if touch {
        Window_::touched(width, height)
    } else {
        Window_::sized(width, height)
    };
    crate::gui::set_fonts(&window.ctx);
    let mut app = solved(UnitShape::Square);
    assert!(text::set_language(language));
    if matches!(run, Run::Mouse) {
        app.show("rooms.txt".into(), crate::file::parse_maze(MAP).unwrap());
    }
    let tab = match run {
        Run::Build => Tab::Build,
        Run::Solve | Run::Race => Tab::Solve,
        Run::Snake => Tab::Snake,
        Run::Mouse => Tab::Mouse,
    };
    go(&mut app, tab);
    if matches!(run, Run::Race) {
        app.forms.compare = vec![SolverKind::Bfs.into(), SolverKind::AStar.into()];
    }
    app.recorder.on = true;
    // The recorder's pauses run on the real clock, which these frames outrun.
    app.recorder.settings.lead_in = lead_in;
    app.forms.speed = 300.0;
    window.settle(&mut app, 4);
    let mut areas = vec![app.snapshot.area];
    match run {
        Run::Build => app.generate_maze(true),
        Run::Solve | Run::Race => app.watch_solve(),
        Run::Snake => app.snake_update(SnakeMsg::Start),
        Run::Mouse => app.mouse_update(MouseMsg::Start),
    }
    let place = format!("{run:?}, {width} x {height}, touch {touch}, {language}, lead-in {lead_in}");
    // A lead-in stands still; a solve is followed a few frames past its end.
    let (mut ended, mut left) = (lead_in > 0.0, if lead_in > 0.0 { 6 } else { 40 });
    while left > 0 {
        window.settle(&mut app, 1);
        left -= 1;
        if !ended && matches!(app.recorder.phase(), Phase::Tail(_)) {
            (ended, left) = (true, 3);
        }
        assert!(app.recorder.is_recording(), "{place}: stopped");
        areas.push(app.snapshot.area);
        if app.style.layout == Layout::Desktop {
            // The row's buttons stay in the window and above the status row.
            let (left, top) = app.snapshot.area.left_bottom().into();
            let row = egui::Rect::from_min_max(egui::pos2(left, top), egui::pos2(width, height - 28.0));
            let rects: Vec<egui::Rect> = window.ctx.viewport(|viewport| {
                let layers = viewport.prev_pass.widgets.layers();
                let controls = layers.flat_map(|(_, controls)| controls.iter());
                let controls = controls.filter(|control| control.visible && control.sense.is_focusable());
                controls.map(|control| control.rect).collect()
            });
            let mut rects = rects.iter().filter(|rect| rect.left() > left && rect.center().y > top);
            let out = rects.find(|rect| !row.contains_rect(**rect));
            assert_eq!(out, None, "{place}: out of {row:?}");
        }
    }
    assert!(areas.len() > 5, "{place}: recorded {} frames", areas.len());
    if matches!(run, Run::Solve | Run::Race) {
        assert!(ended, "{place}: the run never ended");
    }
    if matches!(run, Run::Solve) && app.style.layout == Layout::Desktop {
        // The hint, the slider's name and then the slider give way, but no button does.
        let texts = window.texts(&mut app);
        for name in [text::back(), text::step(), text::reset()] {
            let shown = texts
                .iter()
                .any(|(own, rect, whole)| own == name && *whole && rect.top() > areas[0].bottom());
            assert!(shown, "{place}: no {name}");
        }
    }
    app.abort_recording();
    areas
}

#[test]
fn a_recording_never_moves_or_resizes_the_canvas() {
    std::thread::scope(|scope| {
        for (language, _) in text::languages() {
            for run in [Run::Build, Run::Solve, Run::Race, Run::Snake, Run::Mouse] {
                scope.spawn(move || {
                    let wide = (700..=1400).step_by(50).map(|width| (width as f32, 800.0));
                    let wide = wide.flat_map(|(width, height)| [(width, height, false), (width, height, true)]);
                    let phones = [(844.0, 390.0, true), (568.0, 320.0, true), (390.0, 844.0, true)];
                    for size in wide.chain(phones) {
                        for lead_in in [0.0, 3.0] {
                            let areas = recorded(run, size, language, lead_in);
                            let moved = areas.iter().find(|area| **area != areas[0]);
                            assert_eq!(moved, None, "{run:?}, {size:?}, {language}: was {:?}", areas[0]);
                        }
                    }
                });
            }
        }
    });
}

#[test]
fn a_second_recording_keeps_the_canvas_it_was_started_from() {
    let mut moved = vec![];
    for (width, touch) in (700..=1400)
        .step_by(50)
        .flat_map(|width| [(width as f32, false), (width as f32, true)])
    {
        let mut window = if touch {
            Window_::touched(width, 800.0)
        } else {
            Window_::sized(width, 800.0)
        };
        let mut app = solved(UnitShape::Square);
        go(&mut app, Tab::Solve);
        app.forms.speed = 400.0;
        app.watch_solve();
        window.settle(&mut app, 60);
        assert!(!app.session.as_ref().unwrap().is_running());
        app.recorder.on = true;
        app.recorder.settings.lead_in = 0.0;
        window.settle(&mut app, 5);
        let before = app.snapshot.area;
        let texts = window.texts(&mut app);
        let watch = texts
            .iter()
            .filter(|(name, ..)| name == text::watch())
            .max_by(|a, b| a.1.top().total_cmp(&b.1.top()));
        window.click(&mut app, watch.unwrap().1.center(), egui::Modifiers::NONE);
        window.settle(&mut app, 1);
        assert!(app.recorder.is_recording(), "{width}, touch {touch}");
        for _ in 0..20 {
            if app.snapshot.area != before {
                moved.push(format!("{width}, touch {touch}: {before:?} became {:?}", app.snapshot.area));
                break;
            }
            window.settle(&mut app, 1);
        }
        app.abort_recording();
    }
    assert!(moved.is_empty(), "{}", moved.join("\n"));
}
