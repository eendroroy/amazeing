use crate::engine::dispatch::{SolveOptions, solve_maze, solve_run, spawn_all_paths};
use crate::engine::playback::{Playback, Progress};
use crate::engine::{Mark, Marks, Selection, SolverKind};
use crate::maze::paths::AllPaths;
use crate::maze::{Maze, Node, Phase, Rank, fillers};
use std::collections::HashSet;
use std::sync::mpsc::{Receiver, TryRecvError};

/// Marks for `nodes`, leaving the selected cells as they are.
fn marks_for<'a>(nodes: impl IntoIterator<Item = &'a Node>, mark: Mark, selection: &Selection) -> Marks {
    let nodes = nodes.into_iter().filter(|node| !selection.is_pinned(**node));
    nodes.map(|&node| (node, mark)).collect()
}

fn summary(found: &AllPaths) -> String {
    let count = found.paths.len();
    if found.truncated {
        format!("{count} path(s) shown; the search stopped early, so there may be more.")
    } else {
        format!("{count} path(s) in total.")
    }
}

/// Every alternative path, then the shortest one (first) in its own colour on top.
fn all_path_marks(paths: &[Vec<Node>], selection: &Selection) -> Marks {
    let mut marks: Marks = paths
        .iter()
        .skip(1)
        .flat_map(|path| marks_for(path, Mark::Path, selection))
        .collect();
    if let Some(best) = paths.first() {
        marks.extend(marks_for(best, Mark::BestPath, selection));
    }
    marks
}

/// For `flood-all-shortest`, marks for the cells of every shortest route.
fn every_shortest(maze: &Maze, selection: &Selection, path: &[Node], options: &SolveOptions) -> Marks {
    match selection.endpoints() {
        Some((source, destination)) if options.solver == SolverKind::FloodAllShortest && !path.is_empty() => {
            marks_for(&fillers::shortest_cells(maze, source, destination), Mark::Path, selection)
        }
        _ => vec![],
    }
}

// ── animated ─────────────────────────────────────────────────────────────────

/// An animated solve, optionally followed by a search for every other path.
#[derive(Default)]
pub(crate) struct Solving {
    playback: Playback<Vec<Node>>,
    /// Cells on the route the solver shows now.
    visiting: HashSet<Node>,
    alternatives: Option<Receiver<AllPaths>>,
    summary: Option<String>,
    /// The most recently visited cell, used as the centre of visual effects.
    focus: Option<Node>,
    finished: bool,
    /// While `landmarks` gets ready: the landmarks shown so far, the cells the newest has measured, and which
    /// landmark of how many it is.
    preparing: Option<Preparing>,
    /// Whether the last step taken was part of getting ready rather than the search.
    aside: bool,
    /// How many steps taken were part of getting ready.
    asides: usize,
}

/// Landmarks shown before a search.
#[derive(Default)]
struct Preparing {
    landmarks: Vec<Node>,
    measured: Vec<Node>,
    picked: u8,
    of: u8,
}

impl Preparing {
    /// Marks that put every cell shown back as it was.
    fn cleared(self, selection: &Selection) -> Marks {
        marks_for(self.landmarks.iter().chain(&self.measured), Mark::Open, selection)
    }
}

impl Solving {
    pub(crate) fn is_running(&self) -> bool {
        self.playback.is_running()
    }

    #[cfg(test)]
    pub(crate) fn is_finished(&self) -> bool {
        self.finished
    }

    pub(crate) fn focus(&self) -> Option<Node> {
        self.focus
    }

    pub(crate) fn is_paused(&self) -> bool {
        self.playback.is_paused()
    }

    /// While landmarks are shown before the search: which one, of how many.
    pub(crate) fn preparing(&self) -> Option<(u8, u8)> {
        self.preparing.as_ref().map(|preparing| (preparing.picked, preparing.of))
    }

    /// Whether the last step taken showed landmarks getting ready, which is no step of the search.
    pub(crate) fn last_was_aside(&self) -> bool {
        self.aside
    }

    /// How many steps taken showed landmarks getting ready.
    pub(crate) fn asides(&self) -> usize {
        self.asides
    }

