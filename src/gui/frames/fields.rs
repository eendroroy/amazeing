//! The settings pages: names in one column and controls in the next, and groups that fold under what has changed.

use super::bars::{Control, controls};
use super::bottom::{State, in_every_language, opened, stage};
use super::*;
use crate::gui::pages::Page;
use crate::gui::{CreateForm, text};
use crate::maze::Wrap;

/// A window with room for fingers or a mouse, and the page open in it.
const SIZES: [(f32, f32, bool); 5] = [
    (1200.0, 800.0, false),
    (1024.0, 768.0, true),
    (844.0, 390.0, true),
    (390.0, 844.0, true),
    (360.0, 640.0, true),
];

/// Where the open settings are: beside the canvas or over it.
fn page(window: &Window_, app: &App) -> egui::Rect {
    let over = egui::Id::unique("sheet settings");
    let over = window.ctx.memory(|memory| memory.area_rect(over));
    let canvas = app.snapshot.area;
    over.filter(|_| app.style.layout.compact())
        .unwrap_or(egui::Rect::from_min_max(egui::pos2(0.0, canvas.top()), canvas.left_bottom()))
}

/// The page's controls in sight, from the top.
fn on_page(window: &mut Window_, app: &mut App) -> Vec<Control> {
    let page = page(window, app);
    let update = window.spoken(app);
    let mut controls = controls(&window.ctx, &update, page.top()..page.bottom());
    // The canvas lies behind the settings, and the grips are pulled from anywhere along them.
    let grips = ["Resize panel", text::sheet_taller(), text::sheet_shorter()];
    let within = |rect: &egui::Rect| page.contains(rect.center()) && rect.height() < 100.0;
    controls.retain(|(rect, name)| within(rect) && !grips.contains(&name.as_str()));
    controls.sort_by(|a, b| a.0.top().total_cmp(&b.0.top()));
    controls
}

/// An app with `form` on an open page of `tab`.
fn shown(size: (f32, f32, bool), tab: Tab, form: CreateForm, language: &str) -> (Window_, App) {
    let mut window = opened(size);
    let mut app = stage(&mut window, tab, State::Idle, language);
    app.forms.create = form;
    app.open_page(Page::Tab);
    window.wait(&mut app, 1.0);
    window.wait(&mut app, 1.0);
    (window, app)
}

/// Everything a new maze can have that is not as usual.
fn all_changed() -> CreateForm {
    CreateForm {
        shape: UnitShape::Square,
        rows: 40,
        cols: 40,
        generator: GeneratorKind::AStar,
        wrap: Wrap::Horizontal,
        floors: 3,
        stairs: 2,
        braid: 20,
        extra_cycles: 5,
        terrain: 10,
        seed: u32::MAX,
        keep_seed: true,
        ..CreateForm::default()
    }
}

#[test]
fn the_main_build_settings_fit_without_scrolling() {
    for size in SIZES {
        in_every_language(|language| {
            let (mut window, mut app) = shown(size, Tab::Build, CreateForm::default(), language);
            let place = format!("{size:?}, {language}");
            assert_eq!(app.page_shown(), Some(Page::Tab), "{place}");
            assert!(!app.style.sheet.full, "{place}");
            let page = page(&window, &app);
            let texts = window.texts(&mut app);
            for name in [text::shape(), text::size(), text::method(), text::difficulty()] {
                let seen = texts
                    .iter()
                    .any(|(text, rect, whole)| text == name && *whole && page.contains_rect(*rect));
                assert!(seen, "{place}: {name} is out of sight");
            }
        });
    }
}

#[test]
fn the_controls_of_a_page_line_up_and_stay_on_it() {
    for size in SIZES {
        in_every_language(|language| {
            for tab in Tab::ALL {
                let (mut window, mut app) = shown(size, tab, all_changed(), language);
                for shown in [Page::Tab, Page::View] {
                    app.open_page(shown);
                    app.style.sheet.full = true;
                    window.wait(&mut app, 1.0);
                    window.wait(&mut app, 1.0);
                    let place = format!("{size:?}, {language}, {tab:?}, {shown:?}");
                    let page = page(&window, &app);
                    let controls = on_page(&mut window, &mut app);
                    assert!(controls.len() >= 3, "{place}: {controls:?}");
                    for (rect, name) in &controls {
                        let within = rect.left() >= page.left() && rect.right() <= page.right() + 0.5;
                        assert!(within, "{place}: {name:?} at {rect:?} leaves {page:?}");
                    }
                    let found = super::bars::overlap(&controls);
                    assert!(found.is_none(), "{place}: {}", found.unwrap());
                }
            }
        });
    }
}

