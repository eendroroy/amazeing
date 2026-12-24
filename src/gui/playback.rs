//! The playback row: run buttons, speed and messages.

use super::reasons::DisabledReason;
use super::text;
use super::*;

impl App {
    /// Whether the primary button acts on cells instead of panning.
    pub(super) fn drags_cells(&self) -> bool {
        self.tool.edits() && !self.build_watched() && self.game.is_none() && !self.tab.has_walker()
    }

    /// Pause, step, reset and speed, then the step count and any message. Wraps onto more lines
    /// when the window is narrow.
    /// The playback row, and the room under it for the status row, which is filled later.
    /// `height` is the bar's, which a recording keeps.
    pub(super) fn bottom_rows(&mut self, ui: &mut egui::Ui, height: f32) -> egui::Rect {
        // Nothing in the status row is tapped, so it needs no gap for a finger.
        ui.spacing_mut().item_spacing.y = ui.spacing().item_spacing.y.min(4.0);
        let bottom = ui.cursor().top() + height - ui.spacing().item_spacing.y - STATUS_ROW;
        self.playback(ui, bottom);
        let size = egui::vec2(ui.available_width(), STATUS_ROW);
        ui.allocate_space(size).1
    }

    pub(super) fn playback(&mut self, ui: &mut egui::Ui, bottom: f32) {
        let compact = self.style.layout.compact();
        // The row ends with the hint, the short one for taps on a phone, where the status row shows
        // it for a while instead.
        let hint = self.hint(compact);
        if compact {
            let now = ui.input(|i| i.time);
            if self.style.hint.0 != hint {
                self.style.hint = (hint.to_owned(), now);
            }
            let left = HINT_SECONDS - (now - self.style.hint.1);
            if left > 0.0 {
                ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64(left));
            }
        }
        let place = Row {
            compact,
            // The lead-in holds the run, so its playback waits too.
            held: matches!(self.recorder.phase(), recorder::Phase::LeadIn(_)),
            hint: (!compact).then_some(hint),
            bottom: (!compact && self.frame_held()).then_some(bottom),
        };
        let mut reset = false;
        let row = |ui: &mut egui::Ui, add: &mut dyn FnMut(&mut egui::Ui)| {
            if compact {
                // One height whatever the row holds, so the maze, and a video's frame, never move.
                let size = egui::vec2(ui.available_width(), look::control_height(ui));
                let layout = egui::Layout::left_to_right(egui::Align::Center);
                ui.allocate_ui_with_layout(size, layout, |ui| {
                    ui.set_min_height(size.y);
                    // Closer than usual, so that the speed fits beside the buttons.
                    ui.spacing_mut().item_spacing.x = 4.0;
                    add(ui);
                });
            } else {
                ui.horizontal_wrapped(|ui| add(ui));
            }
        };
        row(ui, &mut |ui| {
            self.recorder_controls(ui);
            reset = if self.race.is_some() {
                self.race_controls(ui, place)
            } else if self.tab.has_walker() && !self.session.as_ref().is_some_and(Session::is_running) {
                // On Snake and Mouse the buttons move the snake or mouse, unless a run started from a menu is going.
                self.walker_controls(ui, place);
                false
            } else {
                self.run_controls(ui, place)
            };
        });
        // Reset ends a recording as Stop does.
        if reset {
            self.stop_recording();
        }
    }

    /// A race's buttons: pause and reset; true when reset.
    fn race_controls(&mut self, ui: &mut egui::Ui, row: Row) -> bool {
        let Some(race) = &mut self.race else { return false };
        if control(ui, row, Control::Pause { paused: race.paused }, race.is_running() && !row.held) {
            race.paused = !race.paused;
        }
        let pressed = control(ui, row, Control::Reset, true);
        speed(ui, row, &mut self.forms.speed);
        if pressed {
            self.resolve();
        }
        hint(ui, row);
        pressed
    }

    /// The snake's or mouse's buttons: pause, back, step and reset.
    fn walker_controls(&mut self, ui: &mut egui::Ui, row: Row) {
        let ready = self.walker_ready();
        let started = self.walker_started();
        let paused = self.walker_paused();
        if control(ui, row, Control::Pause { paused }, started && !row.held) {
            self.walk(Walk::Pause);
        }
        if control(ui, row, Control::Back, self.can_step_walker_back() && !row.held) {
            self.walk(Walk::Back);
        }
        if control(ui, row, Control::Step, started && paused && !row.held) {
            self.walk(Walk::Step);
            ui.ctx().request_repaint();
        }
        if control(ui, row, Control::Reset, ready) {
            self.walk(Walk::Reset);
        }
        let mut pace = self.walker_speed();
        if speed(ui, row, &mut pace) {
            self.walk(Walk::Speed(pace));
        }
        hint(ui, row);
    }

    /// A watched build or solve's buttons, then its time and message; true when reset.
    fn run_controls(&mut self, ui: &mut egui::Ui, row: Row) -> bool {
        // A phone recording needs the room for Stop, Abort and the time.
        let recording = row.compact && self.recorder.is_recording();
        let Some(session) = &mut self.session else {
            hint(ui, row);
            return false;
        };
        let running = session.is_running();
        if control(ui, row, Control::Pause { paused: session.is_paused() }, running && !row.held) {
            session.toggle_pause();
        }
        let stepping = running && session.is_paused() && !row.held;
        if recording {
            return false;
        }
        if control(ui, row, Control::Back, session.can_step_back() && !row.held) {
            session.step_back();
        }
        if control(ui, row, Control::Step, stepping) {
            session.step();
            ui.ctx().request_repaint();
        }
        let reset = control(ui, row, Control::Reset, true);
        if reset {
            session.stop();
        }
        speed(ui, row, &mut self.forms.speed);
        if row.compact {
            return reset;
        }
        let watched = status::clock(session.view.watched);
        if session.view.steps > 0 && row.fits_text(ui, &watched) {
            ui.weak(watched).on_hover_text(text::watched_hint());
        }
        if let Some(message) = &session.message
            && row.fits_text(ui, message)
        {
            ui.label(message);
        }
        hint(ui, row);
        reset
    }
}

