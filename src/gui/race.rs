//! Several solvers on one maze, advanced in step.

use crate::cli::ColorScheme;
use crate::engine::{LiveSolve, Progress, Selection, SolveOptions, SolverKind, Solving};
use crate::gui::canvas::Canvas;
use crate::gui::session::FRAME_BUDGET;
use crate::maze::Maze;
use web_time::Instant;

pub(super) const MIN_LANES: usize = 2;
pub(super) const MAX_LANES: usize = 9;

pub(super) struct Lane {
    pub(super) solver: SolverKind,
    pub(super) canvas: Canvas,
    pub(super) steps: usize,
    /// Finishing position, starting at 1; lanes ending on the same step share it.
    pub(super) place: Option<usize>,
    run: Solving,
}

impl Lane {
    /// Whether the lane's solver is still being watched, paused or not.
    pub(super) fn is_running(&self) -> bool {
        self.run.is_running()
    }

    fn options(&self, base: SolveOptions) -> SolveOptions {
        SolveOptions {
            solver: self.solver,
            all_paths: false,
            heatmap: None,
            ..base
        }
    }
}

pub(super) struct Race {
    pub(super) lanes: Vec<Lane>,
    options: SolveOptions,
    pub(super) paused: bool,
    /// Whether the routes were drawn at once rather than raced.
    pub(super) instant: bool,
    budget: f32,
}

impl Race {
    /// Starts `solvers` from the picked source to the destination.
    pub(super) fn new(
        maze: &Maze,
        selection: &Selection,
        solvers: &[SolverKind],
        options: SolveOptions,
        scheme: &ColorScheme,
    ) -> Result<Self, String> {
        if !(MIN_LANES..=MAX_LANES).contains(&solvers.len()) {
            return Err(format!("Choose {MIN_LANES} to {MAX_LANES} solvers."));
        }
        if selection.endpoints().is_none() {
            return Err("Set a start and a goal first.".to_owned());
        }
        let lanes = solvers
            .iter()
            .map(|&solver| {
                let options = SolveOptions { solver, ..options };
                let mut canvas = Canvas::new(maze.clone(), scheme);
                canvas.apply(&selection.marks());
                let mut lane = Lane {
                    solver,
                    canvas,
                    steps: 0,
                    place: None,
                    run: Solving::default(),
                };
                let options = lane.options(options);
                lane.run.start(maze.clone(), selection, options);
                lane
            })
            .collect();
        Ok(Self {
            lanes,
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

    pub(super) fn set_scheme(&mut self, scheme: &ColorScheme) {
        self.lanes.iter_mut().for_each(|lane| lane.canvas.set_scheme(scheme));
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
                if !marks.is_empty() {
                    lane.steps += 1;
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
    use crate::engine::DEFAULT_WEIGHT;
    use crate::maze::heuristics::manhattan_heuristic;
    use crate::maze::{NodeFactory, OPEN, UnitShape};

    const OPTIONS: SolveOptions = SolveOptions {
        solver: SolverKind::Bfs,
        heuristic: manhattan_heuristic,
        weight: DEFAULT_WEIGHT,
        all_paths: true,
        max_paths: 10,
        heatmap: None,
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
            Race::new(&maze, selection, &vec![SolverKind::Bfs; count], OPTIONS, &scheme)
        };
        assert!(new(&selection, 1).is_err() && new(&selection, 10).is_err());
        assert!(new(&Selection::default(), 2).is_err());
        assert!(new(&selection, 9).is_ok());
    }

    #[test]
    fn lanes_stay_level_and_finish_with_places() {
        let (maze, selection) = setup();
        let solvers = [SolverKind::Bfs, SolverKind::AStar, SolverKind::Dfs];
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
            assert!(lane.place.is_some() && lane.steps > 0, "{}", lane.solver);
        }
        let bfs = &race.lanes[0];
        let first = race.lanes.iter().min_by_key(|lane| lane.place).unwrap();
        assert!(first.steps <= bfs.steps);
        assert_eq!(first.place, Some(1));
    }
}
