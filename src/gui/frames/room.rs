//! How much of each window the maze gets, and that no control is cut off, on every tab and in every language.

use super::mouse_text::MAP;
use super::*;
use crate::gui::{PlayMsg, text};

/// What is open beside or over the maze.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Open {
    Nothing,
    /// The tab's settings.
    Settings,
    View,
    /// Both, side by side.
    Both,
    /// Not even the bars but one.
    Focus,
}

/// What moves the pointer.
#[derive(Debug, Clone, Copy, PartialEq)]
enum By {
    Mouse,
    Touch,
}

/// Each window looked at: its width and height, what moves the pointer, what is open, and the least share of it the
/// maze may have. The shares are the ones the layout gives, rounded down; raise them with a change that gives the
/// maze more.
type Shown = (f32, f32, By, Open, f32);
const WINDOWS: [Shown; 34] = [
    (1920.0, 1080.0, By::Mouse, Open::Both, 0.704),
    (1600.0, 900.0, By::Mouse, Open::Both, 0.649),
    (1600.0, 900.0, By::Mouse, Open::Nothing, 0.911),
    (1440.0, 900.0, By::Mouse, Open::Settings, 0.771),
    (1440.0, 900.0, By::Mouse, Open::View, 0.771),
    (1200.0, 800.0, By::Mouse, Open::Settings, 0.734),
    (1200.0, 800.0, By::Mouse, Open::View, 0.734),
    (1200.0, 800.0, By::Mouse, Open::Nothing, 0.899),
    (1024.0, 768.0, By::Mouse, Open::Settings, 0.703),
    (1024.0, 768.0, By::Touch, Open::Settings, 0.691),
    (1024.0, 768.0, By::Touch, Open::View, 0.689),
    (1024.0, 768.0, By::Touch, Open::Nothing, 0.88),
    (768.0, 1024.0, By::Mouse, Open::Settings, 0.497),
    (768.0, 1024.0, By::Touch, Open::Settings, 0.488),
    (768.0, 1024.0, By::Touch, Open::Nothing, 0.888),
    (700.0, 1000.0, By::Mouse, Open::View, 0.496),
    (700.0, 1000.0, By::Mouse, Open::Nothing, 0.903),
    (600.0, 900.0, By::Mouse, Open::Nothing, 0.893),
    (1200.0, 450.0, By::Mouse, Open::Nothing, 0.822),
    (844.0, 390.0, By::Touch, Open::Nothing, 0.764),
    (844.0, 390.0, By::Touch, Open::Settings, 0.508),
    (844.0, 390.0, By::Touch, Open::View, 0.508),
    (568.0, 320.0, By::Touch, Open::Nothing, 0.712),
    (568.0, 320.0, By::Touch, Open::Settings, 0.358),
    (390.0, 844.0, By::Touch, Open::Nothing, 0.812),
    (390.0, 844.0, By::Touch, Open::Settings, 0.446),
    (360.0, 640.0, By::Touch, Open::Nothing, 0.753),
    (1440.0, 900.0, By::Mouse, Open::Focus, 0.955),
    (1200.0, 800.0, By::Mouse, Open::Focus, 0.95),
    (1024.0, 768.0, By::Touch, Open::Focus, 0.94),
    (768.0, 1024.0, By::Touch, Open::Focus, 0.933),
    (844.0, 390.0, By::Touch, Open::Focus, 0.882),
    (390.0, 844.0, By::Touch, Open::Focus, 0.919),
    (360.0, 640.0, By::Touch, Open::Focus, 0.893),
];

