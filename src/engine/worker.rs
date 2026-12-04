use crate::maze::helper::linked_only;
use crate::maze::{Node, Rank, Trace};
use std::collections::{HashMap, HashSet};
#[cfg(not(target_arch = "wasm32"))]
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::sync::mpsc::{self, Receiver};
#[cfg(not(target_arch = "wasm32"))]
use std::thread::{self, JoinHandle};

/// Collected runs keep every step in memory; above this many cells, steps carry only the cell
/// reached and the one before it, and [`Routes`] rebuilds the rest during the replay.
const SHORT_TRACE_CELLS: usize = 10_000;

/// Whether a run over `cells` cells records short traces.
pub(super) fn is_short(cells: usize, collected: bool) -> bool {
    collected && cells > SHORT_TRACE_CELLS
}

/// Runs `work`, with short traces when a browser would otherwise run out of memory.
pub(super) fn sized<T>(short: bool, work: impl FnOnce() -> T) -> T {
    if short { linked_only(work) } else { work() }
}

/// The cell each cell was last reached from, as told by short traces.
#[derive(Default)]
pub(super) struct Routes {
    previous: HashMap<Node, Node>,
}

impl Routes {
    /// The full route a short trace stands for.
    pub(super) fn rebuild(&mut self, step: Trace) -> Trace {
        let Some(current) = step.iter().max_by_key(|(_, rank)| **rank).map(|(&node, _)| node) else {
            return step;
        };
        let Some(&before) = step.keys().find(|&&node| node != current) else {
            // A cell on its own, such as a source or a filled dead end, keeps its rank.
            self.previous.remove(&current);
            return step;
        };
        self.previous.insert(current, before);

        let mut route = Trace::from([(current, Rank::MAX)]);
        let mut seen = HashSet::from([current]);
        let (mut node, mut rank) = (current, Rank::MAX);
        while let Some(&before) = self.previous.get(&node) {
            // Links from different moments could in principle form a ring.
            if !seen.insert(before) {
                break;
            }
            rank = rank.saturating_sub(1);
            route.insert(before, rank);
            node = before;
        }
        route
    }
}

pub(super) enum Event<T> {
    Step(Trace),
    Done(T),
}

#[cfg(not(target_arch = "wasm32"))]
struct Cancelled;

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn spawn<T: Send + 'static>(
    work: impl FnOnce(&mut dyn FnMut(Trace)) -> T + Send + 'static,
) -> (Receiver<Event<T>>, JoinHandle<()>) {
    let (sender, receiver) = mpsc::sync_channel(512);
    let handle = thread::spawn(move || {
        let result = catch_unwind(AssertUnwindSafe(|| {
            let mut emit = |step| {
                if sender.send(Event::Step(step)).is_err() {
                    // The public streaming callbacks return (), so unwind only this
                    // worker to stop an abandoned algorithm at its next emission.
                    #[cfg(panic = "unwind")]
                    resume_unwind(Box::new(Cancelled));
                }
            };
            work(&mut emit)
        }));
        match result {
            Ok(value) => {
                let _ = sender.send(Event::Done(value));
            }
            Err(error) if error.is::<Cancelled>() => {}
            Err(error) => resume_unwind(error),
        }
    });
    (receiver, handle)
}

