//! How much of each window the maze gets, and that no control is cut off, on every tab and in every language.

use super::mouse_text::MAP;
use super::*;
use crate::gui::{Layout, text};

/// What is open beside or over the maze.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Open {
    Nothing,
    View,
    Settings,
}

/// Each window looked at: its width and height, what is open, and the least share of it the maze may have.
/// The shares are the ones the layout gives, rounded down; raise them with a change that gives the maze more.
const WINDOWS: [(f32, f32, Open, f32); 10] = [
    (1440.0, 900.0, Open::Nothing, 0.728),
    (1440.0, 900.0, Open::View, 0.585),
    (1200.0, 800.0, Open::Nothing, 0.687),
    (1200.0, 800.0, Open::View, 0.519),
    (1024.0, 768.0, Open::Nothing, 0.656),
    (768.0, 1024.0, Open::Nothing, 0.607),
    (844.0, 390.0, Open::Nothing, 0.485),
    (390.0, 844.0, Open::Nothing, 0.714),
    (390.0, 844.0, Open::Settings, 0.285),
    (360.0, 640.0, Open::Nothing, 0.623),
];

/// How much less of the window the maze may have where [`widened`].
const WIDENED: f32 = 0.035;

/// Whether the settings beside the maze may be wider than usual: outside English a long row on Snake pushes
/// them out, and they stay so on Mouse after it.
fn widened(app: &App) -> bool {
    let beside = app.style.layout != Layout::Portrait;
    beside && text::language() != text::ENGLISH && matches!(app.tab, Tab::Snake | Tab::Mouse)
}

/// The control known to be cut off in a window this wide: Erase at the end of the tool row, and Play at the end
/// of the drawer's buttons on a phone on its side.
fn known_cut(width: f32, tab: Tab) -> Option<&'static str> {
    match tab {
        Tab::Build if width == 768.0 && text::language() == text::ENGLISH => Some(text::tool_erase()),
        Tab::Solve if width == 844.0 => Some(text::play()),
        _ => None,
    }
}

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
        let least = if widened(app) { least - WIDENED } else { least };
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
        if let Some(known) = known_cut(window.size.x, app.tab) {
            match cut.iter().position(|name| name == known) {
                Some(at) => drop(cut.remove(at)),
                None => return vec![format!("{known} is whole now: take it out of `known_cut`")],
            }
        }
        cut.into_iter().map(|name| format!("{name} is cut off")).collect()
    });
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
