//! How much of each window the maze gets, and that no control is cut off, on every tab and in every language.

use super::mouse_text::MAP;
use super::*;
use crate::gui::{PlayMsg, text};

/// What is open beside or over the maze.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Open {
    Nothing,
    View,
    Settings,
}

/// Each window looked at: its width and height, what is open, and the least share of it the maze may have.
/// The shares are the ones the layout gives, rounded down; raise them with a change that gives the maze more.
const WINDOWS: [(f32, f32, Open, f32); 12] = [
    (1440.0, 900.0, Open::Nothing, 0.73),
    (1440.0, 900.0, Open::View, 0.586),
    (1200.0, 800.0, Open::Nothing, 0.69),
    (1200.0, 800.0, Open::View, 0.52),
    (1024.0, 768.0, Open::Nothing, 0.658),
    (768.0, 1024.0, Open::Nothing, 0.607),
    (700.0, 1000.0, Open::Nothing, 0.581),
    (700.0, 1000.0, Open::View, 0.274),
    (844.0, 390.0, Open::Nothing, 0.485),
    (390.0, 844.0, Open::Nothing, 0.714),
    (390.0, 844.0, Open::Settings, 0.285),
    (360.0, 640.0, Open::Nothing, 0.623),
];

/// Runs `check` on every window, language and tab, and gathers what it finds wrong. It is given the least share
/// too. The windows are looked at side by side, each in a thread, which has a language of its own.
fn everywhere(check: fn(&mut Window_, &mut App, f32) -> Vec<String>) -> Vec<String> {
    let look_at = move |(width, height, open, least): (f32, f32, Open, f32)| {
        let mut wrong = vec![];
        for (language, _) in text::languages() {
            let mut window = Window_::sized(width, height);
            crate::gui::set_fonts(&window.ctx);
            window.ctx.enable_accesskit();
            let mut app = app();
            assert!(text::set_language(language));
            app.show("map.txt".into(), crate::file::parse_maze(MAP).unwrap());
            app.style.view_open = open == Open::View;
            app.style.folded = open != Open::Settings;
            for (tab, name) in
                [(Tab::Build, "Build"), (Tab::Solve, "Solve"), (Tab::Snake, "Snake"), (Tab::Mouse, "Mouse")]
            {
                go(&mut app, tab);
                window.settle(&mut app, 4);
                let found = check(&mut window, &mut app, least);
                let place = format!("{width} x {height}, {open:?} open, {language}, {name}");
                wrong.extend(found.into_iter().map(|found| format!("{place}: {found}")));
            }
        }
        wrong
    };
    std::thread::scope(|scope| {
        let windows = WINDOWS.map(|window| scope.spawn(move || look_at(window)));
        windows.into_iter().flat_map(|window| window.join().unwrap()).collect()
    })
}

/// The share of the window where the maze is in sight: the canvas, less the settings open over it.
fn share(window: &Window_, app: &App) -> f32 {
    let mut maze = app.snapshot.area;
    assert!(maze.is_positive() && !app.mouse_waits(), "no maze is shown");
    if !app.style.folded {
        let sheet = egui::Id::unique("sheet settings");
        let sheet = window
            .ctx
            .memory(|memory| memory.area_rect(sheet))
            .expect("the settings are open");
        maze.max.y = sheet.top();
    }
    maze.area() / (window.size.x * window.size.y)
}

/// The controls of the window that are cut off, by the names a screen reader has for them.
fn cut_off(window: &mut Window_, app: &mut App) -> Vec<String> {
    let nodes = window.spoken(app).nodes;
    let (maze, bottom) = (app.snapshot.area, window.size.y);
    let cut = |layer: egui::LayerId, control: &egui::WidgetRect| {
        let (whole, seen) = (control.rect, control.interact_rect);
        let sideways = whole.left() < seen.left() - 0.5 || whole.right() > seen.right() + 0.5;
        let lengthways = whole.top() < seen.top() - 0.5 || whole.bottom() > seen.bottom() + 0.5;
        // Settings longer than their panel scroll, with the bottom bar or the buttons still under them. What
        // the window's own edge cuts off on that side is one of those buttons.
        let scrolls = layer.order != egui::Order::Background
            || whole.left() >= maze.right()
            || (whole.right() <= maze.left() && seen.bottom() < bottom - 8.0);
        sideways || (lengthways && !scrolls)
    };
    window.ctx.viewport(|viewport| {
        let layers = viewport.prev_pass.widgets.layers();
        layers
            .flat_map(|(layer, controls)| controls.iter().map(move |control| (*layer, control)))
            .filter(|(layer, control)| control.visible && control.sense.is_focusable() && cut(*layer, control))
            .map(|(_, control)| {
                let node = nodes.iter().find(|(id, _)| *id == control.id.accesskit_id());
                let name = node.and_then(|(_, node)| node.label());
                name.map_or_else(|| format!("a control at {:?}", control.rect), str::to_owned)
            })
            .collect()
    })
}

#[test]
fn the_maze_keeps_its_share_of_every_window() {
    let wrong = everywhere(|window, app, least| {
        let share = share(window, app);
        if share >= least {
            return vec![];
        }
        vec![format!("the maze has {share:.4} of the window, less than {least:.3}")]
    });
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn no_control_is_cut_off_in_any_window() {
    let wrong = everywhere(|window, app, _| {
        let mut cut = cut_off(window, app);
        if app.tab == Tab::Solve {
            // Playing has buttons of its own.
            app.play_update(PlayMsg::Start(window.time));
            window.settle(app, 2);
            assert!(app.game.is_some());
            cut.extend(cut_off(window, app));
            app.play_update(PlayMsg::Stop);
        }
        cut.into_iter().map(|name| format!("{name} is cut off")).collect()
    });
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn controls_beside_a_wide_maze_are_tall_enough_to_hit() {
    use egui::accesskit::Role;
    let wrong = everywhere(|window, app, _| {
        if app.style.layout.compact() {
            return vec![];
        }
        let nodes = window.spoken(app).nodes;
        nodes
            .iter()
            .filter(|(_, node)| {
                matches!(node.role(), Role::Button | Role::CheckBox | Role::ComboBox | Role::Slider | Role::SpinButton)
            })
            .filter_map(|(_, node)| {
                let height = node.bounds()?.height();
                (height < 23.9).then(|| format!("{:?} is {height} tall", node.label().unwrap_or("a control")))
            })
            .collect()
    });
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn drawing_tools_fold_only_where_the_row_lacks_room() {
    for (language, _) in text::languages() {
        for (width, view, folds) in
            [(700.0, true, None), (768.0, false, None), (840.0, false, None), (1200.0, true, Some(false))]
        {
            let mut window = Window_::sized(width, 900.0);
            crate::gui::set_fonts(&window.ctx);
            window.ctx.enable_accesskit();
            let mut app = app();
            assert!(text::set_language(language));
            app.style.view_open = view;
            window.settle(&mut app, 4);
            assert_eq!(cut_off(&mut window, &mut app), Vec::<String>::new(), "{language}, {width} wide");
            let names = window.spoken(&mut app).nodes;
            let has = |name: &str| names.iter().any(|(_, node)| node.label() == Some(name));
            // Erase is in the row, or behind the button that lists the rest.
            let folded = has(text::other_tools());
            assert!(folded != has(text::tool_erase()), "{language}, {width} wide");
            assert!(folds.is_none_or(|folds| folds == folded), "{language}, {width} wide");
        }
    }
}
