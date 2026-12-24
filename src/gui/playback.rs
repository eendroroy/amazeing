//! Playback: the run's buttons and its speed.

use super::reasons::DisabledReason;
use super::text;
use super::*;

impl App {
    /// Whether the primary button acts on cells instead of panning.
    pub(super) fn drags_cells(&self) -> bool {
        self.tool.edits() && !self.build_watched() && self.game.is_none() && !self.tab.has_walker()
    }

    /// The run's buttons and its speed, which takes the rest of the row.
    pub(super) fn playback(&mut self, ui: &mut egui::Ui, buttons: Buttons) {
        let row = Row {
            // The lead-in holds the run, so its playback waits too.
            held: matches!(self.recorder.phase(), recorder::Phase::LeadIn(_)),
            buttons,
        };
        let reset = if self.race.is_some() {
            self.race_controls(ui, row)
        } else if self.tab.has_walker() && !self.session.as_ref().is_some_and(Session::is_running) {
            // On Snake and Mouse the buttons move the snake or mouse, unless a run started from a menu is going.
            self.walker_controls(ui, row);
            false
        } else {
            self.run_controls(ui, row)
        };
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
    }

    /// A watched build or solve's buttons; true when reset.
    fn run_controls(&mut self, ui: &mut egui::Ui, row: Row) -> bool {
        let session = self.session.as_mut();
        let running = session.as_ref().is_some_and(|session| session.is_running());
        let paused = session.as_ref().is_some_and(|session| session.is_paused());
        let back = session.as_ref().is_some_and(|session| session.can_step_back());
        let pause = control(ui, row, Control::Pause { paused }, running && !row.held);
        let back = control(ui, row, Control::Back, back && !row.held);
        let step = control(ui, row, Control::Step, running && paused && !row.held);
        let reset = control(ui, row, Control::Reset, session.is_some());
        speed(ui, row, &mut self.forms.speed);
        let Some(session) = session else { return false };
        if pause {
            session.toggle_pause();
        }
        if back {
            session.step_back();
        }
        if step {
            session.step();
            ui.ctx().request_repaint();
        }
        if reset {
            session.stop();
        }
        reset
    }
}

/// Which playback buttons there is room for.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Buttons {
    All,
    /// Pause alone, as while an upright phone records.
    Pause,
    /// Reset alone, beside the main buttons where both do not fit.
    Reset,
}

/// The playback row, as what goes on it needs to know it.
#[derive(Clone, Copy)]
struct Row {
    /// Whether a recording's lead-in holds the run.
    held: bool,
    buttons: Buttons,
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
    /// Its name, its symbol, its key, and whether an off button says why.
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

/// The speed slider, where the row has room for one; true when moved.
fn speed(ui: &mut egui::Ui, row: Row, speed: &mut f32) -> bool {
    row.buttons == Buttons::All && speed_slider(ui, speed)
}

/// A playback button, where it is one of those shown; true when clicked.
fn control(ui: &mut egui::Ui, row: Row, control: Control, enabled: bool) -> bool {
    let shown = match row.buttons {
        Buttons::All => true,
        Buttons::Pause => matches!(control, Control::Pause { .. }),
        Buttons::Reset => matches!(control, Control::Reset),
    };
    if !shown {
        return false;
    }
    let (name, icon, key, says_why) = control.look();
    let button = look::icon_button(ui, icon, enabled);
    button.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, name));
    let button = button.on_hover_text(key);
    if says_why { button.on_disabled_reason(key) } else { button }.clicked()
}
