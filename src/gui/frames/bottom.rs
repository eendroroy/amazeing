//! The bottom bar: one line, or an upright window's rows, that fit at every width whatever goes on, and the list its
//! status opens.

use super::access::focused;
use super::bars::{Control, controls, overlap};
use super::mouse_text::MAP;
use super::*;
use crate::gui::mouse::MouseMsg;
use crate::gui::pages::Page;
use crate::gui::recorder::Phase;
use crate::gui::snake::SnakeMsg;
use crate::gui::{Layout, PlayMsg, text};

/// What goes on while the bar is looked at.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum State {
    Idle,
    /// The recorder is on, waiting for a run.
    Armed,
    Running,
    /// The run is over and its result shows.
    Done,
    Racing,
    Playing,
    /// A recording holds the run back.
    LeadIn,
    Recording,
}

const STATES: [State; 8] = [
    State::Idle,
    State::Armed,
    State::Running,
    State::Done,
    State::Racing,
    State::Playing,
    State::LeadIn,
    State::Recording,
];

/// A window with the app's own fonts, which tells screen readers what it shows. Its size is a width, a height and
/// whether fingers touch it.
pub(super) fn opened(size: (f32, f32, bool)) -> Window_ {
    let window = if size.2 {
        Window_::touched(size.0, size.1)
    } else {
        Window_::sized(size.0, size.1)
    };
    crate::gui::set_fonts(&window.ctx);
    window.ctx.enable_accesskit();
    window
}

/// Puts a new app in this state on `tab`, in a new window.
fn staged(tab: Tab, state: State, size: (f32, f32, bool), language: &str) -> (Window_, App) {
    let mut window = opened(size);
    let app = stage(&mut window, tab, state, language);
    (window, app)
}

/// Puts a new app in this state on `tab`.
pub(super) fn stage(window: &mut Window_, tab: Tab, state: State, language: &str) -> App {
    let mut app = solved(UnitShape::Triangle);
    assert!(text::set_language(language));
    if tab == Tab::Mouse {
        app.show("rooms.txt".into(), crate::file::parse_maze(MAP).unwrap());
    }
    go(&mut app, tab);
    if state == State::Racing {
        app.forms.compare = vec![SolverKind::Bfs.into(), SolverKind::AStar.into()];
    }
    let records = matches!(state, State::LeadIn | State::Recording);
    app.recorder.on = records || state == State::Armed;
    app.recorder.settings.lead_in = if state == State::LeadIn { 3.0 } else { 0.0 };
    // Slow enough to be still going when looked at.
    app.forms.speed = if state == State::Done { 20_000.0 } else { 20.0 };
    window.wait(&mut app, 10.0);
    match state {
        State::Idle | State::Armed => {}
        State::Playing => app.play_update(PlayMsg::Start(window.time)),
        _ => match tab {
            Tab::Build => app.generate_maze(true),
            Tab::Solve => app.watch_solve(),
            Tab::Snake => app.snake_update(SnakeMsg::Start),
            Tab::Mouse => app.mouse_update(MouseMsg::Start),
        },
    }
    window.settle(&mut app, 3);
    let place = format!("{tab:?}, {state:?}, {:?}, {language}", window.size);
    match state {
        State::Racing => assert!(app.race.as_ref().is_some_and(|race| race.is_running()), "{place}"),
        State::Playing => assert!(app.game.is_some(), "{place}"),
        State::Done => {
            window.settle(&mut app, 40);
            assert!(!app.run_going() && app.session().view.report.is_some(), "{place}");
        }
        State::Running => assert!(app.run_going(), "{place}"),
        State::LeadIn => assert!(matches!(app.recorder.phase(), Phase::LeadIn(_)), "{place}"),
        State::Recording => assert_eq!(app.recorder.phase(), Phase::Recording, "{place}"),
        State::Idle | State::Armed => assert!(!app.run_going(), "{place}"),
    }
    app
}

/// The bar's controls, the status among them, from left to right.
fn bar(window: &mut Window_, app: &mut App) -> Vec<Control> {
    let update = window.spoken(app);
    controls(&window.ctx, &update, app.snapshot.area.bottom()..)
}

fn at(controls: &[Control], name: &str) -> egui::Rect {
    let control = controls.iter().find(|(_, own)| own == name);
    control.unwrap_or_else(|| panic!("no {name} in {controls:?}")).0
}

