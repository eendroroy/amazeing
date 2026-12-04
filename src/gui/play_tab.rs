//! The Play tab: walking a maze, shared codes, fog and best times.

use super::App;
use crate::engine::{FOLLOWERS, Play, SolverKind};
use crate::gui::session::{CATCH_PENALTY, Modes, Session};
use crate::gui::share::{self, Challenge, Recipe};
use eframe::egui;

/// What the Play tab remembers.
pub(super) struct PlayForm {
    pub(super) code: String,
    pub(super) fog: bool,
    pub(super) radius: usize,
    /// Percentage of mud and water in a maze made from the Create settings.
    pub(super) terrain: u8,
    pub(super) keys: usize,
    pub(super) chaser: Option<SolverKind>,
    pub(super) rival: Option<SolverKind>,
    /// Cells the rival walks in a second.
    pub(super) pace: u32,
    /// Whether the finished walk has been counted towards the best times.
    pub(super) recorded: bool,
}

impl Default for PlayForm {
    fn default() -> Self {
        Self {
            code: String::new(),
            fog: false,
            radius: 4,
            terrain: 0,
            keys: 0,
            chaser: None,
            rival: None,
            pace: 3,
            recorded: false,
        }
    }
}

/// What a button on the tab asked for.
enum Ask {
    Daily,
    FromSettings,
    Open,
    Share,
}

/// A combo box choosing a solver, or none.
fn follower(ui: &mut egui::Ui, label: &str, value: &mut Option<SolverKind>) {
    let name = |solver: Option<SolverKind>| solver.map_or("off".to_owned(), |s| s.to_string());
    egui::ComboBox::from_label(label).selected_text(name(*value)).show_ui(ui, |ui| {
        for solver in std::iter::once(None).chain(FOLLOWERS.map(Some)) {
            ui.selectable_value(value, solver, name(solver));
        }
    });
}

/// Times are kept apart for walks under different rules. Racing does not change the walk.
fn best_key(code: &str, modes: Modes) -> String {
    let mut key = share::key(code);
    if modes.keys > 0 {
        key += &format!("-k{}", modes.keys);
    }
    if let Some(solver) = modes.chaser {
        key += &format!("-{solver}");
    }
    key
}

fn today() -> u64 {
    web_time::SystemTime::UNIX_EPOCH.elapsed().map_or(0, |time| time.as_secs()) / 86_400
}

impl App {
    pub(super) fn play_tab(&mut self, ui: &mut egui::Ui) {
        self.record_time();
        let mut ask = None;
        let (year, month, day) = share::date(today());
        if ui.button(format!("Daily maze {year}-{month:02}-{day:02}")).clicked() {
            ask = Some(Ask::Daily);
        }
        if ui.button("New from Create settings").clicked() {
            ask = Some(Ask::FromSettings);
        }
        ui.add(egui::Slider::new(&mut self.play.terrain, 0..=50).suffix("%").text("Terrain"));
        ui.add(
            egui::TextEdit::singleline(&mut self.play.code)
                .hint_text("Code")
                .desired_width(f32::INFINITY),
        );
        let shown = self.session.as_ref().is_some_and(|session| !session.draft);
        let shareable = self
            .session
            .as_ref()
            .is_some_and(|session| session.challenge.is_some() || session.selection.endpoints().is_some());
        ui.horizontal_wrapped(|ui| {
            let filled = !self.play.code.trim().is_empty();
            if ui.add_enabled(filled, egui::Button::new("Open code")).clicked() {
                ask = Some(Ask::Open);
            }
            if ui.add_enabled(shown && shareable, egui::Button::new("Copy code")).clicked() {
                ask = Some(Ask::Share);
            }
        });
        ui.separator();
        ui.checkbox(&mut self.play.fog, "Fog");
        if self.play.fog {
            ui.add(egui::Slider::new(&mut self.play.radius, 1..=20).text("Sight"));
        }
        match ask {
            Some(Ask::Daily) => self.challenge(ui.ctx(), share::daily(today()).code()),
            Some(Ask::FromSettings) => self.challenge_from_settings(ui.ctx()),
            Some(Ask::Open) => self.challenge(ui.ctx(), self.play.code.clone()),
            Some(Ask::Share) => self.share(ui.ctx()),
            None => {}
        }
        self.walk_ui(ui);
    }

    fn modes(&self) -> Modes {
        Modes {
            keys: self.play.keys,
            chaser: self.play.chaser,
            rival: self.play.rival.map(|solver| (solver, self.play.pace)),
        }
    }

