//! Play: walk the maze from the start to the goal by keys, clicks or taps, against the clock.

use super::{App, Tab, look};
use crate::engine::{HINT_COST, Mark, Play};
use crate::maze::Node;
use eframe::egui;

/// A game in progress, or just won.
pub(super) struct Game {
    pub(super) play: Play,
    /// The maze as it was when play began; play ends if it changes.
    cells: Vec<Vec<i8>>,
    /// On the app's clock, in seconds.
    started: f64,
    now: f64,
    finished: Option<f64>,
    pub(super) fog: bool,
    /// The cell a hint pointed to, shown until the next step.
    hint: Option<Node>,
    /// The maze code the best results are kept under; none for a maze without one.
    code: Option<String>,
    /// Whether this win beat the kept best.
    record: bool,
}

impl Game {
    pub(super) fn seconds(&self) -> f64 {
        self.finished.unwrap_or(self.now) - self.started
    }
}

/// The best walk of one maze, kept between runs.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub(super) struct Best {
    pub(super) seconds: f32,
    pub(super) score: f32,
}

impl Best {
    /// Better than `other`: a higher score, then less time.
    fn beats(&self, other: &Best) -> bool {
        (self.score, -self.seconds) > (other.score, -other.seconds)
    }
}

/// The direction of the arrow and WASD keys held, as an angle (y down), if any.
fn direction(input: &egui::InputState) -> Option<f32> {
    use egui::Key::*;
    let pressed = |keys: [egui::Key; 2]| keys.iter().any(|&key| input.key_pressed(key));
    let down = |keys: [egui::Key; 2]| keys.iter().any(|&key| input.key_down(key));
    let ways = [
        ([ArrowRight, D], (1.0, 0.0)),
        ([ArrowDown, S], (0.0, 1.0)),
        ([ArrowLeft, A], (-1.0, 0.0)),
        ([ArrowUp, W], (0.0, -1.0)),
    ];
    if !ways.iter().any(|(keys, _)| pressed(*keys)) {
        return None;
    }
    // A key pressed with another held goes between them, for shapes with slanted neighbours.
    let (x, y) = ways
        .iter()
        .filter(|(keys, _)| down(*keys) || pressed(*keys))
        .fold((0.0f32, 0.0f32), |sum, (_, way)| (sum.0 + way.0, sum.1 + way.1));
    (x != 0.0 || y != 0.0).then(|| y.atan2(x))
}

