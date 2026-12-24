//! Four scenes to compare the effects on: the same maze, run, pace, theme and view every time, drawn without a window.
//!
//! `cargo test -q --lib scene_report -- --ignored` saves strips of frames in `target/scenes`. `SCENE_DIR` names another
//! folder, `SCENE_THEMES` and `SCENE_CELLS` the themes and cell widths in pixels, and `SCENE_LOOKS` the effects: `all`,
//! `calm`, `none`, or effect names joined by `+`, each look apart by a comma. `SCENE_WALLS` draws them `thin`, or `only` them.

use super::canvas::sight::{Easel, Frame};
use super::lighting::{EffectMode, Effects};
use super::mouse::MouseMsg;
use super::snake::SnakeMsg;
use super::walker::Walk;
use super::*;
use crate::cli::ArgEffect;
use crate::engine::{GeneratorKind, SolverKind};
use crate::maze::{UnitShape, Wrap};
use clap::ValueEnum;

/// Frames a second of the scenes.
const RATE: f64 = 40.0;
/// Frames in a strip, how many of them side by side, and how many are played from one to the next.
const STRIP: (usize, usize, usize) = (8, 4, 3);
/// The width and height of every picture, in cells: a maze of 17 by 17 with the gaps between its cells.
const WINDOW: f32 = 21.0;

/// An app a while into a run, and the clock it lives by.
pub(super) struct Scene {
    pub(super) name: &'static str,
    pub(super) app: App,
    ctx: egui::Context,
    pub(super) now: f64,
}

impl Scene {
    fn new(name: &'static str, app: App) -> Self {
        Self {
            name,
            app,
            ctx: egui::Context::default(),
            now: 0.0,
        }
    }

    /// Lets the app live through one frame, as it does in its window.
    pub(super) fn frame(&mut self) {
        self.now += 1.0 / RATE;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(100.0, 100.0))),
            time: Some(self.now),
            predicted_dt: 1.0 / RATE as f32,
            ..Default::default()
        };
        let mut output = self.ctx.run_ui(input, |ui| {
            self.app.tick_games(ui);
            self.app.advance_run(ui);
        });
        output.textures_delta.clear();
    }

    pub(super) fn play(&mut self, seconds: f64) {
        for _ in 0..(seconds * RATE).round() as usize {
            self.frame();
        }
    }

    /// Plays on until `done`.
    pub(super) fn until(&mut self, done: impl Fn(&App) -> bool) {
        for _ in 0..100_000 {
            if done(&self.app) {
                return;
            }
            self.frame();
        }
        panic!("{}: the moment never comes", self.name);
    }

    /// The picture now, its cells `cell` pixels wide.
    pub(super) fn picture(&mut self, cell: f32) -> Frame {
        let view = self.app.canvas_view();
        let glide = self.app.walker_glide(self.now);
        let size = egui::Vec2::splat(WINDOW * cell);
        let canvas = &mut self.app.session_mut().canvas;
        canvas.set_glide(glide);
        let middle = canvas.maze().factory().at(8, 8).expect("a cell of the maze");
        canvas.look_at(middle, cell, size);
        canvas.picture(&mut Easel::new(1.0), size, self.now, &view)
    }

    /// The pictures of a strip.
    fn strip(&mut self, cell: f32) -> Frame {
        let frames: Vec<Frame> = (0..STRIP.0)
            .map(|_| {
                for _ in 0..STRIP.2 {
                    self.frame();
                }
                self.picture(cell)
            })
            .collect();
        Frame::sheet(&frames, STRIP.1)
    }
}

/// An app with these effects in this theme.
pub(super) fn dressed(effects: Effects, theme: &str) -> App {
    let options = Options {
        maze: None,
        scheme: Some(themes::bundled(theme).expect("a bundled theme")),
        launch: Launch::Open,
    };
    let mut app = App::new(options, settings::Settings::default());
    app.style.effects = effects;
    app.style.effects_mode = EffectMode::of(&effects);
    let walls = std::env::var("SCENE_WALLS").unwrap_or_default();
    (app.style.thin_walls, app.style.walls_only) = (walls == "thin", walls == "only");
    app
}

/// Sets the grid up as `side` cells square, always the same.
fn grid(app: &mut App, generator: GeneratorKind, side: usize) {
    let create = &mut app.forms.create;
    (create.rows, create.cols) = (side, side);
    (create.generator, create.seed, create.keep_seed) = (generator, 4, true);
    app.new_grid();
    app.pick_end((0, 0), false);
}

/// A watched build that goes back and branches.
pub(super) fn build(mut app: App) -> Scene {
    grid(&mut app, GeneratorKind::Dfs, 17);
    app.forms.speed = 12.0;
    app.generate_maze(true);
    Scene::new("build", app)
}

/// A watched solve that leaves branches behind on its way.
pub(super) fn solve(app: App, solver: SolverKind) -> Scene {
    solve_over(app, solver, 17)
}

/// The same over a maze `side` cells square.
fn solve_over(app: App, solver: SolverKind, side: usize) -> Scene {
    solve_shaped(app, solver, UnitShape::Square, side)
}