    fn modes_ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.add(egui::DragValue::new(&mut self.play.keys).range(0..=10));
            ui.label("Keys to collect");
        });
        follower(ui, "Chaser", &mut self.play.chaser);
        follower(ui, "Race", &mut self.play.rival);
        if self.play.rival.is_some() {
            ui.add(egui::Slider::new(&mut self.play.pace, 1..=20).text("Pace"));
        }
    }

    fn walk_ui(&mut self, ui: &mut egui::Ui) {
        self.modes_ui(ui);
        let modes = self.modes();
        let fog = self.play.fog.then_some(self.play.radius);
        let Some(session) = self.session.as_mut().filter(|session| !session.draft) else {
            ui.weak("Open or generate a maze to play it.");
            return;
        };
        session.set_fog(fog);
        // A walk keeps its rules: changing them ends it.
        if session.modes != modes {
            session.modes = modes;
            if session.play.is_some() {
                session.stop();
            }
        }
        if let Some((started, None)) = session.clock {
            session.rival_after(started.elapsed().as_secs_f64());
        }
        ui.weak("Click the start, Shift-click the goal, then Play.");
        ui.weak("Move by dragging over neighbouring cells, or with the arrow keys.");
        let ready = session.selection.endpoints().is_some();
        ui.horizontal(|ui| {
            let label = if session.play.is_some() { "Restart" } else { "Play" };
            if ui.add_enabled(ready, egui::Button::new(label)).clicked() {
                session.start_play();
                self.play.recorded = false;
            }
            if ui.button("Clear").clicked() {
                session.clear_selection();
            }
        });
        if let Some(play) = &session.play {
            ui.label(if session.canvas.maze.has_terrain() {
                format!("{} moves, cost {}", play.moves, play.cost)
            } else {
                format!("{} moves", play.moves)
            });
        }
        if let Some((started, taken)) = session.clock {
            let caught = session.play.as_ref().map_or(0, |play| play.caught);
            let running = started.elapsed() + CATCH_PENALTY * caught as u32;
            ui.label(format!("{:.1} s", taken.unwrap_or(running).as_secs_f64()));
            if taken.is_none() {
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(100));
            }
        }
        if let Some(play) = session.play.as_ref().filter(|play| !play.keys.is_empty()) {
            ui.label(format!("{} keys left", play.keys.len()));
        }
        if let Some(best) = session
            .challenged()
            .and_then(|code| self.settings.best.get(&best_key(code, modes)))
        {
            ui.label(format!("Best {best:.1} s"));
        }
        if let Some(message) = &session.message {
            ui.label(message);
        }
    }

    /// Counts a finished walk of a shared maze towards its best time.
    pub(super) fn record_time(&mut self) {
        let Some(session) = &self.session else { return };
        // Being caught stops the clock too, but is no time to remember.
        let won = session.play.as_ref().is_some_and(Play::is_won);
        let (true, Some(code), Some((_, Some(taken)))) = (won, session.challenged(), session.clock) else {
            return;
        };
        if std::mem::replace(&mut self.play.recorded, true) {
            return;
        }
        let key = best_key(code, session.modes);
        self.settings.record(&key, taken.as_secs_f64());
        self.keep_settings();
    }

    fn challenge_from_settings(&mut self, ctx: &egui::Context) {
        let options = self.create.next_options();
        let mut form = crate::gui::forms::CreateForm {
            shape: self.create.shape,
            rows: self.create.rows,
            cols: self.create.cols,
            generator: self.create.generator,
            heuristic: self.create.heuristic.clone(),
            direction: self.create.direction.clone(),
            ..Default::default()
        };
        (form.jumble, form.extra_cycles, form.seed) = (options.jumble_factor, options.max_extra_cycles, options.seed);
        (form.braid, form.sparse, form.mix) = (options.braid, options.sparse, options.mix);
        let recipe = Recipe {
            form,
            terrain: self.play.terrain,
        };
        self.challenge(ctx, recipe.code());
    }

    /// Opens the maze of `code`, first asking if that would lose unsaved changes.
    fn challenge(&mut self, ctx: &egui::Context, code: String) {
        // A maze that came from a code can be had again, so it is not worth asking about.
        let replaceable = self
            .session
            .as_ref()
            .is_none_or(|session| !session.unsaved || session.challenge.is_some());
        if replaceable {
            self.open_challenge(&code);
        } else {
            self.request(ctx, super::Discard::Challenge(code));
        }
    }

    pub(super) fn open_challenge(&mut self, code: &str) {
        match share::open_code(code) {
            Ok(Challenge { code, maze, start, goal }) => {
                let name = format!("maze_{}_{}_{}.maze", maze.rows(), maze.cols(), maze.unit_shape);
                self.save_as = std::path::Path::new(&self.folder).join(name).display().to_string();
                self.play.code.clone_from(&code);
                self.play.recorded = false;
                self.session = Some(Session::challenge(maze, code, start, goal, &self.scheme));
                self.race = None;
                self.overwrite = None;
                self.error = None;
            }
            Err(error) => self.error = Some(error),
        }
    }

    /// Puts the code of the maze in the box and on the clipboard.
    fn share(&mut self, ctx: &egui::Context) {
        let Some(session) = &mut self.session else { return };
        if session.challenged().is_none()
            && let Some((start, goal)) = session.selection.endpoints()
        {
            let code = share::drawn_code(&session.canvas.maze, start, goal);
            session.challenge = Some((code, start, goal));
            self.play.recorded = false;
        }
        let Some((code, ..)) = &session.challenge else { return };
        self.play.code.clone_from(code);
        ctx.copy_text(code.clone());
        self.notice = Some("Code copied.".to_owned());
    }
}
