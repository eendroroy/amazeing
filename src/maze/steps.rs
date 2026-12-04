//! Running an algorithm a step at a time.
//!
//! Every generator and solver is an `async` function that waits after each step it shows. Nothing
//! here uses threads or an async runtime: a [`Run`] polls the function once for each step, so
//! work happens only when the next step is asked for.

use crate::maze::{Trace, Tracer};
use std::cell::Cell;
use std::future::{Future, poll_fn};
use std::pin::{Pin, pin};
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

/// Where a running algorithm puts its steps.
#[derive(Clone)]
pub struct Emitter(Option<Rc<Cell<Option<Trace>>>>);

impl Emitter {
    /// Whether anyone is looking; steps need not be built otherwise.
    pub(crate) fn wants(&self) -> bool {
        self.0.is_some()
    }

    /// Shows a step and waits until the next one is asked for.
    pub(crate) async fn emit(&self, step: Trace) {
        let Some(slot) = &self.0 else { return };
        slot.set(Some(step));
        let mut waited = false;
        poll_fn(|_| {
            if std::mem::replace(&mut waited, true) {
                Poll::Ready(())
            } else {
                Poll::Pending
            }
        })
        .await;
    }
}

/// What the next stretch of a run gave.
#[derive(Debug)]
pub enum Step<T> {
    Trace(Trace),
    Done(T),
}

fn advance<F: Future + ?Sized>(future: Pin<&mut F>, slot: &Cell<Option<Trace>>) -> Step<F::Output> {
    match future.poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(result) => Step::Done(result),
        // Only emitting a step waits.
        Poll::Pending => Step::Trace(slot.take().expect("an algorithm waits only on its steps")),
    }
}

/// An algorithm that can be advanced one step at a time.
pub struct Run<T> {
    future: Pin<Box<dyn Future<Output = T>>>,
    slot: Rc<Cell<Option<Trace>>>,
}

impl<T: 'static> Run<T> {
    pub fn new(work: impl AsyncFnOnce(&Emitter) -> T + 'static) -> Self {
        let slot = Rc::new(Cell::new(None));
        let emitter = Emitter(Some(slot.clone()));
        Self {
            future: Box::pin(async move { work(&emitter).await }),
            slot,
        }
    }

    /// Runs to the next step, or to the end. Must not be called again once done.
    pub fn step(&mut self) -> Step<T> {
        advance(self.future.as_mut(), &self.slot)
    }
}

/// Runs `work` to its end, handing every step to `emit`.
pub(crate) fn streamed<T>(emit: &mut dyn FnMut(Trace), work: impl AsyncFnOnce(&Emitter) -> T) -> T {
    let slot = Rc::new(Cell::new(None));
    let emitter = Emitter(Some(slot.clone()));
    let mut future = pin!(work(&emitter));
    loop {
        match advance(future.as_mut(), &slot) {
            Step::Trace(step) => emit(step),
            Step::Done(result) => return result,
        }
    }
}

/// Runs `work` to its end without building any steps.
pub(crate) fn finished<T>(work: impl AsyncFnOnce(&Emitter) -> T) -> T {
    let emitter = Emitter(None);
    let mut future = pin!(work(&emitter));
    match advance(future.as_mut(), &Cell::new(None)) {
        Step::Done(result) => result,
        Step::Trace(_) => unreachable!("nothing is emitted without a listener"),
    }
}

/// Runs `work` to its end, collecting its steps if a tracer was given.
pub(crate) fn traced<T>(tracer: &mut Option<Tracer>, work: impl AsyncFnOnce(&Emitter) -> T) -> T {
    match tracer {
        Some(tracer) => streamed(&mut |step| tracer.push(step), work),
        None => finished(work),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn work_happens_only_as_steps_are_asked_for() {
        let done = Rc::new(Cell::new(0));
        let counted = done.clone();
        let mut run = Run::new(async move |steps| {
            for _ in 0..3 {
                counted.set(counted.get() + 1);
                steps.emit(Trace::new()).await;
            }
            "end"
        });
        assert_eq!(done.get(), 0);
        for expected in 1..=3 {
            assert!(matches!(run.step(), Step::Trace(_)));
            assert_eq!(done.get(), expected);
        }
        assert!(matches!(run.step(), Step::Done("end")));
    }
}