/// The middle of each of the bar's rows, below its top.
fn rows(size: (f32, f32, bool), height: f32, (upright, focus): (bool, bool), place: &str) -> Vec<f32> {
    if !upright {
        assert_eq!(height, if size.2 { 46.0 } else { 40.0 }, "{place}");
        return vec![height / 2.0];
    }
    // A line, the status, the tabs and the buttons, the last two in one row where all of them fit. Focus has no tabs.
    let row = if size.2 { 42.0 } else { 30.0 };
    let one = height < 24.0 + 2.0 * row;
    assert!(if focus { one } else { size.0 >= 600.0 || !one }, "{place}");
    let first = 25.0 + row / 2.0;
    let rows = if one { vec![13.0, first] } else { vec![13.0, first, first + row + 2.0] };
    assert_eq!(height, 24.0 + (rows.len() - 1) as f32 * (row + 2.0), "{place}");
    rows
}

/// Where an upright window's bar has the settings and the recorder: at the ends of its last row, with the tabs beside or
/// above them. In Focus, where any bar has the recorder and the way out: at its right end, with neither tabs nor
/// settings.
fn ends(
    bar: &[Control],
    size: (f32, f32, bool),
    (top, rows): (f32, usize),
    focus: bool,
    place: &str,
) -> [egui::Rect; 2] {
    if focus {
        let [record, leave] = [text::record(), text::focus_leave()].map(|name| at(bar, name));
        assert!(record.right() < leave.left() && leave.right() >= size.0 - 8.5, "{place}: {record:?}, {leave:?}");
        let gone = [text::settings(), Tab::Build.name()];
        assert!(!bar.iter().any(|(_, own)| gone.contains(&own.as_str())), "{place}: {bar:?}");
        return [record, leave];
    }
    let [settings, record] = [text::settings(), text::record()].map(|name| at(bar, name));
    assert!(settings.top() > top + 24.0 && record.right() >= size.0 - 8.5, "{place}: {settings:?}, {record:?}");
    for tab in Tab::ALL {
        // Solve is also the name of a main button.
        let tabs = bar.iter().filter(|(_, own)| own == tab.name());
        let beside = |rect: egui::Rect| rows == 2 && rect.right() < settings.left();
        let above = |rect: egui::Rect| rows == 3 && rect.bottom() < settings.top();
        let placed = tabs.filter(|(rect, _)| beside(*rect) || above(*rect)).count();
        assert_eq!(placed, 1, "{place}: {}", tab.name());
    }
    [settings, record]
}