    pub(crate) fn toggle_pause(&mut self) {
        self.playback.toggle_pause();
    }

    /// Starts solving if both ends are selected.
    pub(crate) fn start(&mut self, maze: Maze, selection: &Selection, options: SolveOptions) -> bool {
        let Some((source, destination)) = selection.endpoints() else {
            return false;
        };
        self.visiting.clear();
        self.focus = Some(source);
        self.preparing = None;
        self.aside = false;
        self.asides = 0;
        self.playback.start(solve_run(maze, source, destination, options));
        true
    }

    pub(crate) fn poll(
        &mut self,
        max_steps: usize,
        maze: &Maze,
        selection: &Selection,
        options: SolveOptions,
    ) -> (Marks, Progress<Vec<Node>>) {
        let mut marks = vec![];
        let progress = self.playback.poll(max_steps, |step| {
            if let Phase::Landmarks { picked, of, bands } = step.phase {
                self.aside = true;
                self.asides += 1;
                let preparing = self.preparing.get_or_insert_default();
                if picked != preparing.picked {
                    // A new landmark: the last one's measuring makes way for it.
                    marks.extend(marks_for(&preparing.measured, Mark::Open, selection));
                    preparing.measured.clear();
                    preparing.landmarks.push(step.head);
                    (preparing.picked, preparing.of) = (picked, of);
                    if !selection.is_pinned(step.head) {
                        marks.push((step.head, Mark::Landmark));
                    }
                }
                let level = |band: Rank| (band as usize * 255 / usize::from(bands.max(2) - 1)).min(255) as u8;
                let shown = step.shown.iter().filter(|(node, _)| !selection.is_pinned(*node));
                marks.extend(shown.map(|&(node, band)| (node, Mark::Measured(level(band)))));
                preparing.measured.extend(step.shown.iter().map(|(node, _)| *node));
                return;
            }
            self.aside = false;
            if let Some(preparing) = self.preparing.take() {
                marks.extend(preparing.cleared(selection));
            }
            for node in &step.removed {
                self.visiting.remove(node);
            }
            marks.extend(marks_for(&step.removed, Mark::Traversed, selection));
            self.visiting.extend(step.shown.iter().map(|(node, _)| *node));
            let shown = step.shown.iter().filter(|(node, _)| !selection.is_pinned(*node));
            marks.extend(shown.map(|&(node, rank)| (node, Mark::Visiting(rank))));
            self.focus = Some(step.head);
        });
        if !matches!(progress, Progress::Running)
            && let Some(preparing) = self.preparing.take()
        {
            // A search that showed no step of its own.
            marks.extend(preparing.cleared(selection));
        }
        let progress = match progress {
            Progress::Running => return (marks, Progress::Running),
            Progress::Finished(solution) => {
                marks.extend(marks_for(&self.visiting, Mark::Traversed, selection));
                self.visiting.clear();
                marks.extend(marks_for(&solution, Mark::Path, selection));
                marks.extend(every_shortest(maze, selection, &solution, &options));
                if options.all_paths
                    && let Some((source, destination)) = selection.endpoints()
                {
                    self.alternatives = Some(spawn_all_paths(maze, source, destination, options.max_paths));
                }
                Progress::Finished(solution)
            }
            Progress::Failed => Progress::Failed,
        };
        self.finished = true;
        self.focus = None;
        (marks, progress)
    }

    /// A description of the finished path search, once.
    pub(crate) fn take_summary(&mut self) -> Option<String> {
        self.summary.take()
    }

    pub(crate) fn is_searching(&self) -> bool {
        self.alternatives.is_some()
    }

    /// Marks for the other paths, once the search for them has finished.
    pub(crate) fn poll_alternatives(&mut self, selection: &Selection) -> Marks {
        let Some(receiver) = &self.alternatives else {
            return vec![];
        };
        match receiver.try_recv() {
            Ok(found) => {
                self.alternatives = None;
                self.summary = Some(summary(&found));
                all_path_marks(&found.paths, selection)
            }
            Err(TryRecvError::Empty) => vec![],
            Err(TryRecvError::Disconnected) => {
                self.alternatives = None;
                vec![]
            }
        }
    }
}