impl App {
    /// Why play cannot start now, if it cannot.
    pub(super) fn play_refusal(&self) -> Option<&'static str> {
        let session = self.session.as_ref()?;
        if session.draft {
            Some("Make the maze first")
        } else if session.is_running() || self.build_watched() {
            Some("Wait for the run to finish")
        } else if session.selection.endpoints().is_none() {
            Some("Set a start and a goal first")
        } else {
            None
        }
    }

    pub(super) fn start_play(&mut self, now: f64) {
        if self.play_refusal().is_some() {
            return;
        }
        self.race = None;
        self.route_asked = false;
        let code = self.maze_code().map(str::to_owned);
        let Some(session) = &mut self.session else { return };
        let Some((start, goal)) = session.selection.endpoints() else { return };
        match Play::new(&session.canvas.maze, start, goal) {
            Ok(play) => {
                session.stop();
                self.game = Some(Game {
                    play,
                    cells: session.canvas.maze.data.clone(),
                    started: now,
                    now,
                    finished: None,
                    fog: false,
                    hint: None,
                    code,
                    record: false,
                });
                self.paint_play();
            }
            Err(error) => self.prompts.error = Some(error),
        }
    }

    pub(super) fn stop_play(&mut self) {
        if self.game.take().is_some()
            && let Some(session) = &mut self.session
        {
            session.stop();
        }
    }

    /// Ends play once the maze, its ends or the tab change under it; keeps the clock.
    pub(super) fn tick_play(&mut self, now: f64) {
        let Some(game) = &mut self.game else { return };
        let same = self.tab == Tab::Solve
            && self.race.is_none()
            && self.session.as_ref().is_some_and(|session| {
                !session.is_running()
                    && session.canvas.maze.data == game.cells
                    && session.selection.endpoints().map(|(_, goal)| goal) == Some(game.play.goal())
            });
        if !same {
            self.game = None;
            return;
        }
        game.now = now;
    }

    /// The keys of play; all others wait until play stops.
    pub(super) fn play_keys(&mut self, ui: &egui::Ui) {
        let pressed = |key| ui.input(|i| i.key_pressed(key) && i.modifiers.is_none());
        if pressed(egui::Key::Escape) {
            self.stop_play();
            return;
        }
        if pressed(egui::Key::H) {
            self.play_hint();
        }
        if pressed(egui::Key::F) {
            self.toggle_fog();
        }
        if pressed(egui::Key::N) {
            self.start_play(ui.input(|i| i.time));
        }
        if let Some(angle) = ui.input(direction) {
            self.play_step(|play, maze| play.step_toward(maze, angle));
        }
        if pressed(egui::Key::Enter) {
            self.play_step(|play, maze| play.climb(maze));
        }
    }

    /// A click or tap on a cell next to the player steps there.
    pub(super) fn play_click(&mut self, (row, col): (usize, usize)) {
        let Some(node) = self.session.as_ref().and_then(|session| session.canvas.node(row, col)) else {
            return;
        };
        self.play_step(|play, maze| play.step_to(maze, node));
    }

    fn play_step(&mut self, step: impl FnOnce(&mut Play, &crate::maze::Maze) -> bool) {
        let (Some(game), Some(session)) = (&mut self.game, &self.session) else {
            return;
        };
        if !step(&mut game.play, &session.canvas.maze) {
            return;
        }
        // One floor shown follows the player up and down the stairs.
        if let Some(session) = &mut self.session
            && session.canvas.floor().is_some()
        {
            let floor = session.canvas.maze.floor_of(game.play.position());
            session.canvas.show_floor(Some(floor));
        }
        game.hint = None;
        if game.play.won() {
            game.finished = Some(game.now);
            self.keep_best();
        }
        self.paint_play();
    }

    pub(super) fn play_hint(&mut self) {
        let (Some(game), Some(session)) = (&mut self.game, &self.session) else {
            return;
        };
        if let Some(next) = game.play.hint(&session.canvas.maze) {
            game.hint = Some(next);
            self.paint_play();
        }
    }

    pub(super) fn toggle_fog(&mut self) {
        if let Some(game) = &mut self.game {
            game.fog = !game.fog;
            self.paint_play();
        }
    }

    /// Keeps a won game's result if it beats the best for its maze code.
    fn keep_best(&mut self) {
        let Some(game) = &mut self.game else { return };
        let Some(code) = &game.code else { return };
        let result = Best {
            seconds: game.seconds() as f32,
            score: game.play.score() as f32,
        };
        let kept = self.settings.best.get(code);
        if kept.is_none_or(|kept| result.beats(kept)) {
            game.record = kept.is_some();
            self.settings.best.insert(code.clone(), result);
            // A browser never closes the app, so it keeps the result at once.
            #[cfg(target_arch = "wasm32")]
            if let Err(error) = super::settings::store(&self.current_settings()) {
                self.prompts.error = Some(error);
            }
        }
    }

    /// Shows the trail, the player, a hint and the fog on the canvas.
    fn paint_play(&mut self) {
        let (Some(game), Some(session)) = (&self.game, &mut self.session) else {
            return;
        };
        session.stop();
        let maze = &session.canvas.maze;
        let mut marks: Vec<(Node, Mark)> = vec![];
        if game.fog {
            let sight = game.play.in_sight(maze);
            marks.extend(
                (0..maze.rows())
                    .flat_map(|row| (0..maze.cols()).map(move |col| (row, col)))
                    .filter(|&(row, col)| !sight[row * maze.cols() + col])
                    .filter_map(|(row, col)| session.canvas.node(row, col))
                    .map(|node| (node, Mark::Block)),
            );
        }
        marks.extend(game.play.visited().map(|node| (node, Mark::Path)));
        marks.extend(game.hint.map(|node| (node, Mark::BestPath)));
        marks.push((game.play.position(), Mark::Source));
        marks.push((game.play.goal(), Mark::Destination));
        session.canvas.apply(&marks);
    }

    /// The panel that stands in for the Solve form while playing.
    pub(super) fn play_panel(&mut self, ui: &mut egui::Ui) {
        let Some(game) = &self.game else { return };
        let play = &game.play;
        ui.label(if play.won() {
            "Reached the goal."
        } else {
            "Walk from the start to the goal: arrow keys or WASD, or click a cell next to you."
        });
        ui.add_space(6.0);
        egui::Grid::new("play stats").num_columns(2).show(ui, |ui| {
            let mut row = |name: &str, value: String| {
                ui.label(name);
                ui.label(value);
                ui.end_row();
            };
            row("Time", super::status::clock(game.seconds() as f32));
            row("Moves", play.moves.to_string());
            row("Shortest", play.optimal.to_string());
            row("Hints", play.hints.to_string());
            if play.moves > 0 {
                row("Score", format!("{:.0}%", 100.0 * play.score()));
            }
            if let Some(best) = game.code.as_ref().and_then(|code| self.settings.best.get(code)) {
                row("Best", format!("{:.0}% in {}", 100.0 * best.score, super::status::clock(best.seconds)));
            }
        });
        if game.record {
            ui.strong("A new best for this maze.");
        } else if game.code.is_none() {
            ui.weak("Only mazes with a maze code keep a best.");
        }
        ui.add_space(6.0);
        let mut fog = game.fog;
        if ui
            .checkbox(&mut fog, "Fog")
            .on_hover_text("See only where you have been and next to it (F)")
            .changed()
        {
            self.toggle_fog();
        }
        ui.weak(format!("H shows the next cell and counts as {HINT_COST} moves. N starts again, Esc stops."));
    }

    /// Hint, Again and Stop, in place of Solve, Watch and Play while playing.
    pub(super) fn play_actions(&mut self, ui: &mut egui::Ui, height: f32) {
        let scheme = self.style.scheme.clone();
        if self.game.is_some() {
            let (mut stop, mut hint, mut again) = (false, false, false);
            ui.horizontal(|ui| {
                let third = (ui.available_width() - 2.0 * ui.spacing().item_spacing.x) / 3.0;
                let size = egui::vec2(third, height);
                hint = look::button(ui, &scheme, "Hint", false, true, size)
                    .on_hover_text("Show the next cell (H)")
                    .clicked();
                again = look::button(ui, &scheme, "Again", false, true, size)
                    .on_hover_text("Start again (N)")
                    .clicked();
                stop = look::button(ui, &scheme, "Stop", true, true, size)
                    .on_hover_text("Stop playing (Esc)")
                    .clicked();
            });
            if hint {
                self.play_hint();
            }
            if again {
                self.start_play(ui.input(|i| i.time));
            }
            if stop {
                self.stop_play();
            }
        }
    }

    /// **Play**, beside Solve and Watch.
    pub(super) fn play_button(&mut self, ui: &mut egui::Ui, size: egui::Vec2) {
        let refusal = self.play_refusal();
        let enabled = self.session.is_some() && refusal.is_none();
        let button = look::button(ui, &self.style.scheme, "Play", false, enabled, size)
            .on_hover_text("Walk the maze yourself, against the clock")
            .on_disabled_hover_text(refusal.unwrap_or("Open or make a maze first"));
        if button.clicked() {
            self.start_play(ui.input(|i| i.time));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Launch, Options, settings};
    use super::*;
    use crate::maze::UnitShape;

    fn app() -> App {
        let options = Options {
            maze: None,
            scheme: None,
            launch: Launch::Open,
        };
        App::new(options, settings::Settings::default())
    }

    /// A made square maze on Solve, ends picked far apart.
    fn ready() -> App {
        let mut app = app();
        (app.forms.create.shape, app.forms.create.rows, app.forms.create.cols) = (UnitShape::Square, 9, 9);
        (app.forms.create.seed, app.forms.create.keep_seed) = (4, true);
        app.new_grid();
        app.pick_end((0, 0), false);
        app.generate_maze(false);
        app.tab = Tab::Solve;
        app.enter_tab();
        app
    }

    fn walk_by_hints(app: &mut App) {
        while app.game.as_ref().is_some_and(|game| !game.play.won()) {
            let next = app
                .game
                .as_ref()
                .unwrap()
                .play
                .clone()
                .hint(&app.session().canvas.maze)
                .unwrap();
            app.play_click((next.row, next.col));
        }
    }

    #[test]
    fn play_needs_a_made_maze_and_both_ends() {
        let mut app = app();
        (app.forms.create.rows, app.forms.create.cols) = (7, 7);
        app.new_grid();
        assert_eq!(app.play_refusal(), Some("Make the maze first"));
        app.start_play(0.0);
        assert!(app.game.is_none());
        let app = ready();
        assert_eq!(app.play_refusal(), None);
    }

    #[test]
    fn walking_to_the_goal_wins_keeps_the_best_and_leaves_the_maze_alone() {
        let mut app = ready();
        let before = app.session().canvas.maze.data.clone();
        let ends = app.session().selection.endpoints();
        let unsaved = app.session().unsaved;
        let code = app.maze_code().unwrap().to_owned();
        app.start_play(10.0);
        assert!(app.game.is_some());
        app.tick_play(12.5);
        walk_by_hints(&mut app);
        let game = app.game.as_ref().unwrap();
        assert!(game.play.won());
        assert_eq!(game.seconds(), 2.5);
        assert_eq!(game.play.moves, game.play.optimal);
        let best = app.settings.best[&code];
        assert_eq!((best.seconds, best.score), (2.5, 1.0));
        assert!(app.current_settings().best.contains_key(&code), "kept between runs");

        let session = app.session();
        assert_eq!(session.canvas.maze.data, before);
        assert_eq!(session.selection.endpoints(), ends);
        assert_eq!(session.unsaved, unsaved);

        // A slower walk is not kept.
        app.start_play(20.0);
        app.tick_play(30.0);
        walk_by_hints(&mut app);
        assert_eq!(app.settings.best[&code].seconds, 2.5);
        assert!(!app.game.as_ref().unwrap().record);
        app.stop_play();
        assert!(app.game.is_none());
        assert!(
            app.session
                .as_ref()
                .unwrap()
                .canvas
                .marks()
                .iter()
                .all(|mark| !matches!(mark, Some(Mark::Path)))
        );
    }

    #[test]
    fn hints_and_fog_mark_the_canvas() {
        let mut app = ready();
        app.start_play(0.0);
        app.play_hint();
        let marks = app.session().canvas.marks();
        assert_eq!(marks.iter().filter(|mark| **mark == Some(Mark::BestPath)).count(), 1);
        app.toggle_fog();
        let marks = app.session().canvas.marks();
        assert!(marks.contains(&Some(Mark::Block)), "unseen cells are hidden");
        assert_eq!(app.game.as_ref().unwrap().play.hints, 1);
    }

    #[test]
    fn play_ends_when_the_tab_or_the_maze_changes() {
        let mut app = ready();
        app.start_play(0.0);
        app.tab = Tab::Build;
        app.tick_play(1.0);
        assert!(app.game.is_none());

        let mut app = ready();
        app.start_play(0.0);
        let start = app.game.as_ref().unwrap().play.position();
        app.session
            .as_mut()
            .unwrap()
            .canvas
            .set_cell((start.row, start.col), crate::maze::BLOCK);
        app.tick_play(1.0);
        assert!(app.game.is_none());
    }

    #[test]
    fn a_better_score_beats_a_faster_time() {
        let slow_and_straight = Best { seconds: 30.0, score: 1.0 };
        let fast_and_lost = Best { seconds: 5.0, score: 0.5 };
        assert!(slow_and_straight.beats(&fast_and_lost));
        assert!(Best { seconds: 20.0, score: 1.0 }.beats(&slow_and_straight));
    }

    #[test]
    fn a_maze_sought_for_a_difficulty_is_rated_so_and_its_code_makes_it_again() {
        let mut app = app();
        (app.forms.create.shape, app.forms.create.rows, app.forms.create.cols) = (UnitShape::Square, 21, 21);
        app.forms.create.generator = crate::engine::GeneratorKind::Prim;
        app.forms.create.difficulty = Some(crate::engine::Level::Hard);
        app.new_grid();
        app.generate_maze(false);
        let rating = app.session_mut().maze_difficulty().expect("ends and a made maze");
        if app.prompts.notice.is_none() {
            assert_eq!(rating.level, crate::engine::Level::Hard);
        }
        let seed = app.session().seed.unwrap();
        assert_eq!(app.forms.create.seed, seed, "the found seed is the form's");
        let code = app.maze_code().unwrap().to_owned();
        assert!(code.contains(&format!("seed={seed}")), "{code}");

        // Kept seeds are used as they are.
        app.forms.create.keep_seed = true;
        app.forms.create.seed = 1;
        app.generate_maze(false);
        assert_eq!(app.session().seed, Some(1));
    }
}