/// Looks at the bar on every tab in every state, in `focus` or not, and that it leaves the canvas alone.
fn look_at(size: (f32, f32, bool), language: &str, focus: bool) {
    let mut kept = None;
    let mut ends_kept = None;
    let mut window = opened(size);
    for (tab, state) in Tab::ALL.into_iter().flat_map(|tab| STATES.map(|state| (tab, state))) {
        if tab != Tab::Solve && matches!(state, State::Done | State::Racing | State::Playing) {
            continue;
        }
        let mut app = stage(&mut window, tab, state, language);
        app.style.focus = focus;
        window.settle(&mut app, 2);
        let place = format!("{size:?}, {language}, {}, {state:?}, focus {focus}", tab.name());
        let canvas = app.snapshot.area;
        // A race draws in the same place, and Mouse has a maze of its own.
        assert_eq!(*kept.get_or_insert(canvas), canvas, "{place}");
        let height = size.1 - canvas.bottom();
        let upright = app.style.layout == Layout::Portrait;
        let rows = rows(size, height, (upright, focus), &place);

        let update = window.spoken(&mut app);
        let bar = controls(&window.ctx, &update, canvas.bottom()..);
        for (rect, name) in &bar {
            assert!(!name.is_empty(), "{place}: a control at {rect:?} has no name");
            let inside = rect.left() >= 7.5 && rect.right() <= size.0 - 7.5;
            assert!(inside && rect.top() >= canvas.bottom() && rect.bottom() <= size.1, "{place}: {name} at {rect:?}");
            let in_row = |middle: &f32| (rect.center().y - (canvas.bottom() + middle)).abs() < 0.6;
            assert!(rows.iter().any(in_row), "{place}: {name} at {rect:?}");
        }
        assert_eq!(overlap(&bar), None, "{place}");
        if upright || focus {
            let fixed = ends(&bar, size, (canvas.bottom(), rows.len()), focus, &place);
            assert_eq!(*ends_kept.get_or_insert(fixed), fixed, "{place}");
        }

        // What a run needs is there while it runs, and what starts one before it does. Both show from 840 wide, or
        // 884 in Focus, and an upright window that records has room for Pause alone.
        let going = app.run_going();
        let shows = |name: &str| bar.iter().any(|(_, own)| own == name);
        let both = !upright && size.0 >= if focus { 884.0 } else { 840.0 };
        let recording = matches!(state, State::Recording | State::LeadIn);
        assert!(!going || shows(text::pause()) || shows(text::resume()), "{place}: no Pause");
        if recording {
            assert!(shows(text::recording_stop()) && shows(text::recording_abort()), "{place}");
        }
        if (going && !(upright && recording)) || both {
            assert!(shows(text::pause()) || shows(text::resume()), "{place}: no Pause");
            assert!(shows(text::reset()), "{place}: no Reset");
            assert!(shows(text::back()) && shows(text::step()) || state == State::Racing, "{place}: no steps");
            let speeds: Vec<f32> = bar
                .iter()
                .filter(|(_, own)| own == text::speed_hint())
                .map(|(rect, _)| rect.width())
                .collect();
            assert!(recording || !speeds.is_empty(), "{place}: no speed");
            // With room to spare, the slider is at its longest, with its value.
            assert!(size.0 < 1100.0 || (speeds.len() == 2 && speeds[0] >= 100.0), "{place}: {speeds:?}");
        }
        if !going || both {
            let starts = match (tab, state) {
                (_, State::Playing) => text::play_hint(),
                (Tab::Build, _) => text::generate(),
                (Tab::Solve, _) => text::solve(),
                (Tab::Snake | Tab::Mouse, _) => text::snake_start(),
            };
            assert!(shows(starts) && shows(text::reset()), "{place}: no {starts}");
        }

        // The status has room for the size at least, and nothing written in the bar runs into anything else.
        let status = window.ctx.read_response(egui::Id::unique("status")).unwrap().rect;
        assert!(status.width() >= 100.0, "{place}: the status is at {status:?}");
        let mut texts = window.clipped_texts(&mut app);
        // What the settings beside the canvas scroll under the bar is clipped above it.
        texts.retain(|(_, rect, clip)| rect.intersect(*clip).center().y > canvas.bottom() && rect.intersects(*clip));
        texts.sort_by(|a, b| a.1.left().total_cmp(&b.1.left()));
        for (text, rect, clip) in &texts {
            let whole = clip.expand(0.5).contains_rect(*rect);
            assert!(whole && rect.left() >= 7.5 && rect.right() <= size.0 - 7.5, "{place}: '{text}' at {rect:?}");
            let crosses = rect.left() < status.right() && rect.right() > status.left();
            let crosses = crosses && (!upright || rect.center().y < status.bottom());
            assert!(!crosses || status.expand(0.5).contains_rect(*rect), "{place}: '{text}' leaves the status");
        }
        for (at, first) in texts.iter().enumerate() {
            let runs_into =
                |other: &&(String, egui::Rect, egui::Rect)| first.1.shrink(0.5).intersects(other.1.shrink(0.5));
            assert_eq!(texts[at + 1..].iter().find(runs_into), None, "{place}: {first:?}");
        }
        if app.recorder.is_recording() {
            app.abort_recording();
        }
    }
}

/// Looks at the bar in windows from `first` to `last` points wide, each language at widths of its own besides both, side
/// by side.
fn look_through(first: usize, last: usize, height: f32, touch: bool) {
    std::thread::scope(|scope| {
        for (nth, (language, _)) in text::languages().into_iter().enumerate() {
            for part in 0..2 {
                let widths = (first + 18 * nth..=last).step_by(72).chain([last, first]);
                let widths = widths.skip(part).step_by(2);
                scope.spawn(move || widths.for_each(|width| look_at((width as f32, height, touch), language, false)));
            }
        }
    });
}

#[test]
fn the_bottom_bar_is_one_line_with_a_mouse_whatever_goes_on() {
    look_through(840, 1540, 800.0, false);
}

#[test]
fn the_bottom_bar_is_one_line_for_fingers_whatever_goes_on() {
    look_through(840, 1540, 800.0, true);
}

#[test]
fn the_bottom_bar_is_one_line_on_a_phone_on_its_side_whatever_goes_on() {
    look_through(568, 988, 320.0, true);
}

#[test]
fn an_upright_windows_bar_keeps_its_rows_for_fingers_whatever_goes_on() {
    look_through(360, 839, 900.0, true);
}

#[test]
fn an_upright_windows_bar_keeps_its_rows_with_a_mouse_whatever_goes_on() {
    look_through(360, 839, 900.0, false);
}