fn solve_shaped(mut app: App, solver: SolverKind, shape: UnitShape, side: usize) -> Scene {
    app.forms.create.shape = shape;
    grid(&mut app, GeneratorKind::Dfs, side);
    app.pick_end((side - 1, side - 1), true);
    app.generate_maze(false);
    app.tab = Tab::Solve;
    app.enter_tab();
    app.forms.solve.solver = solver;
    app.forms.speed = 24.0;
    app.watch_solve();
    Scene::new("solve", app)
}

/// A snake that has its pick of `foods` pieces.
pub(super) fn snake(mut app: App, foods: usize) -> Scene {
    grid(&mut app, GeneratorKind::Dfs, 17);
    app.generate_maze(false);
    app.tab = Tab::Snake;
    app.enter_tab();
    app.snake_update(SnakeMsg::Paths { next: false, all: false });
    app.snake_update(SnakeMsg::Speed(4.0));
    let open: Vec<(usize, usize)> = {
        let maze = app.session().canvas.maze();
        let cells = (0..maze.rows()).flat_map(|row| (0..maze.cols()).map(move |col| (row, col)));
        cells.filter(|&(row, col)| maze.data[row][col] == crate::maze::OPEN).collect()
    };
    for turn in 1..=foods {
        let (row, col) = open[turn * 47 % open.len()];
        app.snake_update(SnakeMsg::DropAt(row, col));
    }
    app.snake_update(SnakeMsg::Start);
    Scene::new("snake", app)
}

/// A mouse on its way through a contest maze it does not know.
pub(super) fn mouse(mut app: App) -> Scene {
    app.new_grid();
    app.style.mouse_reveal = app.style.effects.along.reveal;
    app.tab = Tab::Mouse;
    app.enter_tab();
    app.show_contest_maze(8, 4);
    app.mouse_update(MouseMsg::OnlyKnown(true));
    app.mouse_update(MouseMsg::Walk(Walk::Speed(4.0)));
    app.mouse_update(MouseMsg::Start);
    Scene::new("mouse", app)
}

/// Every scene at each moment worth looking at.
fn moments(effects: Effects, theme: &str) -> Vec<(&'static str, Scene)> {
    let app = || dressed(effects, theme);
    let after = |mut scene: Scene, seconds: f64| {
        scene.play(seconds);
        scene
    };
    let found = |solver| {
        let mut scene = solve(app(), solver);
        scene.until(|app| !app.session().is_running());
        scene
    };
    vec![
        ("build", after(build(app()), 2.5)),
        ("solve depth-first", after(solve(app(), SolverKind::Dfs), 2.5)),
        ("solve breadth-first", after(solve(app(), SolverKind::Bfs), 2.5)),
        ("solve found", found(SolverKind::Dfs)),
        ("snake", after(snake(app(), 3), 2.0)),
        ("mouse", after(mouse(app()), 2.0)),
    ]
}

fn look_of(name: &str) -> Effects {
    let mode = |mode| Effects::of_mode(mode).expect("a quick pick");
    match name {
        "all" => mode(EffectMode::All),
        "calm" => mode(EffectMode::Calm),
        "none" => Effects::default(),
        names => {
            let names = names.split('+').map(|name| ArgEffect::from_str(name, true).expect("an effect"));
            Effects::from_names(&names.collect::<Vec<_>>())
        }
    }
}

#[test]
#[ignore = "pictures to look at, not a check"]
fn scene_report() {
    let set = |name: &str, usual: &str| std::env::var(name).unwrap_or_else(|_| usual.into());
    let folder = PathBuf::from(set("SCENE_DIR", "target/scenes"));
    std::fs::create_dir_all(&folder).unwrap();
    let usual = "none,calm,all,torch,ripple,trail,cell-transitions,pop,reveal,flow,frontier,backtrack,beacon";
    let looks = set("SCENE_LOOKS", usual);
    let (themes, cells) = (set("SCENE_THEMES", "twilight-aurora"), set("SCENE_CELLS", "20,5"));
    let looks: Vec<(&str, &str, &str)> = looks
        .split(',')
        .flat_map(|look| themes.split(',').map(move |theme| (look, theme)))
        .flat_map(|(look, theme)| cells.split(',').map(move |cell| (look, theme, cell)))
        .collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let draw = || {
        while let Some(&(look, theme, cell)) = looks.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
            let width: f32 = cell.parse().expect("a width in pixels");
            for (name, mut scene) in moments(look_of(look), theme) {
                let file = format!("{}-{look}-{theme}-{cell}.png", name.replace(' ', "-"));
                scene.strip(width).save(&folder.join(file));
            }
        }
    };
    let threads = std::thread::available_parallelism().map_or(4, usize::from).div_ceil(2);
    std::thread::scope(|scope| (0..threads).for_each(|_| drop(scope.spawn(draw))));
}

