//! Reaching every control by keyboard, seeing where focus is, and what a screen reader hears.

use super::*;
use crate::gui::look;

/// The widget keyboard focus is on, and where.
fn focused(window: &Window_) -> Option<(egui::Id, egui::Rect)> {
    let id = window.ctx.memory(|memory| memory.focused())?;
    Some((id, window.ctx.read_response(id)?.rect))
}

#[test]
fn the_tab_key_walks_the_build_panel_from_top_to_bottom_and_rings_each_control() {
    let mut window = Window_::new();
    let mut app = solved(UnitShape::Square);
    window.settle(&mut app, 3);
    assert!(!app.style.keyboard_focus);
    let mut seen: Vec<(egui::Id, egui::Rect)> = vec![];
    for _ in 0..40 {
        window.press(&mut app, egui::Key::Tab, egui::Modifiers::NONE);
        let Some(now) = focused(&window) else { continue };
        if seen.first().is_some_and(|first| first.0 == now.0) {
            break;
        }
        seen.push(now);
    }
    assert!(app.style.keyboard_focus);
    assert!(seen.len() >= 10, "only {} controls take focus", seen.len());
    let ids: std::collections::HashSet<_> = seen.iter().map(|(id, _)| *id).collect();
    assert_eq!(ids.len(), seen.len(), "focus comes back to a control before reaching the others");
    // Within the side panel, focus moves down the panel: never back up to a row above.
    let panel: Vec<egui::Rect> = seen
        .iter()
        .map(|&(_, rect)| rect)
        .filter(|rect| rect.left() < SCREEN.0 * 0.35 && rect.top() > 60.0 && rect.height() < 100.0)
        .collect();
    assert!(panel.len() >= 5, "{panel:?}");
    for pair in panel.windows(2) {
        assert!(pair[1].top() >= pair[0].top() - 1.0, "focus went up from {:?} to {:?}", pair[0], pair[1]);
    }

    // The ring shows round the focused control, then goes with a click.
    let (_, rect) = focused(&window).unwrap();
    let ring = look::focus_ring(&app.style.scheme);
    let ringed = |shapes: &[egui::Shape]| {
        shapes.iter().any(|shape| {
            matches!(shape, egui::Shape::Rect(drawn) if drawn.stroke.color == ring && drawn.stroke.width == 2.0
                && drawn.rect.contains_rect(rect))
        })
    };
    assert!(ringed(&window.shapes(&mut app)));
    window.click(&mut app, egui::pos2(SCREEN.0 * 0.6, SCREEN.1 * 0.5), egui::Modifiers::NONE);
    assert!(!app.style.keyboard_focus);
    assert!(!ringed(&window.shapes(&mut app)));
}

#[test]
fn the_focus_ring_stands_out_in_every_theme() {
    for name in crate::gui::themes::names() {
        let scheme = crate::gui::themes::bundled(name).unwrap();
        let ring = look::focus_ring(&scheme);
        let hex = |colour: egui::Color32| u32::from_be_bytes([0, colour.r(), colour.g(), colour.b()]);
        // Against the canvas background too, where the canvas itself takes focus.
        assert!(look::ring_contrast(&scheme) >= 3.0, "{name}: {:06x}", hex(ring));
    }
}

#[test]
fn a_screen_reader_hears_the_maze_its_ends_and_the_whole_status() {
    let mut window = Window_::new();
    let mut app = solved(UnitShape::Hexagon);
    window.ctx.enable_accesskit();
    window.settle(&mut app, 2);
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, window.size)),
        time: Some(window.time + 0.05),
        ..Default::default()
    };
    let mut output = window.ctx.run_ui(input, |ui| app.frame(ui));
    output.textures_delta.clear();
    let update = output.platform_output.accesskit_update.expect("a tree for screen readers");
    let labels: Vec<(String, Option<egui::accesskit::Live>)> = update
        .nodes
        .iter()
        .filter_map(|(_, node)| Some((node.label().or(node.value())?.to_owned(), node.live())))
        .collect();
    let canvas = labels
        .iter()
        .find(|(label, _)| label.starts_with("Maze, hexagon grid, 11 rows by 11 columns"));
    let canvas = canvas.unwrap_or_else(|| panic!("no canvas label in {labels:?}"));
    assert!(canvas.0.contains(", start at row ") && canvas.0.contains(", goal at row "), "{}", canvas.0);
    let status = labels.iter().find(|(_, live)| *live == Some(egui::accesskit::Live::Polite));
    let (status, _) = status.unwrap_or_else(|| panic!("no live status in {labels:?}"));
    let maze = app.session().canvas.maze.rows();
    assert!(!status.is_empty() && maze == 11, "{status}");
}

#[test]
fn reduce_motion_turns_every_effect_off_and_is_remembered() {
    let mut window = Window_::new();
    let mut app = solved(UnitShape::Square);
    app.set_effect_mode(lighting::EffectMode::All);
    assert!(app.effects_shown().any());
    app.style.reduce_motion = true;
    assert!(!app.effects_shown().any());
    assert!(!app.gif_effects().any());
    // The mode the user chose comes back when it is switched off.
    assert_eq!(app.effect_mode(), lighting::EffectMode::All);
    window.settle(&mut app, 2);
    assert_eq!(app.current_settings().reduce_motion, Some(true));
    let again = App::new(
        Options {
            maze: None,
            scheme: None,
            launch: Launch::Open,
        },
        app.current_settings(),
    );
    assert!(again.style.reduce_motion);
    app.style.reduce_motion = false;
    assert!(app.effects_shown().any());
}