#[test]
fn the_bar_of_focus_fits_every_window_whatever_goes_on() {
    let windows = [
        (840..=1540, 800.0, false),
        (840..=1540, 800.0, true),
        (568..=988, 320.0, true),
        (360..=839, 900.0, true),
        (360..=839, 900.0, false),
    ];
    std::thread::scope(|scope| {
        for (nth, (language, _)) in text::languages().into_iter().enumerate() {
            for (widths, height, touch) in windows.clone() {
                let widths = (widths.start() + 36 * nth..=*widths.end())
                    .step_by(144)
                    .chain([*widths.start()]);
                scope.spawn(move || widths.for_each(|width| look_at((width as f32, height, touch), language, true)));
            }
        }
    });
}

/// An app with a solved route and all there is to say about it, the messages gone.
fn told(size: (f32, f32, bool)) -> (Window_, App) {
    let (mut window, mut app) = staged(Tab::Solve, State::Done, size, "English");
    app.forms.speed = 20.0;
    window.wait(&mut app, 20.0);
    (window, app)
}

/// Whether the list is open, and the texts over the canvas: its names and values.
fn listed(window: &mut Window_, app: &mut App) -> Vec<String> {
    let bottom = window.ctx.read_response(egui::Id::unique("status")).unwrap().rect.top();
    let open = crate::gui::status::list_open(&window.ctx);
    let popup = window.ctx.memory(|memory| {
        let layer = memory.layer_ids().filter(|layer| layer.order == egui::Order::Foreground);
        layer
            .filter_map(|layer| memory.area_rect(layer.id))
            .find(|rect| rect.bottom() <= bottom)
    });
    let Some(popup) = popup.filter(|_| open) else { return vec![] };
    let window_rect = egui::Rect::from_min_size(egui::Pos2::ZERO, window.size);
    assert!(window_rect.contains_rect(popup), "the list is at {popup:?}");
    let texts = window.texts(app);
    let texts = texts
        .into_iter()
        .filter(|(_, rect, whole)| *whole && popup.contains_rect(*rect));
    texts.map(|(text, ..)| text).collect()
}

#[test]
fn the_status_lists_every_piece_by_mouse_touch_and_keyboard() {
    for size in [
        (1200.0, 800.0, false),
        (840.0, 800.0, false),
        (1024.0, 768.0, true),
        (568.0, 320.0, true),
        (390.0, 844.0, true),
    ] {
        let (mut window, mut app) = told(size);
        let place = format!("{size:?}");
        assert!(listed(&mut window, &mut app).is_empty(), "{place}: closed at first");
        let status = window.ctx.read_response(egui::Id::unique("status")).unwrap().rect;
        let none = egui::Modifiers::NONE;
        window.click(&mut app, status.center(), none);
        window.settle(&mut app, 3);
        let list = listed(&mut window, &mut app);
        let maze = app.session().canvas.maze();
        let grid = format!("Triangle {} x {}", maze.rows(), maze.cols());
        let named = [
            "size",
            "seed",
            "difficulty",
            "dead ends",
            "loops",
            "step",
            "watched",
            "route",
            "visited",
            "time",
            "zoom",
        ];
        for wanted in named.into_iter().chain([grid.as_str(), "7"]) {
            assert!(list.iter().any(|text| text == wanted), "{place}: no {wanted} in {list:?}");
        }
        assert!(list.iter().any(|text| text.ends_with(" ms")), "{place}: {list:?}");
        // The hint, whole, as a finger cannot hover it.
        let hint = app.hint(size.2);
        assert!(list.iter().any(|text| text == hint), "{place}: no hint in {list:?}");

        // The cell under a mouse joins it, and it grows to show that too.
        if !size.2 {
            let cell = app.session().canvas.node(0, 0).unwrap();
            let on = app.session().canvas.screen_of(app.snapshot.area.min, cell);
            window.frame(&mut app, vec![egui::Event::PointerMoved(on)], none);
            window.settle(&mut app, 3);
            let list = listed(&mut window, &mut app);
            for wanted in ["cell", "kind", "end", "zoom"] {
                assert!(list.iter().any(|text| text == wanted), "{place}: no {wanted} in {list:?}");
            }
        }

        // A second click closes it, and so does one elsewhere.
        window.click(&mut app, status.center(), none);
        window.settle(&mut app, 2);
        assert!(listed(&mut window, &mut app).is_empty(), "{place}: a second click closes it");
        window.click(&mut app, status.center(), none);
        window.settle(&mut app, 2);
        assert!(!listed(&mut window, &mut app).is_empty(), "{place}: open again");
        window.click(&mut app, egui::pos2(size.0 - 20.0, 100.0), none);
        window.settle(&mut app, 2);
        assert!(listed(&mut window, &mut app).is_empty(), "{place}: a click elsewhere closes it");

        // By keyboard: Enter opens it, Esc closes it.
        window.ctx.memory_mut(|memory| memory.request_focus(egui::Id::unique("status")));
        window.settle(&mut app, 1);
        window.press(&mut app, egui::Key::Enter, none);
        window.settle(&mut app, 2);
        assert!(!listed(&mut window, &mut app).is_empty(), "{place}: Enter opens it");
        window.press(&mut app, egui::Key::Escape, none);
        window.settle(&mut app, 2);
        assert!(listed(&mut window, &mut app).is_empty(), "{place}: Esc closes it");
    }
}

