//! Several solvers on one maze, advanced in step.

use crate::cli::ColorScheme;
use crate::engine::{LiveSolve, Mark, Progress, Selection, Share, SolveOptions, Solving, visit_order};
use crate::gui::canvas::Canvas;
use crate::gui::forms::Contender;
use crate::gui::lighting::Fade;
use crate::gui::session::FRAME_BUDGET;
use crate::maze::Maze;
use std::collections::HashSet;
use web_time::Instant;

pub(super) const MIN_LANES: usize = 2;
pub(super) const MAX_LANES: usize = 9;

pub(super) struct Lane {
    /// The solver and the heuristic it runs with.
    pub(super) contender: Contender,
    pub(super) canvas: Canvas,
    pub(super) steps: usize,
    /// Finishing position, starting at 1; lanes ending on the same step share it.
    pub(super) place: Option<usize>,
    /// The lane's own light, which comes as its solver starts and goes as it finishes.
    pub(super) fade: Fade,
    run: Solving,
}

impl Lane {
    /// Whether the lane's solver is still being watched, paused or not.
    pub(super) fn is_running(&self) -> bool {
        self.run.is_running()
    }

    fn options(&self, base: SolveOptions) -> SolveOptions {
        SolveOptions {
            all_paths: false,
            heatmap: None,
            ..self.contender.options(base)
        }
    }
}

/// The first lane's visited cells laid over another lane's on one maze.
pub(super) struct Overlay {
    /// The lane compared with the first.
    pub(super) with: usize,
    pub(super) canvas: Canvas,
    /// Cells only the first lane reached, only the other, and both.
    pub(super) counts: [usize; 3],
}

pub(super) struct Race {
    pub(super) lanes: Vec<Lane>,
    /// Shown in place of the lanes once no lane is running.
    pub(super) overlay: Option<Overlay>,
    options: SolveOptions,
    pub(super) paused: bool,
    /// Whether the routes were drawn at once rather than raced.
    pub(super) instant: bool,
    budget: f32,
}

/// Why a race cannot start; worded in `gui/errors.rs`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum RaceError {
    /// Fewer or more solvers than a race has lanes for.
    Lanes,
    /// The source or the destination is not picked.
    NeedsEnds,
}

impl Race {
    /// Starts `solvers`, each with its heuristic, from the picked source to the destination.
    pub(super) fn new(
        maze: &Maze,
        selection: &Selection,
        solvers: &[Contender],
        options: SolveOptions,
        scheme: &ColorScheme,
    ) -> Result<Self, RaceError> {
        if !(MIN_LANES..=MAX_LANES).contains(&solvers.len()) {
            return Err(RaceError::Lanes);
        }
        if selection.endpoints().is_none() {
            return Err(RaceError::NeedsEnds);
        }
        let lanes = solvers
            .iter()
            .map(|contender| {
                let mut canvas = Canvas::new(maze.clone(), scheme);
                canvas.apply(&selection.marks());
                let mut lane = Lane {
                    contender: contender.clone(),
                    canvas,
                    steps: 0,
                    place: None,
                    fade: Fade::default(),
                    run: Solving::default(),
                };
                let options = lane.options(options);
                lane.run.start(maze.clone(), selection, options);
                lane
            })
            .collect();
        Ok(Self {
            lanes,
            overlay: None,
            options,
            paused: false,
            instant: false,
            budget: 0.0,
        })
    }

    /// Drops the runs and draws every solver's route straight away.
    pub(super) fn settle(&mut self, maze: &Maze, selection: &Selection) {
        for lane in &mut self.lanes {
            lane.run = Solving::default();
            let options = lane.options(self.options);
            let marks = LiveSolve::default().solve(maze, selection, options);
            lane.canvas.apply(&marks);
        }
        self.instant = true;
    }

    pub(super) fn is_running(&self) -> bool {
        self.lanes.iter().any(|lane| lane.run.is_running())
    }

    /// Each lane's solver with the options it runs with, in lane order.
    pub(super) fn lane_options(&self) -> Vec<SolveOptions> {
        self.lanes.iter().map(|lane| lane.options(self.options)).collect()
    }

    pub(super) fn set_scheme(&mut self, scheme: &ColorScheme) {
        self.lanes.iter_mut().for_each(|lane| lane.canvas.set_scheme(scheme));
        if let Some(overlay) = &mut self.overlay {
            overlay.canvas.set_scheme(scheme);
        }
    }