/// Runs `check` on every window, language and tab, and gathers what it finds wrong. It is given the least share
/// too. The windows are looked at side by side, each in a thread, which has a language of its own.
fn everywhere(check: fn(&mut Window_, &mut App, f32) -> Vec<String>) -> Vec<String> {
    let look_at = move |(width, height, by, open, least): Shown| {
        let mut wrong = vec![];
        for (language, _) in text::languages() {
            let mut window = match by {
                By::Mouse => Window_::sized(width, height),
                By::Touch => Window_::touched(width, height),
            };
            crate::gui::set_fonts(&window.ctx);
            window.ctx.enable_accesskit();
            let mut app = app();
            assert!(text::set_language(language));
            app.show("map.txt".into(), crate::file::parse_maze(MAP).unwrap());
            for (tab, name) in
                [(Tab::Build, "Build"), (Tab::Solve, "Solve"), (Tab::Snake, "Snake"), (Tab::Mouse, "Mouse")]
            {
                go(&mut app, tab);
                window.settle(&mut app, 1);
                match open {
                    Open::Nothing | Open::Focus => (app.style.folded, app.style.panel_open) = (true, false),
                    Open::Settings | Open::Both => app.open_page(Page::Tab),
                    Open::View => app.open_page(Page::View),
                }
                app.style.view_open = open == Open::Both;
                app.style.focus = open == Open::Focus;
                // Long enough for a panel to have slid open or shut.
                window.settle(&mut app, 6);
                let found = check(&mut window, &mut app, least);
                let place = format!("{width} x {height}, {by:?}, {open:?} open, {language}, {name}");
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
    if app.style.layout.compact() && app.page_shown().is_some() {
        let sheet = egui::Id::unique("sheet settings");
        let sheet = window
            .ctx
            .memory(|memory| memory.area_rect(sheet))
            .expect("the settings are open");
        match app.style.layout {
            Layout::Low => maze.min.x = sheet.right(),
            _ => maze.max.y = sheet.top(),
        }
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
        // Settings longer than their panel scroll, with the bottom bar still under them. What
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
        // The recorder adds a chip, or a page to an upright window's settings.
        app.recorder.on = true;
        window.settle(app, 2);
        cut.extend(cut_off(window, app));
        app.recorder.on = false;
        if app.tab == Tab::Solve {
            // Playing has buttons of its own.
            app.play_update(PlayMsg::Start(window.time));
            // The settings slide away for it.
            window.wait(app, 1.0);
            assert!(app.game.is_some());
            cut.extend(cut_off(window, app));
            app.play_update(PlayMsg::Stop);
        }
        cut.into_iter().map(|name| format!("{name} is cut off")).collect()
    });
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The controls on screen that are too small for what moves the pointer.
fn too_small(window: &mut Window_, app: &mut App) -> Vec<String> {
    use egui::accesskit::Role;
    let nodes = window.spoken(app).nodes;
    let controls = window.ctx.viewport(|viewport| {
        let layers = viewport.prev_pass.widgets.layers();
        let controls = layers.flat_map(|(_, controls)| controls.iter());
        let controls = controls.filter(|control| control.visible && control.sense.is_focusable());
        controls
            .map(|control| (control.id.accesskit_id(), control.rect.size()))
            .collect::<Vec<_>>()
    });
    let touch = app.style.touch;
    controls
        .into_iter()
        .filter_map(|(id, size)| {
            let (_, node) = nodes.iter().find(|(node, _)| *node == id)?;
            // The line of text under the maze opens a list for the curious; nothing depends on it.
            if node.label() == Some(text::status_all()) {
                return None;
            }
            let least = match node.role() {
                Role::Button | Role::CheckBox | Role::ComboBox | Role::Slider | Role::SpinButton => {
                    egui::vec2(24.0, if touch { 36.0 } else { 24.0 })
                }
                // A name does what the control beside it does, and a panel's edge only sizes it.
                Role::Label | Role::Splitter => return None,
                _ if touch => egui::vec2(24.0, 24.0),
                _ => return None,
            };
            let small = size.x < least.x - 0.1 || size.y < least.y - 0.1;
            small.then(|| format!("{:?} is {size:?}, less than {least:?}", node.label().unwrap_or("a control")))
        })
        .collect()
}

#[test]
fn every_control_is_large_enough_for_what_moves_the_pointer() {
    let wrong = everywhere(|window, app, _| {
        let mut small = too_small(window, app);
        // Changed settings add links and rows, and the recorder settings of its own.
        app.style.folded = false;
        (app.forms.create.braid, app.forms.create.terrain) = (30, 10);
        app.forms.compare.push(app.forms.solve.contender());
        window.settle(app, 3);
        small.extend(too_small(window, app));
        app.recorder.on = true;
        window.settle(app, 3);
        small.extend(too_small(window, app));
        app.recorder.on = false;
        if app.tab == Tab::Solve {
            app.play_update(PlayMsg::Start(window.time));
            app.style.folded = false;
            window.settle(app, 3);
            small.extend(too_small(window, app));
            app.play_update(PlayMsg::Stop);
        }
        small
    });
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