#[test]
fn the_count_says_how_many_pieces_the_list_adds_at_every_width() {
    let (mut window, mut app) = told((1600.0, 800.0, false));
    let status = |window: &Window_| window.ctx.read_response(egui::Id::unique("status")).unwrap().rect;
    let at = status(&window).center();
    window.click(&mut app, at, egui::Modifiers::NONE);
    window.settle(&mut app, 2);
    let list = listed(&mut window, &mut app);
    window.press(&mut app, egui::Key::Escape, egui::Modifiers::NONE);
    let hint = app.hint(false);
    // Each piece is a name and a value, and the bar has some without their names.
    let pieces: Vec<String> = list.into_iter().filter(|text| text != hint).collect();
    let pieces: Vec<(&str, &str)> = pieces.chunks(2).map(|pair| (pair[0].as_str(), pair[1].as_str())).collect();
    assert_eq!(pieces.len(), 11, "{pieces:?}");
    let shows = |shown: &[(String, egui::Rect, bool)], (name, value): (&str, &str)| {
        // The zoom follows the window.
        let zoom = name == "zoom" && shown.iter().any(|(text, ..)| text.ends_with('%'));
        let own = if ["size", "time"].contains(&name) { value } else { name };
        zoom || shown.iter().any(|(text, ..)| text == own)
    };
    let mut counts = std::collections::BTreeSet::new();
    for width in (840..=1600).rev().step_by(5) {
        window.size.x = width as f32;
        window.settle(&mut app, 2);
        let (bottom, status) = (app.snapshot.area.bottom(), status(&window));
        let mut shown = window.texts(&mut app);
        shown.retain(|(_, rect, _)| rect.top() > bottom && status.contains(rect.center()));
        shown.sort_by(|a, b| a.1.left().total_cmp(&b.1.left()));
        for pair in shown.windows(2) {
            assert!(pair[0].1.right() <= pair[1].1.left() + 0.5, "{width}: {pair:?}");
        }
        let count = shown
            .iter()
            .find_map(|(text, ..)| text.strip_prefix('+')?.parse::<usize>().ok());
        let here = pieces.iter().filter(|piece| shows(&shown, **piece)).count();
        assert_eq!(here + count.unwrap_or(0), 11, "{width}: {shown:?}");
        counts.insert(count);
    }
    assert!(counts.contains(&None) && counts.len() > 5, "{counts:?}");
}

#[test]
fn escape_closes_the_list_and_leaves_the_game_and_the_food() {
    let (mut window, mut app) = told((1200.0, 800.0, false));
    let none = egui::Modifiers::NONE;
    let status = window.ctx.read_response(egui::Id::unique("status")).unwrap().rect.center();
    app.play_update(PlayMsg::Start(window.time));
    window.click(&mut app, status, none);
    window.settle(&mut app, 2);
    window.press(&mut app, egui::Key::Escape, none);
    window.settle(&mut app, 1);
    assert!(!crate::gui::status::list_open(&window.ctx) && app.game.is_some());
    window.press(&mut app, egui::Key::Escape, none);
    assert!(app.game.is_none(), "the next Esc stops playing");
}

