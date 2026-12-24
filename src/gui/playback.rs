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
    pub(super) fn bottom_rows(&mut self, ui: &mut egui::Ui) -> egui::Rect {
        // Nothing in the status row is tapped, so it needs no gap for a finger.
        ui.spacing_mut().item_spacing.y = ui.spacing().item_spacing.y.min(4.0);
        self.playback(ui);
        let size = egui::vec2(ui.available_width(), STATUS_ROW);
        ui.allocate_space(size).1
    }

    pub(super) fn playback(&mut self, ui: &mut egui::Ui) {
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
        let hint = (!compact).then_some(hint);
        // The lead-in holds the run, so its playback waits too.
        let held = matches!(self.recorder.phase(), recorder::Phase::LeadIn(_));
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
                self.race_controls(ui, held, hint)
            } else if self.tab.has_walker() && !self.session.as_ref().is_some_and(Session::is_running) {
                // On Snake and Mouse the buttons move the snake or mouse, unless a run started from a menu is going.
                self.walker_controls(ui, held, hint);
                false
            } else {
                self.run_controls(ui, held, hint)
            };
        });
        // Reset ends a recording as Stop does.
        if reset {
            self.stop_recording();
        }
    }

    /// A race's buttons: pause and reset; true when reset.
    fn race_controls(&mut self, ui: &mut egui::Ui, held: bool, hint: Option<&str>) -> bool {
        let compact = self.style.layout.compact();
        let Some(race) = &mut self.race else { return false };
        if control(ui, compact, Control::Pause { paused: race.paused }, race.is_running() && !held) {
            race.paused = !race.paused;
        }
        let pressed = control(ui, compact, Control::Reset, true);
        speed_slider(ui, &mut self.forms.speed, compact);
        if pressed {
            self.resolve();
        }
        hint_ui(ui, hint);
        pressed
    }

    /// The snake's or mouse's buttons: pause, back, step and reset.
    fn walker_controls(&mut self, ui: &mut egui::Ui, held: bool, hint: Option<&str>) {
        let compact = self.style.layout.compact();
        let ready = self.walker_ready();
        let started = self.walker_started();
        let paused = self.walker_paused();
        if control(ui, compact, Control::Pause { paused }, started && !held) {
            self.walk(Walk::Pause);
        }
        if control(ui, compact, Control::Back, self.can_step_walker_back() && !held) {
            self.walk(Walk::Back);
        }
        if control(ui, compact, Control::Step, started && paused && !held) {
            self.walk(Walk::Step);
            ui.ctx().request_repaint();
        }
        if control(ui, compact, Control::Reset, ready) {
            self.walk(Walk::Reset);
        }
        let mut speed = self.walker_speed();
        if speed_slider(ui, &mut speed, compact) {
            self.walk(Walk::Speed(speed));
        }
        hint_ui(ui, hint);
    }

    /// A watched build or solve's buttons, then its time and message; true when reset.
    fn run_controls(&mut self, ui: &mut egui::Ui, held: bool, hint: Option<&str>) -> bool {
        let compact = self.style.layout.compact();
        // A phone recording needs the room for Stop, Abort and the time.
        let recording = compact && self.recorder.is_recording();
        let Some(session) = &mut self.session else {
            hint_ui(ui, hint);
            return false;
        };
        let running = session.is_running();
        if control(ui, compact, Control::Pause { paused: session.is_paused() }, running && !held) {
            session.toggle_pause();
        }
        let stepping = running && session.is_paused() && !held;
        if recording {
            return false;
        }
        if control(ui, compact, Control::Back, session.can_step_back() && !held) {
            session.step_back();
        }
        if control(ui, compact, Control::Step, stepping) {
            session.step();
            ui.ctx().request_repaint();
        }
        let reset = control(ui, compact, Control::Reset, true);
        if reset {
            session.stop();
        }
        speed_slider(ui, &mut self.forms.speed, compact);
        if compact {
            return reset;
        }
        if session.view.steps > 0 {
            ui.weak(status::clock(session.view.watched)).on_hover_text(text::watched_hint());
        }
        if let Some(message) = &session.message {
            ui.label(message);
        }
        hint_ui(ui, hint);
        reset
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

/// A playback button as words, or on a phone as a symbol so the row fits one line; true when clicked.
fn control(ui: &mut egui::Ui, compact: bool, control: Control, enabled: bool) -> bool {
    let (wide, icon, key, says_why) = control.look();
    let button = if compact {
        look::icon_button(ui, icon, enabled)
    } else {
        ui.add_enabled(enabled, egui::Button::new(wide))
    };
    let button = button.on_hover_text(key);
    if says_why { button.on_disabled_reason(key) } else { button }.clicked()
}
