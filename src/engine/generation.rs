use crate::engine::dispatch::{GenerateOptions, generate_maze_stream};
use crate::engine::playback::{Playback, Progress};
use crate::engine::worker::sized;
use crate::engine::{Mark, Marks, Selection};
use crate::maze::{Maze, Node, Trace};
use std::collections::{HashMap, HashSet};

/// An animated maze generation.
#[derive(Default)]
pub(crate) struct Generation {
    playback: Playback<Maze>,
    /// One trace per walker, keyed by the walker's root.
    walkers: HashMap<Node, Trace>,
    /// The most recently visited cell, used as the centre of visual effects.
    focus: Option<Node>,
    finished: bool,
}

impl Generation {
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

    /// Starts generating if enough cells are selected.
    pub(crate) fn start(&mut self, mut maze: Maze, selection: &Selection, options: GenerateOptions) -> bool {
        if !options.can_start(selection) || options.generator.refusal(&maze, selection.sources.len()).is_some() {
            return false;
        }
        self.walkers.clear();
        self.focus = selection.source();
        let selection = selection.clone();
        self.playback.start(move |emit| {
            let cells = maze.rows() * maze.cols();
            sized(cells, cfg!(target_arch = "wasm32"), || {
                generate_maze_stream(&mut maze, &selection.sources, selection.destination, &options, emit);
            });
            maze
        });
        true
    }

    pub(crate) fn poll(&mut self, max_steps: usize, selection: &Selection) -> (Marks, Progress<Maze>) {
        let mut marks = vec![];
        let progress = self.playback.poll(max_steps, |step| {
            if let Some(frontier) = apply_step(step, &mut self.walkers, selection, &mut marks) {
                self.focus = Some(frontier);
            }
        });
        if !matches!(progress, Progress::Running) {
            self.finished = matches!(progress, Progress::Finished(_));
            self.walkers.clear();
            self.focus = None;
        }
        (marks, progress)
    }
}

/// Replaces one walker's highlighted trace without disturbing the others, returning its frontier.
fn apply_step(
    step: Trace,
    walkers: &mut HashMap<Node, Trace>,
    selection: &Selection,
    marks: &mut Marks,
) -> Option<Node> {
    let root = step.iter().min_by_key(|(_, rank)| **rank).map(|(node, _)| *node)?;
    let frontier = step.iter().max_by_key(|(_, rank)| **rank).map(|(node, _)| *node);

    if let Some(old) = walkers.get(&root) {
        let others: HashSet<Node> = walkers
            .iter()
            .filter(|(key, _)| **key != root)
            .flat_map(|(_, trace)| trace.keys().copied())
            .collect();
        let left = old
            .keys()
            .filter(|node| !step.contains_key(node) && !others.contains(node) && !selection.is_pinned(**node));
        marks.extend(left.map(|&node| (node, Mark::Open)));
    }

    let visiting = step.iter().filter(|(node, _)| !selection.is_pinned(**node));
    marks.extend(visiting.map(|(&node, &rank)| (node, Mark::Visiting(rank))));

    walkers.insert(root, step);
    frontier
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::GeneratorKind;
    use crate::maze::heuristics::manhattan_heuristic;
    use crate::maze::node::WeightDirection;
    use crate::maze::{BLOCK, NodeFactory, OPEN, UnitShape};

    fn options(generator: GeneratorKind) -> GenerateOptions {
        GenerateOptions {
            generator,
            heuristic: manhattan_heuristic,
            jumble_factor: 0,
            weight_direction: WeightDirection::Forward,
            max_extra_cycles: 0,
            braid: 0,
            seed: 1,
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
                Progress::Finished(maze) => break maze,
                Progress::Failed => panic!("generation failed"),
            }
        };
        assert!(painted > 0);
        assert_eq!(maze[source], OPEN);
        assert!(run.is_finished() && !run.is_running());
        assert_eq!(run.focus(), None);
    }
}