#[test]
fn the_list_follows_a_run_and_a_recording_closes_it_and_keeps_it_shut() {
    let size = (1200.0, 800.0, false);
    let (mut window, mut app) = staged(Tab::Solve, State::Armed, size, "English");
    app.recorder.on = false;
    let none = egui::Modifiers::NONE;
    let status = window.ctx.read_response(egui::Id::unique("status")).unwrap().rect.center();
    app.watch_solve();
    window.settle(&mut app, 3);
    window.click(&mut app, status, none);
    let step = |window: &mut Window_, app: &mut App| {
        window.settle(app, 30);
        let list = listed(window, app);
        let at = list.iter().position(|text| text == "step").expect("the steps are listed");
        list[at + 1].parse::<usize>().unwrap()
    };
    let before = step(&mut window, &mut app);
    let after = step(&mut window, &mut app);
    assert!(after > before && app.run_going(), "{before} then {after}");

    // The next run is recorded, started by a key while the list is open.
    app.session_mut().stop();
    app.recorder.on = true;
    app.recorder.settings.lead_in = 0.0;
    window.settle(&mut app, 2);
    assert!(crate::gui::status::list_open(&window.ctx));
    window.press(&mut app, egui::Key::Space, none);
    assert!(app.recorder.is_recording());
    let shut = |window: &mut Window_, app: &mut App| {
        window.settle(app, 1);
        listed(window, app).is_empty()
    };
    assert!(shut(&mut window, &mut app), "it would land in the video");
    window.click(&mut app, status, none);
    assert!(shut(&mut window, &mut app), "nor does a click open it");
    let off = window.ctx.read_response(egui::Id::unique("status")).unwrap();
    assert!(!off.sense.is_focusable(), "nor does the Tab key stop at it");
    app.abort_recording();
    window.settle(&mut app, 2);
    window.click(&mut app, status, none);
    window.settle(&mut app, 2);
    assert!(!listed(&mut window, &mut app).is_empty(), "until the recording ends");
}

#[test]
fn a_picture_of_the_view_leaves_the_open_list_out() {
    let (mut window, mut app) = told((1200.0, 800.0, false));
    let status = window.ctx.read_response(egui::Id::unique("status")).unwrap().rect.center();
    window.click(&mut app, status, egui::Modifiers::NONE);
    window.settle(&mut app, 2);
    assert!(crate::gui::status::list_open(&window.ctx));
    app.save_image(&window.ctx);
    assert!(listed(&mut window, &mut app).is_empty());
}

/// What the status shows, as one line.
fn status(window: &mut Window_, app: &mut App) -> String {
    let texts = window.texts(app);
    let place = window.ctx.read_response(egui::Id::unique("status")).unwrap().rect;
    let mut texts: Vec<_> = texts.iter().filter(|(_, rect, _)| place.contains(rect.center())).collect();
    texts.sort_by(|a, b| a.1.left().total_cmp(&b.1.left()));
    texts.iter().map(|(text, ..)| text.as_str()).collect::<Vec<_>>().join(" ")
}

#[test]
fn the_status_says_errors_then_messages_then_a_new_hint_then_the_pieces() {
    for size in [(1200.0, 800.0, false), (844.0, 390.0, true), (390.0, 844.0, true)] {
        let (mut window, mut app) = told(size);
        let place = format!("{size:?}");
        let begins = |shown: &str, whole: &str| {
            let shown = shown.trim_end_matches('…');
            shown.len() > 8 && whole.starts_with(shown)
        };
        assert!(status(&mut window, &mut app).starts_with("Triangle"), "{place}");
        app.tool = Tool::Goal;
        window.settle(&mut app, 2);
        let hint = app.hint(size.2);
        let shown = status(&mut window, &mut app);
        assert!(begins(&shown, hint), "{place}: {shown}");
        // A new message goes before the hint, and stays longer.
        let message = "Path of a length worth telling";
        app.session_mut().message = Some(message.to_owned());
        window.settle(&mut app, 2);
        let shown = status(&mut window, &mut app);
        assert!(begins(&shown, message), "{place}: {shown}");
        window.wait(&mut app, 5.0);
        let shown = status(&mut window, &mut app);
        assert!(begins(&shown, message), "{place}: {shown}");
        window.wait(&mut app, 5.0);
        let shown = status(&mut window, &mut app);
        assert!(shown.starts_with("Triangle"), "{place}: {shown}");
        // The pointer on a cell brings the cell, and an error stays before all else.
        app.prompts.notice = Some("Saved to a folder".to_owned());
        window.settle(&mut app, 2);
        let shown = status(&mut window, &mut app);
        assert!(begins(&shown, "Saved to a folder"), "{place}: {shown}");
        if !size.2 {
            let cell = app.session().canvas.node(0, 0).unwrap();
            let on = app.session().canvas.screen_of(app.snapshot.area.min, cell);
            window.frame(&mut app, vec![egui::Event::PointerMoved(on)], egui::Modifiers::NONE);
            let shown = status(&mut window, &mut app);
            assert!(shown.contains("cell 0,0"), "{place}: {shown}");
        }
        app.prompts.error = Some("It could not be done at all".to_owned());
        window.wait(&mut app, 60.0);
        let shown = status(&mut window, &mut app);
        assert!(begins(&shown, "It could not be done at all"), "{place}: {shown}");
    }
}