// ── immediate ────────────────────────────────────────────────────────────────

/// Paths being searched for in the background, and the endpoints they join.
type PendingPaths = (Receiver<AllPaths>, (Node, Node));

/// Solving that follows the selection, without animation.
#[derive(Default)]
pub(crate) struct LiveSolve {
    path: Vec<Node>,
    alternatives: Vec<Vec<Node>>,
    pending: Option<PendingPaths>,
    requested: Option<(Node, Node)>,
    summary: Option<String>,
}

impl LiveSolve {
    pub(crate) fn path(&self) -> &[Node] {
        &self.path
    }

    pub(crate) fn take_summary(&mut self) -> Option<String> {
        self.summary.take()
    }

    /// Cells in the shown route; zero when there is none.
    pub(crate) fn path_len(&self) -> usize {
        self.path.len()
    }

    pub(crate) fn is_searching(&self) -> bool {
        self.pending.is_some()
    }

    /// Replaces the shown route with one for the current endpoints.
    pub(crate) fn solve(&mut self, maze: &Maze, selection: &Selection, options: SolveOptions) -> Marks {
        let Some((source, destination)) = selection.endpoints() else {
            return vec![];
        };
        let old = self.path.iter().chain(self.alternatives.iter().flatten());
        let mut marks: Marks = old
            .filter(|node| **node != source && **node != destination)
            .map(|&node| (node, Mark::Open))
            .collect();
        self.alternatives.clear();
        self.requested = None;

        self.path = solve_maze(maze, source, destination, &options);

        let others = every_shortest(maze, selection, &self.path, &options);
        // Kept with the other paths, so that the next solve clears them.
        self.alternatives.push(others.iter().map(|&(node, _)| node).collect());
        marks.extend(others);
        marks.extend(marks_for(&self.path, Mark::Path, selection));
        marks.extend(selection.marks());
        marks
    }