#[test]
fn names_are_left_of_their_controls_which_start_in_one_column() {
    for size in [(1200.0, 800.0, false), (390.0, 844.0, true)] {
        let (mut window, mut app) = shown(size, Tab::Build, CreateForm::default(), "English");
        let texts = window.texts(&mut app);
        let controls = on_page(&mut window, &mut app);
        let starts: Vec<f32> = [text::shape(), text::size(), text::method(), text::difficulty()]
            .iter()
            .map(|name| {
                let (_, named, _) = texts.iter().find(|(text, ..)| text == name).unwrap();
                let beside =
                    |(rect, _): &&Control| rect.y_range().contains(named.center().y) && rect.left() > named.left();
                let control = controls.iter().filter(beside).min_by(|a, b| a.0.left().total_cmp(&b.0.left()));
                let control = control.unwrap_or_else(|| panic!("{size:?}: nothing beside {name}")).0;
                assert!(control.left() >= named.right(), "{size:?}: {name}");
                control.left()
            })
            .collect();
        assert!(starts.iter().all(|start| (start - starts[0]).abs() < 1.0), "{size:?}: {starts:?}");
    }
}

/// The groups of the Build page, as their headings read.
fn headings(window: &mut Window_, app: &mut App) -> Vec<String> {
    let titles = [text::wrap_floors_symmetry(), text::seed(), text::routes_and_loops(), text::ground()];
    let names = on_page(window, app).into_iter().map(|(_, name)| name);
    let mut found: Vec<String> = names
        .filter(|name| {
            titles
                .iter()
                .any(|title| name == title || name.starts_with(&format!("{title} · ")))
        })
        .collect();
    found.dedup();
    found
}

#[test]
fn a_group_folds_under_what_has_changed_and_opens_with_it() {
    let tall = (1200.0, 1600.0, false);
    let (mut window, mut app) = shown(tall, Tab::Build, CreateForm::default(), "English");
    let closed = ["Wrap, floors, symmetry", "Seed", "Routes and loops", "Ground"];
    assert_eq!(headings(&mut window, &mut app), closed);
    let shows =
        |window: &mut Window_, app: &mut App, wanted: &str| window.texts(app).iter().any(|(text, ..)| text == wanted);
    for hidden in ["Wrap", "Symmetry", "Keep", "Braid", "Terrain"] {
        assert!(!shows(&mut window, &mut app, hidden), "{hidden}");
    }

    app.forms.create = all_changed();
    window.wait(&mut app, 1.0);
    window.wait(&mut app, 1.0);
    assert_eq!(
        headings(&mut window, &mut app),
        [
            "Wrap, floors, symmetry · Cylinder",
            "Seed · 4294967295",
            "Routes and loops · Extra loops 5, Braid 20%",
            "Ground · Terrain 10%",
        ]
    );
    for wanted in ["Wrap", "Symmetry", "Keep", "Braid", "Terrain"] {
        assert!(shows(&mut window, &mut app, wanted), "{wanted}");
    }

    // A click closes a group, and it stays closed however much changes in it.
    let press = |window: &mut Window_, app: &mut App, title: &str| {
        let controls = on_page(window, app);
        let heading = controls.iter().find(|(_, name)| name.starts_with(title)).unwrap().0;
        window.click(app, heading.center(), egui::Modifiers::NONE);
        window.wait(app, 1.0);
        window.wait(app, 1.0);
    };
    press(&mut window, &mut app, "Routes and loops");
    assert!(!shows(&mut window, &mut app, "Braid"));
    app.forms.create.braid = 40;
    window.wait(&mut app, 1.0);
    assert!(!shows(&mut window, &mut app, "Braid"));
    assert_eq!(headings(&mut window, &mut app)[2], "Routes and loops · Extra loops 5, Braid 40%");
    press(&mut window, &mut app, "Routes and loops");
    assert!(shows(&mut window, &mut app, "Braid"));
}