#[test]
fn a_message_waits_until_the_pointer_is_off_the_maze() {
    let (mut window, mut app) = told((1200.0, 800.0, false));
    let canvas = &app.session().canvas;
    let on = canvas.screen_of(app.snapshot.area.min, canvas.node(0, 0).unwrap());
    let off = egui::pos2(600.0, 2.0);
    let go = |window: &mut Window_, app: &mut App, at| {
        window.frame(app, vec![egui::Event::PointerMoved(at)], egui::Modifiers::NONE);
        window.settle(app, 2);
        status(window, app)
    };
    let message = "Kept for later";
    go(&mut window, &mut app, on);
    app.session_mut().message = Some(message.to_owned());
    window.wait(&mut app, 60.0);
    let shown = status(&mut window, &mut app);
    assert!(shown.contains("cell 0,0") && !shown.contains(message), "{shown}");
    assert_eq!(go(&mut window, &mut app, off), message);
    // Its time stands still while the cell shows in its place.
    window.wait(&mut app, 5.0);
    assert!(go(&mut window, &mut app, on).contains("cell 0,0"));
    window.wait(&mut app, 60.0);
    assert_eq!(go(&mut window, &mut app, off), message);
    window.wait(&mut app, 5.0);
    let shown = status(&mut window, &mut app);
    assert!(shown.starts_with("Triangle"), "{shown}");
    // An error covers it in the same way.
    app.session_mut().message = Some("Another".to_owned());
    app.prompts.error = Some("It could not be done".to_owned());
    window.wait(&mut app, 60.0);
    app.prompts.error = None;
    window.settle(&mut app, 2);
    assert_eq!(status(&mut window, &mut app), "Another");
}

#[test]
fn hints_speak_of_taps_wherever_there_is_touch() {
    for (size, tap) in [((1024.0, 768.0, true), true), ((1024.0, 768.0, false), false), ((600.0, 800.0, false), false)]
    {
        let (mut window, mut app) = staged(Tab::Build, State::Idle, size, "English");
        app.tool = Tool::Goal;
        window.settle(&mut app, 2);
        assert_eq!(app.style.layout == Layout::Portrait, size.0 < 840.0);
        let shown = status(&mut window, &mut app);
        assert_eq!((shown.contains("Tap"), shown.contains("Click")), (tap, !tap), "{size:?}: {shown}");
        go(&mut app, Tab::Snake);
        window.settle(&mut app, 2);
        let shown = status(&mut window, &mut app);
        assert_eq!((shown.contains("Tap"), shown.contains("Click")), (tap, !tap), "{size:?}: {shown}");
    }
}

#[test]
fn the_record_button_stays_put_when_a_recording_starts() {
    for size in [(840.0, 800.0, false), (1200.0, 800.0, false), (844.0, 390.0, true)] {
        let (mut window, mut app) = staged(Tab::Solve, State::Armed, size, "English");
        let before = bar(&mut window, &mut app);
        let (mut window, mut app) = staged(Tab::Solve, State::Recording, size, "English");
        let after = bar(&mut window, &mut app);
        app.abort_recording();
        for name in [text::record(), text::watch(), text::pause(), text::reset()] {
            assert_eq!(at(&before, name), at(&after, name), "{size:?}: {name}");
        }
    }
}

#[test]
fn the_tab_key_reaches_the_bar_last_and_walks_it_from_left_to_right() {
    for size in [(1200.0, 800.0, false), (840.0, 700.0, false), (844.0, 390.0, true)] {
        let make = if size.2 { Window_::touched } else { Window_::sized };
        let mut window = make(size.0, size.1);
        let mut app = solved(UnitShape::Square);
        window.settle(&mut app, 3);
        let mut seen: Vec<(egui::Id, egui::Rect)> = vec![];
        for _ in 0..80 {
            window.press(&mut app, egui::Key::Tab, egui::Modifiers::NONE);
            let Some(now) = focused(&window) else { continue };
            if seen.first().is_some_and(|first| first.0 == now.0) {
                break;
            }
            seen.push(now);
        }
        let status = window.ctx.read_response(egui::Id::unique("status")).unwrap();
        // What the drawer scrolls under the bar is not in it.
        let line = status.rect.y_range();
        let in_bar = |(_, rect): &(egui::Id, egui::Rect)| line.contains(rect.center().y) && rect.bottom() <= size.1;
        let bar = &seen[seen.iter().position(in_bar).unwrap()..];
        assert!(bar.len() >= 5 && bar.iter().all(in_bar), "{size:?}: {bar:?}");
        assert!(bar.windows(2).all(|pair| pair[0].1.left() < pair[1].1.left()), "{size:?}: {bar:?}");
        // The record button is the last, and the status is just before it.
        assert_eq!(bar[bar.len() - 2].0, status.id, "{size:?}: {bar:?}");
    }
}