    /// Collects finished searches for other paths and starts the next one when needed.
    pub(crate) fn poll_alternatives(&mut self, maze: &Maze, selection: &Selection, options: SolveOptions) -> Marks {
        let mut marks = vec![];
        if let Some((receiver, endpoints)) = &self.pending {
            match receiver.try_recv() {
                Ok(found) => {
                    if selection.endpoints() == Some(*endpoints) {
                        marks = all_path_marks(&found.paths, selection);
                        self.requested = Some(*endpoints);
                        self.summary = Some(summary(&found));
                        self.alternatives = found.paths;
                    }
                    self.pending = None;
                }
                Err(TryRecvError::Empty) => {}
                Err(TryRecvError::Disconnected) => self.pending = None,
            }
        }
        if options.all_paths
            && self.pending.is_none()
            && let Some((source, destination)) = selection.endpoints()
            && self.requested != Some((source, destination))
        {
            let receiver = spawn_all_paths(maze, source, destination, options.max_paths);
            self.pending = Some((receiver, (source, destination)));
            self.requested = Some((source, destination));
        }
        marks
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::DEFAULT_WEIGHT;
    use crate::maze::{NodeFactory, OPEN, UnitShape};

    fn setup(all_paths: bool) -> (Maze, Selection, SolveOptions) {
        let factory = NodeFactory::new(3, 3);
        let selection = Selection::new(factory.at(0, 0), factory.at(2, 2));
        let options = SolveOptions {
            solver: SolverKind::Bfs,
            heuristic: crate::maze::heuristics::Heuristic::Manhattan,
            weight: DEFAULT_WEIGHT,
            all_paths,
            max_paths: 10,
            heatmap: None,
            show_landmarks: false,
        };
        (Maze::new(UnitShape::Square, 3, 3, OPEN), selection, options)
    }

    #[test]
    fn every_shortest_route_is_marked_and_cleared_again() {
        let (maze, selection, mut options) = setup(false);
        options.solver = SolverKind::FloodAllShortest;
        let mut live = LiveSolve::default();
        let marked = |marks: &Marks, wanted: Mark| {
            let cells = marks.iter().filter(|(_, mark)| *mark == wanted).map(|&(node, _)| node);
            cells.collect::<std::collections::HashSet<_>>().len()
        };
        // Every cell of an open grid between two corners, but the corners themselves.
        assert_eq!(marked(&live.solve(&maze, &selection, options), Mark::Path), 7);
        options.solver = SolverKind::Bfs;
        assert_eq!(marked(&live.solve(&maze, &selection, options), Mark::Open), 7);
    }

    #[test]
    fn an_animated_run_ends_on_the_path_then_adds_the_others() {
        let (maze, selection, options) = setup(true);
        let mut run = Solving::default();
        assert!(!run.start(maze.clone(), &Selection::default(), options));
        assert!(run.start(maze.clone(), &selection, options));

        let mut marks = vec![];
        loop {
            let (new, progress) = run.poll(4, &maze, &selection, options);
            marks.extend(new);
            match progress {
                Progress::Running => std::thread::yield_now(),
                Progress::Finished(solution) => {
                    assert!(!solution.is_empty());
                    break;
                }
                Progress::Failed => panic!("solving failed"),
            }
        }
        assert!(marks.iter().any(|(_, mark)| *mark == Mark::Path));
        assert!(marks.iter().all(|(node, _)| !selection.is_pinned(*node)));
        assert!(run.is_finished() && !run.is_running());

        let others = loop {
            let others = run.poll_alternatives(&selection);
            if !others.is_empty() {
                break others;
            }
            std::thread::yield_now();
        };
        assert!(others.iter().any(|(_, mark)| *mark == Mark::BestPath));
    }

    #[test]
    fn a_landmarks_run_shows_them_before_its_first_visit_and_clears_them() {
        let factory = NodeFactory::new(9, 9);
        let selection = Selection::new(factory.at(0, 0), factory.at(8, 8));
        let maze = Maze::new(UnitShape::Square, 9, 9, OPEN);
        let options = SolveOptions {
            solver: SolverKind::AStar,
            heuristic: crate::maze::heuristics::Heuristic::Landmarks,
            show_landmarks: true,
            ..setup(false).2
        };
        let mut run = Solving::default();
        assert!(run.start(maze.clone(), &selection, options));
        let mut marks = vec![];
        let (mut prepared, mut counted) = (false, 0);
        loop {
            let (new, progress) = run.poll(1, &maze, &selection, options);
            prepared |= run.preparing().is_some();
            counted += usize::from(run.last_was_aside());
            marks.extend(new);
            if !matches!(progress, Progress::Running) {
                break;
            }
        }
        assert!(prepared && counted == run.asides() && counted > 0);
        assert!(run.preparing().is_none());
        let first = |wanted: fn(&Mark) -> bool| marks.iter().position(|(_, mark)| wanted(mark));
        let landmark = first(|mark| *mark == Mark::Landmark).expect("a landmark is shown");
        let measured = first(|mark| matches!(mark, Mark::Measured(_))).expect("measuring is shown");
        let visiting = first(|mark| matches!(mark, Mark::Visiting(_))).expect("the search is shown");
        assert!(landmark < visiting && measured < visiting);
        // Nothing of the preparation is left once the search has begun.
        let mut last = std::collections::HashMap::new();
        last.extend(marks.iter().copied());
        assert!(last.values().all(|mark| !matches!(mark, Mark::Landmark | Mark::Measured(_))));
    }

    #[test]
    fn a_live_solve_clears_the_previous_route() {
        let (maze, mut selection, options) = setup(false);
        let mut live = LiveSolve::default();
        let first = live.solve(&maze, &selection, options);
        let route: Vec<Node> = first.iter().filter(|(_, m)| *m == Mark::Path).map(|(n, _)| *n).collect();
        assert!(!route.is_empty());

        selection.destination = NodeFactory::new(3, 3).at(0, 2);
        let second = live.solve(&maze, &selection, options);
        for node in route.iter().filter(|node| !selection.is_pinned(**node)) {
            assert!(second.contains(&(*node, Mark::Open)));
        }
        assert!(live.poll_alternatives(&maze, &selection, options).is_empty());
    }
}
