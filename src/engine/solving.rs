use crate::engine::dispatch::{SolveOptions, solve_maze, solve_maze_stream, spawn_all_paths};
use crate::engine::playback::{Playback, Progress};
use crate::engine::{Mark, Marks, Selection, SolverKind};
use crate::maze::paths::AllPaths;
use crate::maze::{Maze, Node, Trace, fillers};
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
    trace: Trace,
    alternatives: Option<Receiver<AllPaths>>,
    summary: Option<String>,
    /// The most recently visited cell, used as the centre of visual effects.
    focus: Option<Node>,
    finished: bool,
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

    pub(crate) fn toggle_pause(&mut self) {
        self.playback.toggle_pause();
    }

    /// Starts solving if both ends are selected.
    pub(crate) fn start(&mut self, maze: Maze, selection: &Selection, options: SolveOptions) -> bool {
        let Some((source, destination)) = selection.endpoints() else {
            return false;
        };
        self.trace.clear();
        self.focus = Some(source);
        // A random walk takes many times more steps than there are cells, so keep them short.
        let walks = matches!(options.solver, SolverKind::RandomMouse | SolverKind::Pledge);
        let size = if walks { usize::MAX } else { maze.rows() * maze.cols() };
        self.playback
            .start(size, move |emit| solve_maze_stream(&maze, source, destination, &options, emit));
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
            marks.extend(marks_for(self.trace.keys(), Mark::Traversed, selection));
            self.trace = step;
            if let Some((peak, _)) = self.trace.iter().max_by_key(|(_, rank)| **rank) {
                self.focus = Some(*peak);
            }
            let visiting = self.trace.iter().filter(|(node, _)| !selection.is_pinned(**node));
            marks.extend(visiting.map(|(&node, &rank)| (node, Mark::Visiting(rank))));
        });
        let progress = match progress {
            Progress::Running => return (marks, Progress::Running),
            Progress::Finished(solution) => {
                marks.extend(marks_for(self.trace.keys(), Mark::Traversed, selection));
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
    use crate::maze::heuristics::manhattan_heuristic;
    use crate::maze::{NodeFactory, OPEN, UnitShape};

    fn setup(all_paths: bool) -> (Maze, Selection, SolveOptions) {
        let factory = NodeFactory::new(3, 3);
        let selection = Selection::new(factory.at(0, 0), factory.at(2, 2));
        let options = SolveOptions {
            solver: SolverKind::Bfs,
            heuristic: manhattan_heuristic,
            weight: DEFAULT_WEIGHT,
            all_paths,
            max_paths: 10,
            heatmap: None,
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
