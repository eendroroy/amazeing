//! What drawing the effects takes, counted in tests alone, so that a cheaper way of drawing can show what it saves.

/// A kind of work.
#[derive(Debug, Clone, Copy)]
pub(super) enum Work {
    /// Cells whose look was worked out.
    Looked,
    /// Rings worked out exactly on a cell.
    Rings,
    /// Corners written into the mesh.
    Corners,
    /// Neighbours asked about while the open doors are worked out.
    Neighbours,
}

#[cfg(test)]
thread_local! {
    static DONE: std::cell::Cell<[usize; 4]> = const { std::cell::Cell::new([0; 4]) };
}

/// Notes `count` more of a kind of work.
#[inline]
pub(super) fn note(work: Work, count: usize) {
    #[cfg(test)]
    DONE.with(|done| {
        let mut all = done.get();
        all[work as usize] += count;
        done.set(all);
    });
    #[cfg(not(test))]
    let _ = (work, count);
}

/// The work noted since this was last asked, in the order of [`Work`].
#[cfg(test)]
pub(super) fn taken() -> [usize; 4] {
    DONE.with(std::cell::Cell::take)
}
