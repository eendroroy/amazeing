use crate::maze::Trace;
use crate::maze::helper::frontier_only;
#[cfg(not(target_arch = "wasm32"))]
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::sync::mpsc::{self, Receiver};
#[cfg(not(target_arch = "wasm32"))]
use std::thread::{self, JoinHandle};

/// Collected runs keep every step in memory; above this many cells, steps carry only the cell
/// reached rather than the route to it.
const SHORT_TRACE_CELLS: usize = 10_000;

/// Runs `work`, with short traces when a browser would otherwise run out of memory.
pub(super) fn sized<T>(cells: usize, collected: bool, work: impl FnOnce() -> T) -> T {
    if collected && cells > SHORT_TRACE_CELLS {
        frontier_only(work)
    } else {
        work()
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
        assert_eq!(sized(20_000, true, trace_limit), 1);
        assert_eq!(sized(20_000, false, trace_limit), usize::MAX);
        assert_eq!(sized(100, true, trace_limit), usize::MAX);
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
