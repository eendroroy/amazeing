//! The Play tab: walking a maze, shared codes, fog and best times.

use super::App;
use super::menus::Window;
use super::panels::primary;
use crate::engine::{FOLLOWERS, Play, SolverKind};
use crate::gui::session::{CATCH_PENALTY, Modes, Session};
use crate::gui::share::{self, Challenge, Recipe};
use eframe::egui;

/// What the Play tab remembers.
pub(super) struct PlayForm {
    pub(super) code: String,
    pub(super) fog: bool,
    pub(super) radius: usize,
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
    This,
    Daily,
    FromSettings,
    Code,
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
        let (year, month, day) = share::date(today());
        let challenge = self.session.as_ref().is_some_and(|session| session.game.challenge.is_some());
        let mut ask = None;
        ui.label("Maze");
        ui.horizontal_wrapped(|ui| {
            if ui.selectable_label(!challenge, "This one").clicked() {
                ask = Some(Ask::This);
            }
            if ui.button("Random").on_hover_text("From the Build settings").clicked() {
                ask = Some(Ask::FromSettings);
            }
            if ui
                .button("Daily")
                .on_hover_text(format!("{year}-{month:02}-{day:02}"))
                .clicked()
            {
                ask = Some(Ask::Daily);
            }
            if ui.button("Code…").clicked() {
                ask = Some(Ask::Code);
            }
        });
        match ask {
            Some(Ask::Daily) => self.challenge(ui.ctx(), share::daily(today()).code()),
            Some(Ask::FromSettings) => self.challenge_from_settings(ui.ctx()),
            Some(Ask::Code) => self.window = Some(Window::Code),
            Some(Ask::This) => {
                if let Some(session) = &mut self.session {
                    session.pick_challenge_ends();
                }
            }
            None => {}
        }
        egui::CollapsingHeader::new("Rules").show(ui, |ui| {
            ui.checkbox(&mut self.forms.play.fog, "Fog");
            if self.forms.play.fog {
                ui.add(egui::Slider::new(&mut self.forms.play.radius, 1..=20).text("Sight"));
            }
            self.modes_ui(ui);
        });
        ui.separator();
        self.walk_ui(ui);
    }

    pub(super) fn play_actions(&mut self, ui: &mut egui::Ui) {
        let shown = self.session.as_ref().filter(|session| !session.draft);
        let ready = shown.is_some_and(|session| session.selection.endpoints().is_some());
        let shareable = shown.is_some_and(|session| session.game.challenge.is_some()) || ready;
        let label = if self.session.as_ref().is_some_and(|s| s.game.play.is_some()) {
            "Restart"
        } else {
            "Start"
        };
        let mut share = false;
        ui.horizontal(|ui| {
            let start = ui.add_enabled(ready, primary(label));
            if start.on_disabled_hover_text("Set a start and a goal first").clicked()
                && let Some(session) = &mut self.session
            {
                session.start_play();
                self.forms.play.recorded = false;
            }
            share = ui
                .add_enabled(shareable, egui::Button::new("Share code").min_size(egui::vec2(0.0, 32.0)))
                .clicked();
        });
        if share {
            self.share(ui.ctx());
        }
    }

    pub(super) fn modes(&self) -> Modes {
        Modes {
            keys: self.forms.play.keys,
            chaser: self.forms.play.chaser,
            rival: self.forms.play.rival.map(|solver| (solver, self.forms.play.pace)),
        }
    }

    fn modes_ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.add(egui::DragValue::new(&mut self.forms.play.keys).range(0..=10));
            ui.label("Keys to collect");
        });
        follower(ui, "Chaser", &mut self.forms.play.chaser);
        follower(ui, "Opponent", &mut self.forms.play.rival);
        if self.forms.play.rival.is_some() {
            ui.add(egui::Slider::new(&mut self.forms.play.pace, 1..=20).text("Pace"));
        }
    }

    fn walk_ui(&mut self, ui: &mut egui::Ui) {
        let modes = self.modes();
        let fog = self.forms.play.fog.then_some(self.forms.play.radius);
        let Some(session) = self.session.as_mut().filter(|session| !session.draft) else {
            ui.weak("Open or generate a maze to play it.");
            return;
        };
        session.set_fog(fog);
        // A walk keeps its rules: changing them ends it.
        if session.game.modes != modes {
            session.game.modes = modes;
            if session.game.play.is_some() {
                session.stop();
            }
        }
        if let Some((started, None)) = session.game.clock {
            session.rival_after(started.elapsed().as_secs_f64());
        }
        if session.selection.endpoints().is_none() {
            ui.weak("Set a start and a goal with the tools beside the maze.");
        }
        if let Some(play) = &session.game.play {
            ui.label(if session.canvas.maze.has_terrain() {
                format!("{} moves, cost {}", play.moves, play.cost)
            } else {
                format!("{} moves", play.moves)
            });
        }
        if let Some((started, taken)) = session.game.clock {
            let caught = session.game.play.as_ref().map_or(0, |play| play.caught);
            let running = started.elapsed() + CATCH_PENALTY * caught as u32;
            ui.label(format!("{:.1} s", taken.unwrap_or(running).as_secs_f64()));
            if taken.is_none() {
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(100));
            }
        }
        if let Some(play) = session.game.play.as_ref().filter(|play| !play.keys.is_empty()) {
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
        let won = session.game.play.as_ref().is_some_and(Play::is_won);
        let (true, Some(code), Some((_, Some(taken)))) = (won, session.challenged(), session.game.clock) else {
            return;
        };
        if std::mem::replace(&mut self.forms.play.recorded, true) {
            return;
        }
        let key = best_key(code, session.game.modes);
        self.settings.record(&key, taken.as_secs_f64());
        self.keep_settings();
    }

    fn challenge_from_settings(&mut self, ctx: &egui::Context) {
        let options = self.forms.create.next_options();
        let mut form = crate::gui::forms::CreateForm {
            shape: self.forms.create.shape,
            rows: self.forms.create.rows,
            cols: self.forms.create.cols,
            generator: self.forms.create.generator,
            heuristic: self.forms.create.heuristic.clone(),
            direction: self.forms.create.direction.clone(),
            ..Default::default()
        };
        (form.jumble, form.extra_cycles, form.seed) = (options.jumble_factor, options.max_extra_cycles, options.seed);
        (form.braid, form.sparse, form.mix) = (options.braid, options.sparse, options.mix);
        form.terrain = options.terrain;
        self.challenge(ctx, Recipe { form }.code());
    }

    /// Opens the maze of `code`, first asking if that would lose unsaved changes.
    pub(super) fn challenge(&mut self, ctx: &egui::Context, code: String) {
        // A maze that came from a code can be had again, so it is not worth asking about.
        let replaceable = self
            .session
            .as_ref()
            .is_none_or(|session| !session.unsaved || session.game.challenge.is_some());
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
                self.library.save_as = std::path::Path::new(&self.library.folder).join(name).display().to_string();
                self.forms.play.code.clone_from(&code);
                self.forms.play.recorded = false;
                self.session = Some(Session::challenge(maze, code, start, goal, &self.style.scheme));
                self.race = None;
                self.library.overwrite = None;
                self.prompts.error = None;
            }
            Err(error) => self.prompts.error = Some(error),
        }
    }

    /// Puts the code of the maze in the box and on the clipboard.
    fn share(&mut self, ctx: &egui::Context) {
        let Some(session) = &mut self.session else { return };
        if session.challenged().is_none()
            && let Some((start, goal)) = session.selection.endpoints()
        {
            let code = share::drawn_code(&session.canvas.maze, start, goal);
            session.game.challenge = Some((code, start, goal));
            self.forms.play.recorded = false;
        }
        let Some((code, ..)) = &session.game.challenge else { return };
        self.forms.play.code.clone_from(code);
        ctx.copy_text(code.clone());
        self.prompts.notice = Some("Code copied.".to_owned());
    }
}
