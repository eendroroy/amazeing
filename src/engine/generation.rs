use crate::engine::dispatch::{GenerateOptions, Made, generation_run};
use crate::engine::playback::{Playback, Progress};
use crate::engine::{Mark, Marks, Selection};
use crate::maze::{Maze, Node, Trace};
use std::collections::{HashMap, HashSet};

/// An animated maze generation.
#[derive(Default)]
pub(crate) struct Generation {
    playback: Playback<Made>,
    walkers: Walkers,
    /// The most recently visited cell, used as the centre of visual effects.
    focus: Option<Node>,
    finished: bool,
}

impl Generation {
    pub(crate) fn is_running(&self) -> bool {
        self.playback.is_running()
    }

    #[cfg(test)]
    pub(super) fn is_finished(&self) -> bool {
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

    /// Starts generating if enough cells are selected.
    pub(crate) fn start(&mut self, maze: Maze, selection: &Selection, options: GenerateOptions) -> bool {
        if !options.can_start(selection)
            || options.generator.refusal(&maze, selection.sources.len()).is_some()
            || options
                .symmetry_refusal(&maze, &selection.sources, selection.destination)
                .is_some()
        {
            return false;
        }
        self.walkers.clear();
        self.focus = selection.source();
        let run = generation_run(maze, selection.sources.clone(), selection.destination, options);
        self.playback.start(run);
        true
    }

    pub(crate) fn poll(&mut self, max_steps: usize, selection: &Selection) -> (Marks, Progress<Made>) {
        let mut marks = vec![];
        let progress = self.playback.poll(max_steps, |step| {
            self.focus = Some(apply_step(step, &mut self.walkers, selection, &mut marks));
        });
        if !matches!(progress, Progress::Running) {
            self.finished = matches!(progress, Progress::Finished(_));
            self.walkers.clear();
            self.focus = None;
        }
        (marks, progress)
    }
}

/// The cells each walker shows, keyed by the walker's root.
#[derive(Default)]
struct Walkers {
    routes: HashMap<Node, HashSet<Node>>,
    /// How many walkers show each cell.
    shown: HashMap<Node, u32>,
}

impl Walkers {
    fn clear(&mut self) {
        self.routes.clear();
        self.shown.clear();
    }
}

/// Moves one walker on without disturbing the others, returning the cell it reached.
fn apply_step(step: Trace, walkers: &mut Walkers, selection: &Selection, marks: &mut Marks) -> Node {
    let Walkers { routes, shown } = walkers;
    for node in step.blocked {
        let mut left = shown.remove(&node).unwrap_or(0);
        // Most often the walker that began there; the rest are only looked through for others.
        if routes.get_mut(&node).is_some_and(|route| route.remove(&node)) {
            left -= 1;
        }
        for route in routes.values_mut() {
            if left == 0 {
                break;
            }
            left -= u32::from(route.remove(&node));
        }
        if !selection.is_pinned(node) {
            marks.push((node, Mark::Block));
        }
    }
    let route = routes.entry(step.root).or_default();
    for node in step.removed {
        if route.remove(&node)
            && let Some(count) = shown.get_mut(&node)
        {
            *count -= 1;
            if *count == 0 {
                shown.remove(&node);
                if !selection.is_pinned(node) {
                    marks.push((node, Mark::Open));
                }
            }
        }
    }
    for (node, rank) in step.shown {
        if route.insert(node) {
            *shown.entry(node).or_insert(0) += 1;
        }
        if !selection.is_pinned(node) {
            marks.push((node, Mark::Visiting(rank)));
        }
    }
    step.head
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::GeneratorKind;

    use crate::maze::{BLOCK, NodeFactory, OPEN, UnitShape};

    fn options(generator: GeneratorKind) -> GenerateOptions {
        GenerateOptions {
            generator,
            ..Default::default()
        }
    }

    #[test]
    fn a_run_paints_steps_and_hands_back_the_maze() {
        let source = NodeFactory::new(5, 5).at(2, 2).unwrap();
        let selection = Selection::new(Some(source), None);
        let mut run = Generation::default();
        let blank = Maze::new(UnitShape::Square, 5, 5, BLOCK);

        assert!(!run.start(blank.clone(), &Selection::default(), options(GeneratorKind::Dfs)));
        assert!(!run.start(blank.clone(), &selection, options(GeneratorKind::AStar)));
        assert!(run.start(blank, &selection, options(GeneratorKind::Dfs)));
        assert_eq!(run.focus(), Some(source));

        let mut painted = 0;
        let maze = loop {
            let (marks, progress) = run.poll(4, &selection);
            assert!(marks.iter().all(|(node, _)| *node != source));
            painted += marks.len();
            match progress {
                Progress::Running => std::thread::yield_now(),
                Progress::Finished(made) => break made.maze,
                Progress::Failed => panic!("generation failed"),
            }
        };
        assert!(painted > 0);
        assert_eq!(maze[source], OPEN);
        assert!(run.is_finished() && !run.is_running());
        assert_eq!(run.focus(), None);
    }
}
