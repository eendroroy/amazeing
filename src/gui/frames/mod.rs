//! Runs whole frames of the window without opening one, so every panel, menu and canvas is drawn.

use super::canvas::{self, PIN_RADIUS};
use super::menus::{Tool, Window};
use super::pages::Page;
use super::{App, Launch, Layout, Options, Tab, settings};
use crate::engine::{GeneratorKind, HeatKind, SolverKind, farthest_from};
use crate::geometry::walls;
use crate::gui::lighting::{self, EffectMode};
use crate::maze::{BLOCK, Maze, OPEN, UnitShape};
use clap::ValueEnum;
use eframe::egui;
use std::path::PathBuf;

mod access;
mod bars;
mod bottom;
mod drawing;
mod ends;
mod fields;
mod fill;
mod floors;
mod focus;
mod forms;
mod motion;
mod mouse_text;
mod panel;
mod phone;
mod room;
mod runs;
mod safe;
mod sheet;

/// A window of this size, in points.
const SCREEN: (f32, f32) = (1200.0, 800.0);

/// Runs a frame and drops its textures, which nothing paints here.
fn run(ctx: &egui::Context, input: egui::RawInput, ui: impl FnMut(&mut egui::Ui)) {
    ctx.run_ui(input, ui).textures_delta.clear();
}

struct Window_ {
    ctx: egui::Context,
    time: f64,
    size: egui::Vec2,
}

impl Window_ {
    fn new() -> Self {
        Self::sized(SCREEN.0, SCREEN.1)
    }

    fn sized(width: f32, height: f32) -> Self {
        Self {
            ctx: egui::Context::default(),
            time: 0.0,
            size: egui::vec2(width, height),
        }
    }

    /// A phone's or tablet's window, on which a finger has already tapped.
    fn touched(width: f32, height: f32) -> Self {
        let window = Self::sized(width, height);
        let touch = |phase| egui::Event::Touch {
            device_id: egui::TouchDeviceId(1),
            id: egui::TouchId(1),
            phase,
            pos: egui::Pos2::ZERO,
            force: None,
        };
        let input = egui::RawInput {
            events: vec![touch(egui::TouchPhase::Start), touch(egui::TouchPhase::End)],
            ..Default::default()
        };
        run(&window.ctx, input, |_| {});
        window
    }

