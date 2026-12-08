//! What the command line asks the window to show first.

use super::forms::Contender;
use super::menus::{Tool, Window};
use super::{App, Tab};
use crate::cli::ArgHeuristic;
use crate::engine::{GeneratorKind, Selection, SolverKind};
use crate::maze::UnitShape;

/// A zero-based row and column.
pub(crate) type Cell = (usize, usize);

#[derive(Debug, Clone, Default)]
pub(crate) enum Launch {
    /// The app as it opens by itself, or on the maze file given.
    #[default]
    Open,
    Build(Build),
    Solve(Solve),
    Play(Play),
}

/// Fills the Build form; with both ends, makes the maze too.
#[derive(Debug, Clone, Default)]
pub(crate) struct Build {
    pub(crate) shape: Option<UnitShape>,
    pub(crate) rows: Option<usize>,
    pub(crate) cols: Option<usize>,
    pub(crate) generator: Option<GeneratorKind>,
    pub(crate) seed: Option<u32>,
    pub(crate) ends: Option<(Cell, Cell)>,
    pub(crate) routes: Option<u8>,
    pub(crate) watch: bool,
}

/// Solves the opened maze; the first solver is the chosen one, the rest are compared with it.
#[derive(Debug, Clone, Default)]
pub(crate) struct Solve {
    pub(crate) ends: Option<(Cell, Cell)>,
    pub(crate) solvers: Vec<SolverKind>,
    /// The heuristic of each solver, in the same order; used by those that take one.
    pub(crate) heuristics: Vec<ArgHeuristic>,
    pub(crate) watch: bool,
    pub(crate) stats: bool,
}

/// Sets the rules of a walk, and starts it once both ends are known.
#[derive(Debug, Clone, Default)]
pub(crate) struct Play {
    pub(crate) code: Option<String>,
    pub(crate) ends: Option<(Cell, Cell)>,
    pub(crate) keys: Option<usize>,
    pub(crate) chaser: Option<SolverKind>,
    pub(crate) rival: Option<SolverKind>,
    pub(crate) fog: Option<usize>,
}

impl App {
    pub(super) fn launch(&mut self, launch: Launch) {
        match launch {
            Launch::Open => {}
            Launch::Build(build) => self.launch_build(build),
            Launch::Solve(solve) => self.launch_solve(solve),
            Launch::Play(play) => self.launch_play(play),
        }
    }

    fn launch_build(&mut self, build: Build) {
        self.tab = Tab::Build;
        self.tool = Tool::Start;
        self.forms.create.shape = build.shape.unwrap_or(self.forms.create.shape);
        self.forms.create.rows = build.rows.unwrap_or(self.forms.create.rows);
        self.forms.create.cols = build.cols.unwrap_or(self.forms.create.cols);
        self.forms.create.generator = build.generator.unwrap_or(self.forms.create.generator);
        self.forms.create.alternates = build.routes.unwrap_or(self.forms.create.alternates);
        if let Some(seed) = build.seed {
            self.forms.create.seed = seed;
            self.forms.create.keep_seed = true;
        }
        if !self.new_grid() {
            return;
        }
        let Some((start, goal)) = build.ends else { return };
        if let Some(session) = &mut self.session {
            session.pick_for_generation(start, false);
            session.pick_for_generation(goal, true);
        }
        self.generate_maze(build.watch);
    }

    /// Picks the ends of a route on the shown maze.
    fn pick_ends(&mut self, (start, goal): (Cell, Cell)) {
        let Some(session) = &mut self.session else { return };
        let canvas = &session.canvas;
        if let (Some(start), Some(goal)) = (canvas.node(start.0, start.1), canvas.node(goal.0, goal.1)) {
            session.selection = Selection {
                sources: vec![start],
                destination: Some(goal),
            };
            session.auto_goal = false;
        }
    }

    fn launch_solve(&mut self, solve: Solve) {
        self.tab = Tab::Solve;
        let mut contenders = solve.solvers.iter().enumerate().map(|(index, &solver)| Contender {
            solver,
            heuristic: solve.heuristics.get(index).cloned().unwrap_or(ArgHeuristic::Auto),
        });
        if let Some(chosen) = contenders.next() {
            self.forms.solve.solver = chosen.solver;
            self.forms.solve.heuristic = chosen.heuristic;
            self.forms.compare = contenders.collect();
        }
        if let Some(ends) = solve.ends {
            self.pick_ends(ends);
        }
        self.enter_tab(Tab::Build);
        if solve.stats {
            self.window = Some(Window::Statistics);
        }
        if solve.watch {
            self.watch_solve();
        }
    }