/// A browser has no threads here, so the whole run happens at once and its steps wait to be
/// replayed.
#[cfg(any(target_arch = "wasm32", test))]
pub(super) fn collect<T>(work: impl FnOnce(&mut dyn FnMut(Trace)) -> T) -> Receiver<Event<T>> {
    let (sender, receiver) = mpsc::channel();
    let result = work(&mut |step| {
        let _ = sender.send(Event::Step(step));
    });
    let _ = sender.send(Event::Done(result));
    receiver
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::RecvTimeoutError;
    use std::time::Duration;

    #[test]
    fn only_large_collected_runs_use_short_traces() {
        use crate::maze::helper::trace_limit;
        assert_eq!(sized(is_short(20_000, true), trace_limit), 2);
        assert_eq!(sized(is_short(20_000, false), trace_limit), usize::MAX);
        assert_eq!(sized(is_short(100, true), trace_limit), usize::MAX);
    }

    #[test]
    fn short_traces_rebuild_into_the_full_routes() {
        use crate::engine::dispatch::{GenerateOptions, SolveOptions, generate_maze_stream, solve_maze_stream};
        use crate::engine::{GeneratorKind, SolverKind};
        use crate::maze::heuristics::dijkstra_heuristic;
        use crate::maze::node::WeightDirection;
        use crate::maze::{BLOCK, Maze, NodeFactory, OPEN, UnitShape};
        use clap::ValueEnum;

        fn compare(case: &str, mut run: impl FnMut(&mut dyn FnMut(Trace))) {
            let mut full = vec![];
            run(&mut |step| full.push(step));
            let mut routes = Routes::default();
            let mut rebuilt = vec![];
            linked_only(|| run(&mut |step| rebuilt.push(routes.rebuild(step))));
            assert_eq!(full.len(), rebuilt.len(), "{case}");
            let wrong = full.iter().zip(&rebuilt).filter(|(a, b)| a != b).count();
            assert_eq!(wrong, 0, "{case}: {wrong} of {} steps differ", full.len());
        }

        let factory = NodeFactory::new(11, 11);
        let (source, destination) = (factory.at(1, 1).unwrap(), factory.at(9, 9).unwrap());
        for shape in UnitShape::ALL {
            for &generator in GeneratorKind::value_variants() {
                let blank = Maze::new(shape, 11, 11, BLOCK);
                if generator.refusal(&blank, 1).is_some() {
                    continue;
                }
                let options = GenerateOptions {
                    generator,
                    heuristic: dijkstra_heuristic,
                    jumble_factor: 2,
                    weight_direction: WeightDirection::Backward,
                    max_extra_cycles: 3,
                    braid: 25,
                    sparse: 0,
                    mix: 50,
                    seed: 4,
                };
                compare(&format!("{shape} {generator}"), |emit| {
                    generate_maze_stream(&mut blank.clone(), &[source], Some(destination), &options, emit);
                });
            }

            let mut maze = Maze::new(shape, 11, 11, OPEN);
            for (row, cells) in maze.data.iter_mut().enumerate() {
                for cell in cells.iter_mut().skip(row % 3).step_by(4) {
                    *cell = BLOCK;
                }
            }
            maze[source] = OPEN;
            maze[destination] = OPEN;
            for &solver in SolverKind::value_variants() {
                let options = SolveOptions {
                    solver,
                    heuristic: dijkstra_heuristic,
                    weight: 2.0,
                    all_paths: false,
                    max_paths: 1,
                    heatmap: None,
                };
                compare(&format!("{shape} {solver}"), |emit| {
                    solve_maze_stream(&maze, source, destination, &options, emit);
                });
            }
        }
    }

    #[test]
    fn collected_runs_replay_every_step_then_the_result() {
        let receiver = collect(|emit| {
            emit(Trace::new());
            7
        });
        assert!(matches!(receiver.try_recv().unwrap(), Event::Step(_)));
        assert!(matches!(receiver.try_recv().unwrap(), Event::Done(7)));
        assert!(receiver.try_recv().is_err());
    }

    #[test]
    fn events_arrive_in_order_before_completion() {
        let (receiver, worker) = spawn(|emit| {
            emit(Trace::new());
            emit(Trace::new());
            42
        });
        assert!(matches!(receiver.recv().unwrap(), Event::Step(_)));
        assert!(matches!(receiver.recv().unwrap(), Event::Step(_)));
        assert!(matches!(receiver.recv().unwrap(), Event::Done(42)));
        worker.join().unwrap();
    }

    #[test]
    fn reset_disconnects_and_stops_a_backpressured_worker() {
        let (receiver, worker) = spawn(|emit| {
            loop {
                emit(Trace::new());
            }
        });
        assert!(matches!(receiver.recv_timeout(Duration::from_secs(2)), Ok(Event::Step(_))));
        drop(receiver);
        worker.join().unwrap();
    }

    #[test]
    fn real_worker_failures_are_not_treated_as_completion() {
        let (receiver, worker) = spawn::<()>(|_| panic!("worker failure"));
        assert!(matches!(receiver.recv_timeout(Duration::from_secs(2)), Err(RecvTimeoutError::Disconnected)));
        assert!(worker.join().is_err());
    }
}
