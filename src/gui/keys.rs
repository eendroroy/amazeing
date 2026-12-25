//! Keyboard shortcuts.

use super::*;

/// The playback keys on Snake and Mouse, and what each does to the snake or mouse.
const WALK_KEYS: [(egui::Key, Walk); 4] = [
    (egui::Key::Space, Walk::Pause),
    (egui::Key::Period, Walk::Step),
    (egui::Key::Comma, Walk::Back),
    (egui::Key::R, Walk::Reset),
];

/// Whether a key was pressed with no modifier.
fn pressed(ui: &egui::Ui, key: egui::Key) -> bool {
    ui.input(|i| i.key_pressed(key) && i.modifiers.is_none())
}

/// Whether a key was pressed with the command key.
fn command(ui: &egui::Ui, key: egui::Key) -> bool {
    ui.input(|i| i.key_pressed(key) && i.modifiers.command)
}

impl App {
    pub(super) fn shortcuts(&mut self, ui: &egui::Ui) {
        // Keys typed into a text field are not shortcuts.
        if ui.ctx().egui_wants_keyboard_input() {
            return;
        }
        // Esc closes the open list of statistics, and does nothing else.
        if super::status::list_open(ui.ctx()) && pressed(ui, egui::Key::Escape) {
            super::status::close_list(ui.ctx());
            return;
        }
        // Then it closes settings that lie over the maze, unless a list open in them takes it.
        let escape = pressed(ui, egui::Key::Escape) && !egui::Popup::is_any_open(ui.ctx());
        if escape && self.close_over() {
            return;
        }
        if ui.input(|i| i.key_pressed(egui::Key::B) && i.modifiers.shift_only()) {
            self.toggle_focus();
        }
        // Play takes the arrows and letters; the rest wait until it stops.
        if self.game.is_some() {
            self.play_keys(ui);
            return;
        }
        // Last of all Esc leaves Focus, once a snake has no food for it to take away.
        if escape && self.style.focus && !self.snake_has_food() {
            self.toggle_focus();
            return;
        }
        if self.tab.has_walker() {
            self.walker_keys(ui);
        }
        self.window_keys(ui);
        // While a race is shown, the playback keys act on it.
        if self.race.is_some() {
            self.race_keys(ui);
            return;
        }
        if self.watch_key(ui) {
            return;
        }
        self.session_keys(ui);
    }

    /// Food on Snake, and the playback keys moving the snake or mouse unless a run started from a menu is going.
    fn walker_keys(&mut self, ui: &egui::Ui) {
        let feeds = self.tab == Tab::Snake;
        if feeds && pressed(ui, egui::Key::Escape) {
            self.snake_update(SnakeMsg::ClearFood);
        }
        if feeds && pressed(ui, egui::Key::F) {
            self.snake_update(SnakeMsg::DropRandom);
        }
        if feeds && pressed(ui, egui::Key::C) {
            self.snake_update(SnakeMsg::KeepChanging(!self.snake.keep_changing));
        }
        if !feeds && pressed(ui, egui::Key::T) && self.mouse.run.is_some() && !self.view_locked() {
            self.mouse_update(super::mouse::MouseMsg::Text(!self.mouse.text));
        }
        if !self.session.as_ref().is_some_and(Session::is_running) {
            for (key, walk) in WALK_KEYS {
                if pressed(ui, key) {
                    self.walk(walk);
                }
            }
        }
    }

    /// Saving, the tools, filling the canvas and the settings panel.
    fn window_keys(&mut self, ui: &egui::Ui) {
        if command(ui, egui::Key::I) {
            self.save_image(ui.ctx());
        }
        if command(ui, egui::Key::S) && self.session.as_ref().is_some_and(|s| !s.draft() && !s.is_running()) {
            self.save_or_ask();
        }
        for (tool, _, key) in self.tools() {
            if pressed(ui, key) {
                self.tool = tool;
            }
        }
        if self.tab == Tab::Build && pressed(ui, egui::Key::F) {
            self.fill_canvas(ui.ctx());
        }
        if pressed(ui, egui::Key::B) {
            self.toggle_panel();
        }
        if pressed(ui, egui::Key::V) {
            self.toggle_view();
        }
    }

    /// Pause, watch again, reset and fit, for a race.
    fn race_keys(&mut self, ui: &egui::Ui) {
        let Some(race) = &mut self.race else { return };
        let running = race.is_running();
        if pressed(ui, egui::Key::Space) && running {
            race.paused = !race.paused;
        } else if pressed(ui, egui::Key::Space) {
            self.solve_update(panels::SolveMsg::Watch);
        }
        if pressed(ui, egui::Key::R) {
            self.resolve();
            self.stop_recording();
        }
        if pressed(ui, egui::Key::Num0) && !self.view_locked() {
            race_fit(self.race.as_mut());
        }
    }

    /// Space watches, even before there is a maze; true when it did.
    fn watch_key(&mut self, ui: &egui::Ui) -> bool {
        if !pressed(ui, egui::Key::Space) || self.session.as_ref().is_some_and(Session::is_running) {
            return false;
        }
        match self.tab {
            Tab::Build if self.build_refusal().is_none() => {
                self.build_update(ui.ctx(), panels::BuildMsg::Generate { watch: true });
            }
            Tab::Build => {}
            Tab::Solve => self.solve_update(panels::SolveMsg::Watch),
            Tab::Snake | Tab::Mouse => {}
        }
        true
    }

    /// Undo, fit, floors and the playback keys for the maze shown.
    fn session_keys(&mut self, ui: &egui::Ui) {
        let redo = ui.input(|i| i.modifiers.shift);
        let locked = self.view_locked();
        // The lead-in holds the run; stepping would start it early.
        let held = matches!(self.recorder.phase(), recorder::Phase::LeadIn(_));
        if pressed(ui, egui::Key::R) {
            self.stop_recording();
        }
        // A maze that is not on the canvas is not to change unseen.
        if self.mouse_waits() {
            return;
        }
        let Some(session) = &mut self.session else { return };
        if command(ui, egui::Key::Z) {
            if redo {
                session.redo();
            } else {
                session.undo();
            }
        }
        if pressed(ui, egui::Key::Num0) && !locked {
            session.canvas.fit();
        }
        // One floor at a time, up the stack and back to all of them.
        let floors = session.canvas.maze().floors();
        if floors > 1 && !locked {
            let shown = session.canvas.floor();
            if pressed(ui, egui::Key::PageDown) {
                session
                    .canvas
                    .show_floor(Some(shown.map_or(0, |floor| (floor + 1).min(floors - 1))));
            }
            if pressed(ui, egui::Key::PageUp) {
                session.canvas.show_floor(shown.and_then(|floor| floor.checked_sub(1)));
            }
        }
        if pressed(ui, egui::Key::R) {
            session.stop();
        }
        if pressed(ui, egui::Key::Period) && !held {
            session.step();
        }
        if pressed(ui, egui::Key::Comma) && !held {
            session.step_back();
        }
        if pressed(ui, egui::Key::Space) {
            session.toggle_pause();
        }
    }
}