/// Each language on a thread of its own, since a thread has one.
pub(super) fn in_every_language(look: impl Fn(&str) + Sync) {
    std::thread::scope(|scope| {
        for language in ["English", "Bangla", "Chittagonian", "Sylheti"] {
            let look = &look;
            scope.spawn(move || look(language));
        }
    });
}

#[test]
fn playback_stays_beside_the_main_buttons_on_every_tab() {
    // An upright tablet has room for both too.
    for size in [(1200.0, 800.0, false), (1024.0, 768.0, true), (768.0, 1024.0, true)] {
        in_every_language(|language| {
            let mut at_least: Option<f32> = None;
            for tab in Tab::ALL {
                for state in [State::Idle, State::Running, State::Playing] {
                    if state == State::Playing && tab != Tab::Solve {
                        continue;
                    }
                    let place = format!("{tab:?}, {state:?}, {size:?}, {language}");
                    let (mut window, mut app) = staged(tab, state, size, language);
                    let controls = bar(&mut window, &mut app);
                    let main = match (tab, state) {
                        (_, State::Playing) => text::play_stop(),
                        (Tab::Build, _) => text::watch(),
                        (Tab::Solve, _) => text::play(),
                        _ => text::snake_stop(),
                    };
                    let (main, reset) = (at(&controls, main), at(&controls, text::reset()));
                    assert!(main.right() < reset.left(), "{place}: {main:?}, {reset:?}");
                    let first = *at_least.get_or_insert(reset.left());
                    assert!((reset.left() - first).abs() < 0.6, "{place}: {} is not {first}", reset.left());
                }
            }
        });
    }
}

#[test]
fn the_top_bar_has_room_for_these_in_every_language() {
    in_every_language(|language| {
        for (size, name) in [
            // Every tool in the window the app opens in.
            ((1200.0, 800.0, false), text::tool_water as fn() -> &'static str),
            // Goal beside Start on a phone, and Fit on a phone on its side.
            ((412.0, 915.0, true), text::tool_goal),
            ((667.0, 375.0, true), text::fit),
        ] {
            let (mut window, mut app) = staged(Tab::Build, State::Idle, size, language);
            let update = window.spoken(&mut app);
            let top = controls(&window.ctx, &update, ..=app.snapshot.area.top());
            assert!(top.iter().any(|(_, own)| own == name()), "{language}, {size:?}: no {} in {top:?}", name());
        }
    });
}

/// One button at a time is the next thing to do: what is only chosen takes a tint.
#[test]
fn one_button_at_most_is_filled_with_the_accent() {
    for size in [(1200.0, 800.0, false), (844.0, 390.0, true), (390.0, 844.0, true)] {
        for tab in Tab::ALL {
            for state in STATES {
                if tab != Tab::Solve && matches!(state, State::Done | State::Racing | State::Playing) {
                    continue;
                }
                let (mut window, mut app) = staged(tab, state, size, "English");
                app.toggle_panel();
                if state == State::Armed {
                    app.open_page(Page::Video);
                }
                window.wait(&mut app, 0.5);
                let visuals = window.ctx.global_style().visuals.clone();
                let (mut filled, mut tinted) = (0, 0);
                for shape in window.shapes(&mut app) {
                    if let egui::Shape::Rect(rect) = shape
                        && rect.rect.height() >= 20.0
                    {
                        filled += usize::from(rect.fill == visuals.selection.bg_fill);
                        tinted += usize::from(rect.fill == crate::gui::look::tint(&visuals));
                    }
                }
                assert!(filled <= 1, "{size:?}, {tab:?}, {state:?}: {filled} filled");
                assert!(tinted >= 1, "{size:?}, {tab:?}, {state:?}: the tab is not marked");
            }
        }
    }
}