#[test]
fn a_group_that_opened_by_itself_stays_open_when_nothing_in_it_is_changed_any_more() {
    let form = CreateForm {
        braid: 30,
        ..CreateForm::default()
    };
    let (mut window, mut app) = shown((1200.0, 1000.0, false), Tab::Build, form, "English");
    let controls = on_page(&mut window, &mut app);
    let texts = window.texts(&mut app);
    let name = texts.iter().find(|(shown, ..)| shown == text::braid()).unwrap().1;
    // The slider's track is wider than its value.
    let beside = controls
        .iter()
        .map(|(rect, _)| *rect)
        .filter(|rect| rect.y_range().contains(name.center().y) && rect.left() > name.left());
    let track = beside.max_by(|a, b| a.width().total_cmp(&b.width())).unwrap();
    let (middle, before) = (track.center(), track.left_center() - egui::vec2(20.0, 0.0));
    window.drag(&mut app, &[middle, before, before]);
    assert_eq!(app.forms.create.braid, 0);
    window.wait(&mut app, 1.0);
    assert!(headings(&mut window, &mut app).contains(&text::routes_and_loops().to_owned()));
    let texts = window.texts(&mut app);
    assert!(texts.iter().any(|(shown, ..)| shown == text::braid()), "{texts:?}");
    // Nor does a drag end where nothing is changed for a moment.
    window.drag(&mut app, &[middle, before, before, middle]);
    assert!(app.forms.create.braid > 0);
}

#[test]
fn a_heading_leaves_out_what_the_grid_cannot_take() {
    let read = |shape, wrap| {
        let form = CreateForm {
            shape,
            wrap,
            weave: 30,
            ..all_changed()
        };
        let (mut window, mut app) = shown((1200.0, 1600.0, false), Tab::Build, form, "English");
        headings(&mut window, &mut app)
    };
    let flat = read(UnitShape::Square, Wrap::None);
    assert_eq!(flat[0], "Wrap, floors, symmetry · Floors 3, Stairs per floor 2");
    assert_eq!(flat[2], "Routes and loops · Extra loops 5, Braid 20%, Weave 30%");
    let wrapped = read(UnitShape::Triangle, Wrap::None);
    assert_eq!(wrapped[0], "Wrap, floors, symmetry");
    assert_eq!(wrapped[2], "Routes and loops · Extra loops 5, Braid 20%");
}

/// Themes are cards, as many in a row as there is room for; a click picks one.
#[test]
fn theme_cards_fill_their_rows_and_pick_a_theme() {
    use crate::gui::themes::{Category, all, category};
    let names: Vec<&str> = all()
        .iter()
        .filter(|(name, _)| category(name) == Some(Category::SingleHue))
        .map(|(_, scheme)| text::theme_name(scheme.name_key()))
        .collect();
    for (size, a_row) in [((1200.0, 800.0, false), 2), ((390.0, 844.0, true), 3), ((844.0, 390.0, true), 2)] {
        let mut window = opened(size);
        let mut app = solved(UnitShape::Square);
        window.settle(&mut app, 2);
        app.style.theme_group = Some(Category::SingleHue);
        app.open_page(Page::View);
        app.style.sheet.full = true;
        window.wait(&mut app, 1.0);
        let texts = window.texts(&mut app);
        // A low window shows the first rows; the rest scroll.
        let at: Vec<egui::Rect> = names
            .iter()
            .filter_map(|name| Some(texts.iter().find(|(text, ..)| text == name)?.1))
            .collect();
        assert!(at.len() == names.len() || size.1 < 400.0 && at.len() >= a_row, "{size:?}: {texts:?}");
        let top = at[0].top();
        assert_eq!(at.iter().filter(|rect| (rect.top() - top).abs() < 1.0).count(), a_row, "{size:?}: {at:?}");

        // On the picture, over the name.
        let middle = at[1].left_top() + egui::vec2(30.0, -20.0);
        window.click(&mut app, middle, egui::Modifiers::NONE);
        window.settle(&mut app, 2);
        assert_eq!(text::theme_name(app.style.scheme.name_key()), names[1], "{size:?}");
    }
}
