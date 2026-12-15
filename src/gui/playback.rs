//! The playback row: run buttons, speed and messages.

use super::*;

impl App {
    /// Whether the primary button acts on cells instead of panning.
    pub(super) fn drags_cells(&self) -> bool {
        self.tool.edits() && !self.build_watched() && self.game.is_none()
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
                    ("Resume", look::Icon::Play)
                } else {
                    ("Pause", look::Icon::Pause)
                };
                if press(ui, pause.0, pause.1, race.is_running() && !held)
                    .on_hover_text(KEY_PAUSE)
                    .on_disabled_hover_text(KEY_PAUSE)
                    .clicked()
                {
                    race.paused = !race.paused;
                }
                let pressed = press(ui, "Reset", look::Icon::Reset, true).on_hover_text(KEY_RESET).clicked();
                speed_slider(ui, &mut self.forms.speed, compact);
                if pressed {
                    reset = true;
                    self.resolve();
                }
                hint_ui(ui, hint);
                return;
            }
            let Some(session) = &mut self.session else {
                hint_ui(ui, hint);
                return;
            };
            let running = session.is_running();
            let pause = if session.is_paused() {
                ("Resume", look::Icon::Play)
            } else {
                ("Pause", look::Icon::Pause)
            };
            if press(ui, pause.0, pause.1, running && !held)
                .on_hover_text(KEY_PAUSE)
                .on_disabled_hover_text(KEY_PAUSE)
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
            let back = press(ui, "< Back", look::Icon::Back, session.can_step_back() && !held);
            if back.on_hover_text(KEY_BACK).on_disabled_hover_text(KEY_BACK).clicked() {
                session.step_back();
            }
            let step = press(ui, "Step >", look::Icon::Step, stepping);
            if step.on_hover_text(KEY_STEP).on_disabled_hover_text(KEY_STEP).clicked() {
                session.step();
                ui.ctx().request_repaint();
            }
            if press(ui, "Reset", look::Icon::Reset, true).on_hover_text(KEY_RESET).clicked() {
                session.stop();
                reset = true;
            }
            speed_slider(ui, &mut self.forms.speed, compact);
            if compact {
                return;
            }
            if session.view.steps > 0 {
                ui.weak(status::clock(session.view.watched))
                    .on_hover_text("How long the run has been watched, pauses left out");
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
