//! The few most recently made layouts, kept so that every cell of a grid can share one.

use std::rc::Rc;

/// Layouts kept at once, in each cache.
const KEPT: usize = 4;

/// Layouts by key, newest first. Each layout keeps one on each thread.
pub(super) struct LayoutCache<K, V> {
    kept: Vec<(K, Rc<V>)>,
}

impl<K, V> LayoutCache<K, V> {
    pub(super) const fn new() -> Self {
        Self { kept: Vec::new() }
    }
}

impl<K: PartialEq, V> LayoutCache<K, V> {
    /// The layout for `key`, made with `make` if it is not kept. Making one drops the oldest
    /// once [`KEPT`] are kept.
    pub(super) fn get_or_make(&mut self, key: K, make: impl FnOnce() -> V) -> Rc<V> {
        if let Some((_, layout)) = self.kept.iter().find(|(other, _)| *other == key) {
            return layout.clone();
        }
        let layout = Rc::new(make());
        self.kept.truncate(KEPT - 1);
        self.kept.insert(0, (key, layout.clone()));
        layout
    }
}

/// The layout for `key`, made by the pure `make` only when this thread has none kept for it. Each call site keeps
/// its own few layouts, of its own type.
///
/// `memo!((rows, cols, seed) => Voronoi::new(rows, cols, seed); (usize, usize, u32) => Voronoi)` gives an
/// `Rc<Voronoi>`.
macro_rules! memo {
    ($key:expr => $make:expr; $key_type:ty => $layout:ty) => {{
        thread_local! {
            static KEPT: ::std::cell::RefCell<$crate::maze::layout_cache::LayoutCache<$key_type, $layout>> =
                const { ::std::cell::RefCell::new($crate::maze::layout_cache::LayoutCache::new()) };
        }
        KEPT.with_borrow_mut(|kept| kept.get_or_make($key, || $make))
    }};
}
pub(super) use memo;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kept_layout_is_shared_and_the_oldest_is_dropped() {
        let mut cache = LayoutCache::new();
        let mut made = 0;
        let mut get = |cache: &mut LayoutCache<usize, usize>, key| {
            cache.get_or_make(key, || {
                made += 1;
                key * 10
            })
        };
        let first = get(&mut cache, 1);
        assert!(Rc::ptr_eq(&first, &get(&mut cache, 1)));
        for key in 2..=KEPT {
            get(&mut cache, key);
        }
        assert!(Rc::ptr_eq(&first, &get(&mut cache, 1)), "still kept with {KEPT} in");
        get(&mut cache, KEPT + 1);
        assert!(!Rc::ptr_eq(&first, &get(&mut cache, 1)), "the oldest went first");
        assert_eq!(*get(&mut cache, 1), 10);
        assert_eq!(made, KEPT + 2);
    }
}
