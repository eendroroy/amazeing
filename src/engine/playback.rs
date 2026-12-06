use crate::maze::Trace;
use crate::maze::steps::{Run, Step};
use std::panic::{AssertUnwindSafe, catch_unwind};

/// How a run ended during the latest poll.
#[derive(Debug)]
pub(crate) enum Progress<T> {
    Running,
    Finished(T),
    /// The run stopped without producing a result.
    Failed,
}

/// Start, pause and consume one run. The algorithm does its work only as steps are asked for,
/// so nothing is computed ahead of what is shown.
pub(super) struct Playback<T> {
    run: Option<Run<T>>,
    paused: bool,
}

impl<T> Default for Playback<T> {
    fn default() -> Self {
        Self { run: None, paused: false }
    }
}

impl<T: 'static> Playback<T> {
    pub(super) fn start(&mut self, run: Run<T>) {
        self.run = Some(run);
        self.paused = false;
    }

    pub(super) fn is_running(&self) -> bool {
        self.run.is_some()
    }

    pub(super) fn is_paused(&self) -> bool {
        self.paused
    }

    pub(super) fn toggle_pause(&mut self) {
        self.paused = !self.paused;
    }

    /// Takes at most `max_steps` steps, so the caller stays responsive.
    pub(super) fn poll(&mut self, max_steps: usize, mut step: impl FnMut(Trace)) -> Progress<T> {
        if self.paused {
            return Progress::Running;
        }
        for _ in 0..max_steps {
            let Some(run) = &mut self.run else { break };
            // A run that panicked is dropped and never resumed.
            match catch_unwind(AssertUnwindSafe(|| run.step())) {
                Ok(Step::Trace(trace)) => step(trace),
                Ok(Step::Done(result)) => {
                    self.run = None;
                    return Progress::Finished(result);
                }
                Err(_) => {
                    self.run = None;
                    return Progress::Failed;
                }
            }
        }
        Progress::Running
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maze::Node;

    #[test]
    fn steps_come_in_order_before_the_result() {
        let mut playback = Playback::default();
        playback.start(Run::new(async |steps| {
            steps.emit_cell(Node::default()).await;
            steps.emit_cell(Node::default()).await;
            42
        }));
        let mut seen = 0;
        assert!(matches!(playback.poll(1, |_| seen += 1), Progress::Running));
        assert_eq!(seen, 1);
        playback.toggle_pause();
        assert!(matches!(playback.poll(9, |_| seen += 1), Progress::Running));
        assert_eq!(seen, 1);
        playback.toggle_pause();
        assert!(matches!(playback.poll(9, |_| seen += 1), Progress::Finished(42)));
        assert_eq!(seen, 2);
        assert!(!playback.is_running());
    }

    #[test]
    fn a_failed_run_is_not_treated_as_completion() {
        let mut playback = Playback::<()>::default();
        playback.start(Run::new(async |_| panic!("failure")));
        assert!(matches!(playback.poll(1, |_| {}), Progress::Failed));
        assert!(!playback.is_running());
    }
}