    /// One frame with these events and modifiers.
    fn frame(&mut self, app: &mut App, mut events: Vec<egui::Event>, modifiers: egui::Modifiers) {
        self.time += 0.05;
        events.insert(0, egui::Event::ModifiersChanged(modifiers));
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, self.size)),
            time: Some(self.time),
            events,
            ..Default::default()
        };
        run(&self.ctx, input, |ui| app.frame(ui));
    }

    /// Everything drawn in one quiet frame, with what clips it.
    fn clipped_shapes(&mut self, app: &mut App) -> Vec<egui::epaint::ClippedShape> {
        self.time += 0.05;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, self.size)),
            time: Some(self.time),
            ..Default::default()
        };
        let mut output = self.ctx.run_ui(input, |ui| app.frame(ui));
        output.textures_delta.clear();
        output.shapes
    }

    /// Everything drawn in one quiet frame, with groups opened up.
    fn shapes(&mut self, app: &mut App) -> Vec<egui::Shape> {
        fn collect(shape: &egui::Shape, out: &mut Vec<egui::Shape>) {
            match shape {
                egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| collect(shape, out)),
                shape => out.push(shape.clone()),
            }
        }
        let mut shapes = vec![];
        self.clipped_shapes(app)
            .iter()
            .for_each(|clipped| collect(&clipped.shape, &mut shapes));
        shapes
    }

    /// Each piece of text drawn in a frame, where it is, and whether its clip rectangle shows all of it.
    fn texts(&mut self, app: &mut App) -> Vec<(String, egui::Rect, bool)> {
        let texts = self.clipped_texts(app).into_iter();
        texts
            .map(|(text, rect, clip)| (text, rect, clip.expand(0.5).contains_rect(rect)))
            .collect()
    }

    /// Each piece of text drawn in a frame, where it is, and its clip rectangle.
    fn clipped_texts(&mut self, app: &mut App) -> Vec<(String, egui::Rect, egui::Rect)> {
        let mut texts = vec![];
        for clipped in &self.clipped_shapes(app) {
            if let egui::Shape::Text(text) = &clipped.shape {
                let rect = text.visual_bounding_rect();
                texts.push((text.galley.text().to_owned(), rect, clipped.clip_rect));
            }
        }
        texts
    }

    /// What one quiet frame tells a screen reader, once `enable_accesskit` is on.
    fn spoken(&mut self, app: &mut App) -> egui::accesskit::TreeUpdate {
        self.time += 0.05;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, self.size)),
            time: Some(self.time),
            ..Default::default()
        };
        let mut output = self.ctx.run_ui(input, |ui| app.frame(ui));
        output.textures_delta.clear();
        output.platform_output.accesskit_update.expect("a tree for screen readers")
    }

    /// A few quiet frames, so animations tick and layouts settle.
    fn settle(&mut self, app: &mut App, frames: usize) {
        for _ in 0..frames {
            self.frame(app, vec![], egui::Modifiers::NONE);
        }
    }

    /// Lets this many seconds go by, for what the status says for a while.
    fn wait(&mut self, app: &mut App, seconds: f64) {
        self.settle(app, 2);
        self.time += seconds;
        self.settle(app, 2);
    }

    fn press(&mut self, app: &mut App, key: egui::Key, modifiers: egui::Modifiers) {
        let event = |pressed| egui::Event::Key {
            key,
            physical_key: Some(key),
            pressed,
            repeat: false,
            modifiers,
        };
        self.frame(app, vec![event(true), event(false)], modifiers);
    }

    fn click(&mut self, app: &mut App, at: egui::Pos2, modifiers: egui::Modifiers) {
        let button = |pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers,
        };
        self.frame(app, vec![egui::Event::PointerMoved(at)], modifiers);
        self.frame(app, vec![button(true)], modifiers);
        self.frame(app, vec![button(false)], modifiers);
    }

    /// Drags across the points, one frame each.
    fn drag(&mut self, app: &mut App, points: &[egui::Pos2]) {
        let (first, last) = (points[0], points[points.len() - 1]);
        let button = |pos, pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        self.frame(app, vec![egui::Event::PointerMoved(first), button(first, true)], egui::Modifiers::NONE);
        for &point in &points[1..] {
            self.frame(app, vec![egui::Event::PointerMoved(point)], egui::Modifiers::NONE);
        }
        self.frame(app, vec![button(last, false)], egui::Modifiers::NONE);
    }
}

/// Changes tab as the tab buttons do.
fn go(app: &mut App, tab: Tab) {
    app.tab = tab;
    app.enter_tab();
}

fn app() -> App {
    remembering(settings::Settings::default())
}

/// An app that starts with these settings.
fn remembering(settings: settings::Settings) -> App {
    let options = Options {
        maze: None,
        scheme: None,
        launch: Launch::Open,
    };
    App::new(options, settings)
}

/// An app showing a made maze of this shape with both ends picked.
fn solved(shape: UnitShape) -> App {
    let mut app = app();
    (app.forms.create.shape, app.forms.create.rows, app.forms.create.cols) = (shape, 11, 11);
    app.new_grid();
    let canvas = &app.session().canvas;
    let (rows, cols) = (canvas.maze().rows(), canvas.maze().cols());
    let cells: Vec<(usize, usize)> = (0..rows)
        .flat_map(|row| (0..cols).map(move |col| (row, col)))
        .filter(|&(row, col)| canvas.node(row, col).is_some())
        .collect();
    let (first, last) = (cells[0], cells[cells.len() - 1]);
    app.pick_end(first, false);
    app.pick_end(last, true);
    // One maze every time, so that what a test sees of its runs never depends on chance.
    (app.forms.create.seed, app.forms.create.keep_seed) = (7, true);
    app.generate_maze(false);
    app
}
