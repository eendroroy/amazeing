//! The playback row: run buttons, speed and messages.

use super::reasons::DisabledReason;
use super::text;
use super::*;

impl App {
    /// Whether the primary button acts on cells instead of panning.
    pub(super) fn drags_cells(&self) -> bool {
        self.tool.edits() && !self.build_watched() && self.game.is_none() && self.tab != Tab::Snake
    }

    /// Pause, step, reset and speed, then the step count and any message. Wraps onto more lines
    /// when the window is narrow.
    /// The playback row, and the room under it for the status row, which is filled later.
    pub(super) fn bottom_rows(&mut self, ui: &mut egui::Ui) -> egui::Rect {
        self.playback(ui);
        let size = egui::vec2(ui.available_width(), ui.spacing().interact_size.y);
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
        // A phone's buttons are symbols, so the row fits one line.
        let press = |ui: &mut egui::Ui, wide: &str, icon: look::Icon, enabled: bool| {
            if compact {
                look::icon_button(ui, icon, enabled)
            } else {
                ui.add_enabled(enabled, egui::Button::new(wide))
            }
        };
        // The lead-in holds the run, so its playback waits too.
        let held = matches!(self.recorder.phase(), recorder::Phase::LeadIn(_));
        let mut reset = false;
        let row = |ui: &mut egui::Ui, add: &mut dyn FnMut(&mut egui::Ui)| {
            if compact {
                // One height whatever the row holds, so the maze, and a video's frame, never move.
                let size = egui::vec2(ui.available_width(), PHONE_ROW);
                let layout = egui::Layout::left_to_right(egui::Align::Center);
                ui.allocate_ui_with_layout(size, layout, |ui| {
                    ui.set_min_height(PHONE_ROW);
                    add(ui);
                });
            } else {
                ui.horizontal_wrapped(|ui| add(ui));
            }
        };
        row(ui, &mut |ui| {
            self.recorder_controls(ui);
            if let Some(race) = &mut self.race {
                let pause = if race.paused {
                    (text::resume(), look::Icon::Play)
                } else {
                    (text::pause(), look::Icon::Pause)
                };
                if press(ui, pause.0, pause.1, race.is_running() && !held)
                    .on_hover_text(text::key_pause())
                    .on_disabled_reason(text::key_pause())
                    .clicked()
                {
                    race.paused = !race.paused;
                }
                let pressed = press(ui, text::reset(), look::Icon::Reset, true)
                    .on_hover_text(text::key_reset())
                    .clicked();
                speed_slider(ui, &mut self.forms.speed, compact);
                if pressed {
                    reset = true;
                    self.resolve();
                }
                hint_ui(ui, hint);
                return;
            }
            // On Snake the buttons move the snake, unless a run started from a menu is going.
            if self.tab == Tab::Snake && !self.session.as_ref().is_some_and(Session::is_running) {
                let ready = self.snake.run.is_some();
                let started = self.snake_started();
                let pause = if self.snake.paused {
                    (text::resume(), look::Icon::Play)
                } else {
                    (text::pause(), look::Icon::Pause)
                };
                if press(ui, pause.0, pause.1, started && !held)
                    .on_hover_text(text::key_pause())
                    .on_disabled_reason(text::key_pause())
                    .clicked()
                {
                    self.toggle_snake_pause();
                }
                if press(ui, text::back(), look::Icon::Back, self.can_step_snake_back() && !held)
                    .on_hover_text(text::key_back())
                    .on_disabled_reason(text::key_back())
                    .clicked()
                {
                    self.step_snake_back();
                }
                if press(ui, text::step(), look::Icon::Step, started && self.snake.paused && !held)
                    .on_hover_text(text::key_step())
                    .on_disabled_reason(text::key_step())
                    .clicked()
                {
                    self.step_snake();
                    ui.ctx().request_repaint();
                }
                if press(ui, text::reset(), look::Icon::Reset, ready)
                    .on_hover_text(text::key_reset())
                    .clicked()
                {
                    self.reset_snake();
                }
                speed_slider(ui, &mut self.snake.speed, compact);
                hint_ui(ui, hint);
                return;
            }
            let Some(session) = &mut self.session else {
                hint_ui(ui, hint);
                return;
            };
            let running = session.is_running();
            let pause = if session.is_paused() {
                (text::resume(), look::Icon::Play)
            } else {
                (text::pause(), look::Icon::Pause)
            };
            if press(ui, pause.0, pause.1, running && !held)
                .on_hover_text(text::key_pause())
                .on_disabled_reason(text::key_pause())
                .clicked()
            {
                session.toggle_pause();
            }
            // A phone recording needs the room for Stop, Abort and the time.
            let recording = compact && self.recorder.is_recording();
            let stepping = running && session.is_paused() && !held;
            if recording {
                return;
            }
            let back = press(ui, text::back(), look::Icon::Back, session.can_step_back() && !held);
            if back
                .on_hover_text(text::key_back())
                .on_disabled_reason(text::key_back())
                .clicked()
            {
                session.step_back();
            }
            let step = press(ui, text::step(), look::Icon::Step, stepping);
            if step
                .on_hover_text(text::key_step())
                .on_disabled_reason(text::key_step())
                .clicked()
            {
                session.step();
                ui.ctx().request_repaint();
            }
            if press(ui, text::reset(), look::Icon::Reset, true)
                .on_hover_text(text::key_reset())
                .clicked()
            {
                session.stop();
                reset = true;
            }
            speed_slider(ui, &mut self.forms.speed, compact);
            if compact {
                return;
            }
            if session.view.steps > 0 {
                ui.weak(status::clock(session.view.watched)).on_hover_text(text::watched_hint());
            }
            if let Some(message) = &session.message {
                ui.label(message);
            }
            hint_ui(ui, hint);
        });
        // Reset ends a recording as Stop does.
        if reset {
            self.stop_recording();
        }
    }
}