    /// Lays the first lane over lane `with`, or shows the lanes again for `None`. A run still being
    /// watched has nothing to lay over, so its results stay hidden until it ends.
    pub(super) fn set_overlay(&mut self, with: Option<usize>, selection: &Selection, scheme: &ColorScheme) {
        let with = with.filter(|&with| with > 0 && with < self.lanes.len() && !self.is_running());
        if self.overlay.as_ref().map(|overlay| overlay.with) == with {
            return;
        }
        self.overlay = with.and_then(|with| self.overlay(with, selection, scheme));
    }

    fn overlay(&self, with: usize, selection: &Selection, scheme: &ColorScheme) -> Option<Overlay> {
        let (source, destination) = selection.endpoints()?;
        let maze = &self.lanes[0].canvas.maze;
        let reached = |lane: &Lane| -> HashSet<_> {
            let options = lane.options(self.options);
            visit_order(maze, source, destination, &options).0.into_iter().collect()
        };
        let (first, second) = (reached(&self.lanes[0]), reached(&self.lanes[with]));
        let mut canvas = Canvas::new(maze.clone(), scheme);
        let share = |node| match (first.contains(node), second.contains(node)) {
            (true, true) => Share::Both,
            (true, false) => Share::First,
            _ => Share::Second,
        };
        let marks: Vec<_> = first.union(&second).map(|node| (*node, Mark::Reached(share(node)))).collect();
        let mut counts = [0; 3];
        for (_, mark) in &marks {
            counts[match mark {
                Mark::Reached(Share::First) => 0,
                Mark::Reached(Share::Second) => 1,
                _ => 2,
            }] += 1;
        }
        let shown: Vec<_> = marks.into_iter().filter(|(node, _)| !selection.is_pinned(*node)).collect();
        canvas.apply(&shown);
        canvas.apply(&selection.marks());
        Some(Overlay { with, canvas, counts })
    }

    /// Sets the run's clock and the motion clock on every lane, so that cells reached this frame
    /// are stamped with them.
    pub(super) fn set_clocks(&mut self, run: f32, motion: f32) {
        self.lanes.iter_mut().for_each(|lane| lane.canvas.set_clocks(run, motion));
    }

    /// Keeps each running lane's paused newest cell pulsing: ripples and, with `pop`, Pop.
    pub(super) fn pulse_heads(&mut self, ripple: bool, pop: bool) {
        for lane in &mut self.lanes {
            if let Some(cell) = lane.run.focus().filter(|_| !self.instant && lane.run.is_running()) {
                lane.canvas.pulse_at(cell, ripple, pop);
            }
        }
    }

    /// Whether anything on a lane moves on its own while the race is paused.
    pub(super) fn is_moving(&self, effects: &crate::gui::lighting::EffectOptions, motion: f32) -> bool {
        self.lanes.iter().any(|lane| {
            (lane.fade.fading().is_some() && lane.fade.level < 1.0) || lane.canvas.is_moving(effects, motion)
        })
    }

    /// Brings each running lane's light in, and lets a finished lane's go, by `advance` seconds of
    /// the motion clock; a race drawn at once, or with `on` false, has none.
    pub(super) fn follow_lights(&mut self, on: bool, advance: f32) {
        let on = on && !self.instant;
        for lane in &mut self.lanes {
            let focus = lane.run.focus().filter(|_| on && lane.run.is_running());
            lane.fade.follow(focus, true, advance);
        }
    }

    /// Whether any lane's light shows.
    pub(super) fn is_lit(&self) -> bool {
        self.lanes.iter().any(|lane| lane.fade.fading().is_some())
    }

