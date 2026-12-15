//! Keyboard shortcuts.

use super::*;

impl App {
    pub(super) fn shortcuts(&mut self, ui: &egui::Ui) {
        // Keys typed into a text field are not shortcuts.
        if ui.ctx().egui_wants_keyboard_input() {
            return;
        }
        // Play takes the arrows and letters; the rest wait until it stops.
        if self.game.is_some() {
            self.play_keys(ui);
            return;
        }
        let pressed = |key| ui.input(|i| i.key_pressed(key) && i.modifiers.is_none());
        let command = |key| ui.input(|i| i.key_pressed(key) && i.modifiers.command);
        if command(egui::Key::I) {
            self.save_image(ui.ctx());
        }
        if command(egui::Key::S) && self.session.as_ref().is_some_and(|s| !s.draft && !s.is_running()) {
            self.save_or_ask();
        }
        for (tool, _, key) in self.tools() {
            if pressed(key) {
                self.tool = tool;
            }
        }
        if pressed(egui::Key::V) {
            self.toggle_view();
        }
        // While a race is shown, the playback keys act on it.
        if let Some(race) = &mut self.race {
            let running = race.is_running();
            if pressed(egui::Key::Space) && running {
                race.paused = !race.paused;
            } else if pressed(egui::Key::Space) {
                self.watch_solve();
            }
            if pressed(egui::Key::R) {
                self.resolve();
                self.stop_recording();
            }
            if pressed(egui::Key::Num0) && !self.view_locked() {
                race_fit(self.race.as_mut());
            }
            return;
        }
        // Space watches, even before there is a maze.
        if pressed(egui::Key::Space) && !self.session.as_ref().is_some_and(Session::is_running) {
            match self.tab {
                Tab::Build if self.build_refusal().is_none() => {
                    self.request_unless_replaceable(ui.ctx(), Discard::Generate(true));
                }
                Tab::Build => {}
                Tab::Solve => self.watch_solve(),
            }
            return;
        }
        let redo = ui.input(|i| i.modifiers.shift);
        let locked = self.view_locked();
        // The lead-in holds the run; stepping would start it early.
        let held = matches!(self.recorder.phase(), recorder::Phase::LeadIn(_));
        if pressed(egui::Key::R) {
            self.stop_recording();
        }
        let Some(session) = &mut self.session else { return };
        if command(egui::Key::Z) {
            if redo {
                session.redo();
            } else {
                session.undo();
            }
        }
        if pressed(egui::Key::Num0) && !locked {
            session.canvas.fit();
        }
        if pressed(egui::Key::R) {
            session.stop();
        }
        if pressed(egui::Key::Period) && !held {
            session.step();
        }
        if pressed(egui::Key::Comma) && !held {
            session.step_back();
        }
        if pressed(egui::Key::Space) {
            session.toggle_pause();
        }
    }
}
