//! A phone's notch and home bar: the window reaches under them, and nothing to read or press does.

use super::bottom::{State, opened, stage};
use super::*;
use egui::epaint::MarginF32;

/// Windows that fingers touch, and how far each edge asks to stay away from.
const NOTCHED: [((f32, f32), MarginF32); 3] = [
    ((390.0, 844.0), sides(0.0, 47.0, 34.0)),
    ((844.0, 390.0), sides(47.0, 0.0, 21.0)),
    ((1180.0, 820.0), sides(0.0, 24.0, 20.0)),
];

const fn sides(across: f32, top: f32, bottom: f32) -> MarginF32 {
    MarginF32 {
        left: across,
        right: across,
        top,
        bottom,
    }
}

/// The part of the window that is clear, once the browser has said which.
fn clear(window: &mut Window_, insets: MarginF32) -> egui::Rect {
    let input = egui::RawInput {
        safe_area_insets: Some(egui::SafeAreaInsets(insets)),
        ..Default::default()
    };
    run(&window.ctx, input, |_| {});
    egui::Rect::from_min_size(egui::Pos2::ZERO, window.size) - insets
}

#[test]
fn nothing_lies_under_a_notch_or_a_home_bar() {
    for ((width, height), insets) in NOTCHED {
        for (tab, focus) in Tab::ALL.into_iter().flat_map(|tab| [(tab, false), (tab, true)]) {
            let mut window = opened((width, height, true));
            let clear = clear(&mut window, insets).expand(0.5);
            let mut app = stage(&mut window, tab, State::Idle, "English");
            app.style.focus = focus;
            for page in [None, Some(Page::Tab), Some(Page::View), Some(Page::Video)] {
                (app.style.panel_open, app.style.folded) = (false, true);
                if let Some(page) = page.filter(|_| !focus) {
                    app.open_page(page);
                }
                window.settle(&mut app, 12);
                let place = format!("{width}x{height}, {tab:?}, focus {focus}, {page:?}");
                assert!(clear.contains_rect(app.snapshot.area), "{place}: the canvas is at {:?}", app.snapshot.area);
                for (text, rect, clip) in window.clipped_texts(&mut app) {
                    let seen = rect.intersect(clip);
                    assert!(
                        text.is_empty() || !seen.is_positive() || clear.contains_rect(seen),
                        "{place}: '{text}' at {seen:?}"
                    );
                }
                // Where each control takes a press, which leaves out what is scrolled away.
                let pressed: Vec<_> = window.ctx.viewport(|viewport| {
                    let layers = viewport.prev_pass.widgets.layers();
                    let controls = layers.flat_map(|(_, controls)| controls.iter());
                    let controls = controls.filter(|control| control.sense.senses_click());
                    controls.map(|control| control.interact_rect).collect()
                });
                assert!(pressed.len() > 5, "{place}: {pressed:?}");
                for rect in pressed.into_iter().filter(|rect| rect.is_positive()) {
                    assert!(clear.contains_rect(rect), "{place}: a control at {rect:?}");
                }
            }
        }
    }
}

#[test]
fn the_edges_take_the_colour_of_what_lies_beside_them() {
    for ((width, height), insets) in NOTCHED {
        let mut window = opened((width, height, true));
        let clear = clear(&mut window, insets);
        let mut app = stage(&mut window, Tab::Solve, State::Idle, "English");
        let whole = egui::Rect::from_min_size(egui::Pos2::ZERO, window.size);
        let mut under = |app: &mut App, at: egui::Pos2| {
            let shapes = window.clipped_shapes(app);
            let filled = shapes.iter().rev().find_map(|clipped| match &clipped.shape {
                egui::Shape::Rect(rect) if rect.rect.contains(at) && clipped.clip_rect.contains(at) => {
                    Some(rect.fill).filter(|fill| fill.is_opaque())
                }
                _ => None,
            });
            filled.unwrap_or_else(|| panic!("nothing at {at:?} of {width}x{height}"))
        };
        (app.style.panel_open, app.style.folded) = (false, true);
        for _ in 0..12 {
            under(&mut app, whole.center());
        }
        let background = canvas::color(app.style.scheme.color_bg);
        let edges = [
            (insets.top, egui::pos2(whole.center().x, insets.top / 2.0)),
            (insets.bottom, egui::pos2(whole.center().x, whole.bottom() - insets.bottom / 2.0)),
            (insets.left, egui::pos2(insets.left / 2.0, whole.center().y)),
            (insets.right, egui::pos2(whole.right() - insets.right / 2.0, whole.center().y)),
        ];
        for (_, at) in edges.into_iter().filter(|(size, _)| *size > 0.0) {
            assert_eq!(under(&mut app, at), background, "{at:?} of {width}x{height}");
        }
        // The settings that slide in from the left come from the edge of the screen.
        if app.style.layout == Layout::Low {
            app.open_page(Page::Tab);
            for _ in 0..12 {
                under(&mut app, whole.center());
            }
            let beside = under(&mut app, egui::pos2(clear.left() + 4.0, whole.center().y));
            assert_eq!(under(&mut app, egui::pos2(insets.left / 2.0, whole.center().y)), beside);
            assert_ne!(beside, background);
        }
    }
}