    /// Lets every unfinished lane take the same number of steps.
    pub(super) fn tick(&mut self, steps: f32, selection: &Selection) {
        if self.paused || !self.is_running() {
            return;
        }
        self.budget += steps;
        let whole = self.budget.floor() as usize;
        self.budget -= whole as f32;

        let started = Instant::now();
        for _ in 0..whole {
            // Only the lanes with the fewest steps move, so that all stay level.
            let running = self.lanes.iter().filter(|lane| lane.run.is_running());
            let Some(round) = running.map(|lane| lane.steps).min() else { return };
            let place = self.lanes.iter().filter(|lane| lane.place.is_some()).count() + 1;
            for lane in &mut self.lanes {
                if !lane.run.is_running() || lane.steps > round {
                    continue;
                }
                let options = lane.options(self.options);
                let (marks, progress) = lane.run.poll(1, &lane.canvas.maze, selection, options);
                // Showing landmarks get ready is no step of the search, so it does not count against the lane.
                if !marks.is_empty() {
                    lane.steps += usize::from(!lane.run.last_was_aside());
                    lane.canvas.apply(&marks);
                }
                if matches!(progress, Progress::Finished(_) | Progress::Failed) {
                    lane.place = Some(place);
                }
            }
            if started.elapsed() >= FRAME_BUDGET {
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{DEFAULT_WEIGHT, SolverKind};
    use crate::maze::{NodeFactory, OPEN, UnitShape};
    use clap::ValueEnum;

    const OPTIONS: SolveOptions = SolveOptions {
        solver: SolverKind::Bfs,
        heuristic: crate::maze::heuristics::Heuristic::Manhattan,
        weight: DEFAULT_WEIGHT,
        all_paths: true,
        max_paths: 10,
        heatmap: None,
        show_landmarks: false,
    };

    fn setup() -> (Maze, Selection) {
        let factory = NodeFactory::new(7, 7);
        let selection = Selection::new(factory.at(0, 0), factory.at(6, 6));
        (Maze::new(UnitShape::Square, 7, 7, OPEN), selection)
    }

    #[test]
    fn needs_two_to_nine_solvers_and_both_ends() {
        let (maze, selection) = setup();
        let scheme = ColorScheme::default();
        let new = |selection: &Selection, count: usize| {
            Race::new(&maze, selection, &vec![Contender::from(SolverKind::Bfs); count], OPTIONS, &scheme)
        };
        assert_eq!(new(&selection, 1).err(), Some(RaceError::Lanes));
        assert_eq!(new(&selection, 10).err(), Some(RaceError::Lanes));
        assert_eq!(new(&Selection::default(), 2).err(), Some(RaceError::NeedsEnds));
        assert!(new(&selection, 9).is_ok());
    }

    /// A braided maze, so that solvers differ, with ends in opposite corners.
    fn generated() -> (Maze, Selection) {
        use crate::engine::{GenerateOptions, GeneratorKind, blank_maze, generate_maze};
        let factory = NodeFactory::new(11, 11);
        let mut maze = blank_maze(UnitShape::Square, 11, 11, 1.0);
        let options = GenerateOptions {
            generator: GeneratorKind::Dfs,
            heuristic: crate::maze::heuristics::Heuristic::Manhattan,
            jumble_factor: 0,
            weight_direction: crate::maze::node::WeightDirection::Forward,
            max_extra_cycles: 1,
            braid: 30,
            sparse: 0,
            weave: 0,
            stairs: 1,
            terrain: 0,
            mix: 50,
            seed: 7,
            routes: Default::default(),
        };
        generate_maze(&mut maze, &[factory.at(5, 5).unwrap()], None, &options);
        let open: Vec<_> = (0..121)
            .filter_map(|i| factory.at(i / 11, i % 11))
            .filter(|&n| maze[n] == OPEN)
            .collect();
        (maze, Selection::new(open.first().copied(), open.last().copied()))
    }

    #[test]
    fn a_race_gif_finishes_lanes_in_the_same_order_as_the_race() {
        let (maze, selection) = generated();
        let (source, destination) = selection.endpoints().unwrap();
        for solvers in SolverKind::value_variants()
            .chunks(MAX_LANES)
            .filter(|chunk| chunk.len() >= MIN_LANES)
        {
            let solvers: Vec<Contender> = solvers.iter().map(|&solver| solver.into()).collect();
            let mut race = Race::new(&maze, &selection, &solvers, OPTIONS, &ColorScheme::default()).unwrap();
            while race.is_running() {
                race.tick(1.0, &selection);
                std::thread::yield_now();
            }
            let steps: Vec<usize> = race
                .lane_options()
                .iter()
                .map(|options| crate::engine::step_heads(&maze, source, destination, options).0.len())
                .collect();
            for (a, b) in (0..solvers.len()).flat_map(|a| (0..solvers.len()).map(move |b| (a, b))) {
                let (lane_a, lane_b) = (&race.lanes[a], &race.lanes[b]);
                let (place, step) = (lane_a.place.cmp(&lane_b.place), steps[a].cmp(&steps[b]));
                let counted = (steps[a], lane_a.steps, steps[b], lane_b.steps);
                assert_eq!(place, step, "{} {} {counted:?}", lane_a.contender, lane_b.contender);
            }
        }
    }

    #[test]
    fn an_overlay_counts_match_each_solvers_visited_cells() {
        let (mut maze, selection) = setup();
        for col in 1..6 {
            maze[crate::maze::NodeFactory::new(7, 7).at(3, col).unwrap()] = crate::maze::BLOCK;
        }
        let (source, destination) = selection.endpoints().unwrap();
        let solvers = [SolverKind::Bfs, SolverKind::Dfs, SolverKind::AStar].map(Contender::from);
        let scheme = ColorScheme::default();
        let mut race = Race::new(&maze, &selection, &solvers, OPTIONS, &scheme).unwrap();
        race.set_overlay(Some(1), &selection, &scheme);
        assert!(race.overlay.is_none(), "not while the race runs");
        race.settle(&maze, &selection);
        for (with, invalid) in [(0, true), (3, true), (1, false), (2, false)] {
            race.set_overlay(Some(with), &selection, &scheme);
            assert_eq!(race.overlay.is_none(), invalid, "{with}");
            let Some(overlay) = &race.overlay else { continue };
            let visited = |contender: &Contender| {
                let options = contender.options(OPTIONS);
                crate::engine::solve_report(&maze, source, destination, &options).visited
            };
            let [first, second, both] = overlay.counts;
            assert_eq!(first + both, visited(&solvers[0]));
            assert_eq!(second + both, visited(&solvers[with]));
            assert!(both > 0);
        }
        race.set_overlay(None, &selection, &scheme);
        assert!(race.overlay.is_none());
    }

    #[test]
    fn lanes_stay_level_and_finish_with_places() {
        let (maze, selection) = setup();
        let solvers = [SolverKind::Bfs, SolverKind::AStar, SolverKind::Dfs].map(Contender::from);
        let mut race = Race::new(&maze, &selection, &solvers, OPTIONS, &ColorScheme::default()).unwrap();
        race.paused = true;
        race.tick(100.0, &selection);
        assert!(race.lanes.iter().all(|lane| lane.steps == 0));

        race.paused = false;
        while race.is_running() {
            race.tick(1.0, &selection);
            let running: Vec<usize> = race.lanes.iter().filter(|l| l.run.is_running()).map(|l| l.steps).collect();
            let spread = running.iter().max().unwrap_or(&0) - running.iter().min().unwrap_or(&0);
            assert!(spread <= 1, "{running:?}");
            std::thread::yield_now();
        }
        for lane in &race.lanes {
            assert!(lane.place.is_some() && lane.steps > 0, "{}", lane.contender);
        }
        let bfs = &race.lanes[0];
        let first = race.lanes.iter().min_by_key(|lane| lane.place).unwrap();
        assert!(first.steps <= bfs.steps);
        assert_eq!(first.place, Some(1));
    }

    #[test]
    fn a_solver_can_race_itself_under_other_heuristics() {
        use crate::cli::ArgHeuristic;
        use crate::maze::heuristics::Heuristic;
        let (maze, selection) = generated();
        let solvers = [ArgHeuristic::Dijkstra, ArgHeuristic::Landmarks].map(|heuristic| Contender {
            solver: SolverKind::AStar,
            heuristic,
        });
        let mut race = Race::new(&maze, &selection, &solvers, OPTIONS, &ColorScheme::default()).unwrap();
        let used: Vec<_> = race
            .lane_options()
            .iter()
            .map(|options| (options.solver, options.heuristic))
            .collect();
        assert_eq!(used, [(SolverKind::AStar, Heuristic::Dijkstra), (SolverKind::AStar, Heuristic::Landmarks)]);
        while race.is_running() {
            race.tick(1.0, &selection);
            std::thread::yield_now();
        }
        // The guided lane gets there first.
        assert!(race.lanes[1].steps < race.lanes[0].steps);
        assert_eq!(race.lanes.iter().map(|lane| lane.place).collect::<Vec<_>>(), [Some(2), Some(1)]);
    }
}
