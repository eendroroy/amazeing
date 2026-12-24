//! Writing sheets a step at a time, so that a browser, which has no second thread, can go on drawing.

use super::pdf::Document;
use super::set::{Made, Set};
use super::{Entry, Layout, draw_page, page_size};
use std::time::Duration;
use web_time::Instant;

/// Sheets being written.
pub(crate) struct Job {
    /// The mazes still to make, and whether each missed the difficulty asked for.
    waiting: Box<dyn Iterator<Item = (Entry, bool)> + Send>,
    entries: Vec<Entry>,
    missed: usize,
    layout: Layout,
    document: Document,
    /// Pages drawn so far.
    drawn: usize,
}

/// Finished sheets.
pub(crate) struct Printed {
    /// The bytes of the PDF.
    pub(crate) bytes: Vec<u8>,
    /// How many mazes are only the closest found to the difficulty asked for.
    pub(crate) missed: usize,
}

impl Job {
    fn new(waiting: impl Iterator<Item = (Entry, bool)> + Send + 'static, layout: Layout) -> Self {
        Self {
            waiting: Box::new(waiting),
            entries: vec![],
            missed: 0,
            layout,
            document: Document::new(page_size(layout.paper)),
            drawn: 0,
        }
    }

    /// A sheet of one maze that is there already.
    pub(crate) fn of_one(entry: Entry, layout: Layout) -> Self {
        Self::new(std::iter::once((entry, false)), layout)
    }

    /// Sheets of `count` mazes of `set`, one seed each from `seed` on.
    pub(crate) fn of_set(set: Set, seed: u32, count: u32, layout: Layout) -> Self {
        let made = (0..count).map(move |number| {
            let Made { entry, missed, .. } = set.make(seed.wrapping_add(number));
            (entry, missed)
        });
        Self::new(made, layout)
    }

    /// Makes one maze or draws one page; the sheets once all are done.
    fn step(&mut self) -> Option<Printed> {
        if let Some((entry, missed)) = self.waiting.next() {
            self.entries.push(entry);
            self.missed += usize::from(missed);
        } else if self.drawn < self.layout.pages(self.entries.len()) {
            draw_page(&mut self.document, &self.entries, self.layout, self.drawn);
            self.drawn += 1;
        } else {
            return Some(Printed {
                bytes: self.document.bytes(),
                missed: self.missed,
            });
        }
        None
    }

    /// Goes on for about `time`, a step at least; the sheets once they are done.
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub(crate) fn work_for(&mut self, time: Duration) -> Option<Printed> {
        let start = Instant::now();
        loop {
            let printed = self.step();
            if printed.is_some() || start.elapsed() >= time {
                return printed;
            }
        }
    }

    /// Does all that is left in one go.
    pub(crate) fn finish(mut self) -> Printed {
        loop {
            if let Some(printed) = self.step() {
                return printed;
            }
        }
    }
}
