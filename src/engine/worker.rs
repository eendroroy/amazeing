use crate::maze::Trace;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::sync::mpsc::{self, Receiver};
use std::thread::{self, JoinHandle};

pub(super) enum Event<T> {
    Step(Trace),
    Done(T),
}

struct Cancelled;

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

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::RecvTimeoutError;
    use std::time::Duration;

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