/// The playback row, as what goes on it needs to know it.
#[derive(Clone, Copy)]
struct Row<'a> {
    compact: bool,
    /// Whether a recording's lead-in holds the run.
    held: bool,
    hint: Option<&'a str>,
    /// Where the row's lines must end while recording beside a panel: the bar grows no line for what does not fit.
    bottom: Option<f32>,
}

impl Row<'_> {
    /// Whether something of this size has room on this line or on one below it.
    fn fits(&self, ui: &egui::Ui, size: egui::Vec2) -> bool {
        let Some(bottom) = self.bottom else { return true };
        let next = ui.cursor().top() + look::control_height(ui) + ui.spacing().item_spacing.y;
        size.x <= ui.available_size_before_wrap().x
            || (size.x <= ui.max_rect().width() && next + size.y <= bottom + 0.5)
    }

    fn fits_text(&self, ui: &egui::Ui, text: &str) -> bool {
        self.fits(ui, egui::vec2(look::text_width(ui, text), ui.text_style_height(&egui::TextStyle::Body)))
    }
}

/// A playback button.
#[derive(Clone, Copy)]
enum Control {
    Pause { paused: bool },
    Back,
    Step,
    Reset,
}

impl Control {
    /// Its words, its symbol on a phone, its key, and whether an off button says why.
    fn look(self) -> (&'static str, look::Icon, &'static str, bool) {
        match self {
            Control::Pause { paused: true } => (text::resume(), look::Icon::Play, text::key_pause(), true),
            Control::Pause { paused: false } => (text::pause(), look::Icon::Pause, text::key_pause(), true),
            Control::Back => (text::back(), look::Icon::Back, text::key_back(), true),
            Control::Step => (text::step(), look::Icon::Step, text::key_step(), true),
            Control::Reset => (text::reset(), look::Icon::Reset, text::key_reset(), false),
        }
    }
}

/// The speed slider, without its name where a recording leaves no room for that; true when moved.
fn speed(ui: &mut egui::Ui, row: Row, speed: &mut f32) -> bool {
    let (track, height) = (ui.spacing().slider_width, look::control_height(ui));
    let named = row.fits(ui, egui::vec2(track + SPEED_LABELS_WIDTH, height));
    if !named && !row.fits(ui, egui::vec2(track + SPEED_VALUE_WIDTH, height)) {
        return false;
    }
    speed_slider(ui, speed, row.compact, named)
}

fn hint(ui: &mut egui::Ui, row: Row) {
    let height = ui.text_style_height(&egui::TextStyle::Body);
    if row.fits(ui, egui::vec2(HINT_LEAST_WIDTH, height)) {
        hint_ui(ui, row.hint);
    }
}

/// A playback button as words, or on a phone as a symbol so the row fits one line; true when clicked.
fn control(ui: &mut egui::Ui, row: Row, control: Control, enabled: bool) -> bool {
    let (wide, icon, key, says_why) = control.look();
    let width = look::text_width(ui, wide) + 2.0 * ui.spacing().button_padding.x;
    if !row.fits(ui, egui::vec2(width, look::control_height(ui))) {
        return false;
    }
    let button = if row.compact {
        look::icon_button(ui, icon, enabled)
    } else {
        ui.add_enabled(enabled, egui::Button::new(wide))
    };
    let button = button.on_hover_text(key);
    if says_why { button.on_disabled_reason(key) } else { button }.clicked()
}