/// The baseline is only worth comparing with if it comes out the same every time.
#[test]
fn a_scene_plays_the_same_every_time() {
    let effects = look_of("all");
    let twice = [0, 1].map(|_| moments(effects, "twilight-aurora"));
    let [first, again] = twice;
    for ((name, mut one), (_, mut other)) in first.into_iter().zip(again) {
        one.play(0.2);
        other.play(0.2);
        assert!(one.picture(6.0).pixels == other.picture(6.0).pixels, "{name}");
    }
}

/// Drawing only the cells known to change leaves none out, on each tab and through pauses, steps back and restarts.
#[test]
fn only_the_cells_that_change_are_drawn_and_none_is_left_out() {
    let every = "torch+ripple+trail+cell-transitions+pop+flow+frontier+beacon";
    let looks = ["torch", "ripple", "trail", "pop", "flow", "frontier", "beacon", every];
    let same = |scene: &mut Scene, look: &str, moment: &str| {
        let view = scene.app.canvas_view();
        let whole = scene.app.session_mut().canvas.draws_all_that_changes(600.0, &view);
        assert!(whole, "{} with {look}, {moment}, at {:.2} s", scene.name, scene.now);
    };
    for look in looks {
        let app = || dressed(look_of(look), "twilight-aurora");
        let solve = |solver| solve_over(app(), solver, 21);
        let mut scenes = vec![build(app()), solve(SolverKind::Dfs), solve(SolverKind::Bfs), snake(app(), 2)];
        for (shape, wrap) in [(UnitShape::Hexagon, Wrap::None), (UnitShape::Square, Wrap::Both)] {
            let mut app = app();
            app.forms.create.wrap = wrap;
            scenes.push(solve_shaped(app, SolverKind::Dfs, shape, 20));
            let maze = scenes.last().unwrap().app.session().canvas.maze();
            assert_eq!((maze.unit_shape, maze.wrap()), (shape, wrap));
        }
        for mut scene in scenes {
            for _ in 0..60 {
                scene.play(0.05);
                same(&mut scene, look, "running");
            }
            for _ in 0..6 {
                scene.app.session_mut().step_back();
                scene.frame();
                same(&mut scene, look, "stepping back");
                scene.play(0.1);
                same(&mut scene, look, "paused");
            }
            scene.app.forms.speed = 1.0e5;
            for _ in 0..40 {
                scene.play(0.1);
                same(&mut scene, look, "at its end");
            }
            if scene.name == "solve" {
                scene.app.forms.speed = 24.0;
                scene.app.watch_solve();
                scene.play(0.5);
                same(&mut scene, look, "started again");
            }
        }
    }
}

/// How long the effects take to draw on a dense maze, in milliseconds, and the cells, rings, corners and neighbours
/// they go through, frame by frame. `COST_LOOKS` names other looks, as [`scene_report`] does, and
/// `COST_SIDE` another maze.
/// Run with `cargo test --lib effect_cost_report -- --ignored --nocapture`.
#[test]
#[ignore = "a measurement, not a check"]
fn effect_cost_report() {
    let side = std::env::var("COST_SIDE").map_or(241, |side| side.parse().expect("a number of cells"));
    const FRAMES: usize = 160;
    let usual = "none,torch,ripple,trail,pop,reveal,frontier,backtrack,beacon,flow,all,calm";
    let looks = std::env::var("COST_LOOKS").unwrap_or_else(|_| usual.to_owned());
    println!("{:<24} {:>7} {:>7} {:>9} {:>9} {:>9} {:>9}", "", "median", "p95", "cells", "rings", "corners", "asked");
    let measure = |name: String, scene: &mut Scene| {
        let mut costs = vec![];
        let mut work = [0; 4];
        for _ in 0..FRAMES {
            scene.frame();
            let view = scene.app.canvas_view();
            let (seconds, done) = scene.app.session_mut().canvas.effect_cost(964.0, &view);
            costs.push(seconds * 1000.0);
            for (all, more) in work.iter_mut().zip(done) {
                *all += more;
            }
        }
        costs.sort_by(f64::total_cmp);
        let [cells, rings, corners, asked] = work.map(|all| all / FRAMES);
        let (median, late) = (costs[FRAMES / 2], costs[FRAMES * 95 / 100]);
        println!("{name:<24} {median:>7.2} {late:>7.2} {cells:>9} {rings:>9} {corners:>9} {asked:>9}");
    };
    for look in looks.split(',') {
        let app = || dressed(look_of(look), "twilight-aurora");
        if !["flow"].contains(&look) {
            let mut scene = solve_over(app(), SolverKind::Dfs, side);
            // A tenth of the maze a second.
            scene.app.forms.speed = (side * side) as f32 / 10.0;
            scene.play(1.5);
            scene.app.forms.speed = (side * side) as f32 / 100.0;
            measure(format!("{look}, searching"), &mut scene);
        }
        if ["flow", "ripple", "beacon", "all"].contains(&look) {
            let mut scene = solve_over(app(), SolverKind::Dfs, side);
            scene.app.forms.speed = 1.0e6;
            scene.until(|app| !app.session().is_running());
            scene.app.forms.speed = 60.0;
            scene.play(if look == "ripple" { 0.0 } else { 2.5 });
            measure(format!("{look}, found"), &mut scene);
        }
    }
}
