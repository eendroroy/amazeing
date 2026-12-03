use crate::engine::worker::{self, Event};
use crate::maze::Trace;
use std::sync::mpsc::{Receiver, TryRecvError};

/// How a background run ended during the latest poll.
#[derive(Debug)]
pub(crate) enum Progress<T> {
    Running,
    Finished(T),
    /// The worker stopped without producing a result.
    Failed,
}

/// Start, pause and consume one streamed run.
pub(super) struct Playback<T> {
    events: Option<Receiver<Event<T>>>,
    paused: bool,
}

impl<T> Default for Playback<T> {
    fn default() -> Self {
        Self { events: None, paused: false }
    }
}

impl<T: Send + 'static> Playback<T> {
    pub(super) fn start(&mut self, work: impl FnOnce(&mut dyn FnMut(Trace)) -> T + Send + 'static) {
        #[cfg(not(target_arch = "wasm32"))]
        let events = worker::spawn(work).0;
        #[cfg(target_arch = "wasm32")]
        let events = worker::collect(work);
        self.events = Some(events);
        self.paused = false;
    }

    pub(super) fn is_running(&self) -> bool {
        self.events.is_some()
    }

    pub(super) fn is_paused(&self) -> bool {
        self.paused
    }

    pub(super) fn toggle_pause(&mut self) {
        self.paused = !self.paused;
    }

    /// Handles at most `max_steps` waiting steps, so the caller stays responsive.
    pub(super) fn poll(&mut self, max_steps: usize, mut step: impl FnMut(Trace)) -> Progress<T> {
        if self.paused {
            return Progress::Running;
        }
        for _ in 0..max_steps {
            let Some(events) = &self.events else { break };
            match events.try_recv() {
                Ok(Event::Step(trace)) => step(trace),
                Ok(Event::Done(result)) => {
                    self.events = None;
                    return Progress::Finished(result);
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    self.events = None;
                    return Progress::Failed;
                }
            }
        }
        Progress::Running
    }
}