    fn launch_play(&mut self, play: Play) {
        if let Some(code) = &play.code {
            self.open_challenge(code);
        }
        self.tab = Tab::Play;
        self.forms.play.keys = play.keys.unwrap_or(self.forms.play.keys);
        self.forms.play.chaser = play.chaser.or(self.forms.play.chaser);
        self.forms.play.rival = play.rival.or(self.forms.play.rival);
        if let Some(radius) = play.fog {
            self.forms.play.fog = true;
            self.forms.play.radius = radius;
        }
        if let Some(ends) = play.ends {
            self.pick_ends(ends);
        }
        let modes = self.modes();
        if let Some(session) = &mut self.session {
            session.game.modes = modes;
        }
        self.enter_tab(Tab::Build);
        if let Some(session) = &mut self.session
            && session.selection.endpoints().is_some()
        {
            session.start_play();
            self.forms.play.recorded = false;
        }
    }
}

/// Why a challenge code cannot be opened, if it cannot.
pub(crate) fn code_error(code: &str) -> Option<String> {
    super::share::open_code(code).err()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gui::{Options, settings};
    use crate::maze::OPEN;

    fn app(launch: Launch) -> App {
        let options = Options {
            maze: None,
            scheme: None,
            launch,
        };
        App::new(options, settings::Settings::default())
    }

    #[test]
    fn build_with_both_ends_makes_the_maze() {
        let build = Build {
            shape: Some(UnitShape::Square),
            rows: Some(9),
            cols: Some(9),
            seed: Some(5),
            ends: Some(((0, 0), (8, 8))),
            routes: Some(2),
            ..Default::default()
        };
        let app = app(Launch::Build(build));
        assert_eq!(app.tab, Tab::Build);
        let session = app.session.as_ref().unwrap();
        assert!(!session.draft);
        assert_eq!(session.canvas.maze.rows(), 9);
        let open = |row, col| session.canvas.maze[session.canvas.node(row, col).unwrap()] == OPEN;
        assert!(open(0, 0) && open(8, 8));
        assert_eq!((app.forms.create.seed, app.forms.create.alternates), (5, 2));
    }

    #[test]
    fn build_without_ends_only_fills_the_form() {
        let build = Build {
            shape: Some(UnitShape::Hexagon),
            rows: Some(7),
            cols: Some(11),
            generator: Some(GeneratorKind::Prim),
            ..Default::default()
        };
        let app = app(Launch::Build(build));
        assert!(app.session.as_ref().unwrap().draft);
        assert_eq!(
            (app.forms.create.rows, app.forms.create.cols, app.forms.create.generator),
            (7, 11, GeneratorKind::Prim)
        );
    }

    /// A 5x5 maze, all open, shown as if opened from a file.
    fn open_maze(launch: Launch) -> App {
        let maze = crate::maze::Maze::new(UnitShape::Square, 5, 5, OPEN);
        let options = Options {
            maze: Some((std::path::PathBuf::from("a.maze"), maze)),
            scheme: None,
            launch,
        };
        App::new(options, settings::Settings::default())
    }

    #[test]
    fn solve_shows_the_route_and_compares() {
        let solve = Solve {
            ends: Some(((0, 0), (4, 4))),
            solvers: vec![SolverKind::AStar, SolverKind::Bfs, SolverKind::AStar],
            heuristics: vec![ArgHeuristic::Landmarks, ArgHeuristic::Hex, ArgHeuristic::Dijkstra],
            stats: true,
            ..Default::default()
        };
        let app = open_maze(Launch::Solve(solve));
        assert_eq!(app.tab, Tab::Solve);
        let chosen = (app.forms.solve.solver, app.forms.solve.heuristic.clone());
        assert_eq!(chosen, (SolverKind::AStar, ArgHeuristic::Landmarks));
        let compared: Vec<_> = app.forms.compare.iter().map(|c| (c.solver, c.heuristic.clone())).collect();
        assert_eq!(compared, [(SolverKind::Bfs, ArgHeuristic::Hex), (SolverKind::AStar, ArgHeuristic::Dijkstra)]);
        assert!(app.session.as_ref().unwrap().selection.endpoints().is_some());
        assert_eq!(app.race.as_ref().map(|race| race.lanes.len()), Some(3));
        assert!(matches!(app.window, Some(Window::Statistics)));
    }

    #[test]
    fn play_starts_with_its_rules() {
        let play = Play {
            ends: Some(((0, 0), (4, 4))),
            keys: Some(2),
            chaser: Some(SolverKind::Bfs),
            fog: Some(3),
            ..Default::default()
        };
        let app = open_maze(Launch::Play(play));
        let session = app.session.as_ref().unwrap();
        assert_eq!(app.tab, Tab::Play);
        assert!(session.game.play.is_some());
        assert_eq!((session.game.modes.keys, session.game.modes.chaser), (2, Some(SolverKind::Bfs)));
        assert!(app.forms.play.fog && app.forms.play.radius == 3);
    }

    #[test]
    fn play_without_ends_waits_for_them() {
        let app = open_maze(Launch::Play(Play::default()));
        assert!(app.session.as_ref().unwrap().game.play.is_none());
    }
}
