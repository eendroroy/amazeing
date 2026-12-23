//! Running an algorithm a step at a time.
//!
//! Every generator and solver is an `async` function that waits after each step it shows. Nothing
//! here uses threads or an async runtime: a [`Run`] polls the function once for each step, so
//! work happens only when the next step is asked for.
//!
//! An algorithm shows the route of a walker, from where it began to the cell just reached. A step
//! hands on only how that route changed since the walker's last one, so a long route costs only
//! what changed to show.

use crate::maze::{Node, Phase, Rank, Trace};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::future::{Future, poll_fn};
use std::hash::{BuildHasherDefault, Hasher};
use std::pin::{Pin, pin};
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

/// How many cells back from the head ranks tell apart; cells further back share the lowest rank.
pub const SHOWN_DEPTH: usize = 32;

/// The rank shared by every cell `SHOWN_DEPTH` or more cells behind the head.
const LOWEST_RANK: Rank = Rank::MAX - SHOWN_DEPTH as Rank;

/// The rank of a cell `distance` cells behind the head.
fn rank_at(distance: usize) -> Rank {
    Rank::MAX - distance.min(SHOWN_DEPTH) as Rank
}

/// Whose routes the steps of a run belong to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Walkers {
    /// One walker: each route replaces the one before, as a solver's do.
    One,
    /// A walker for each first cell, as when a generator grows from several sources.
    PerRoot,
    /// Only the cell each step reaches matters, so routes are neither built nor compared.
    Heads,
}

/// A cell as a single number, to look it up quickly.
fn key(node: Node) -> u64 {
    ((node.row as u64) << 32) | node.col as u64
}

/// Hashes a cell key with one multiplication; keys are already spread over the grid.
#[derive(Default)]
struct KeyHasher(u64);

impl Hasher for KeyHasher {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.0 = (self.0.rotate_left(8) ^ u64::from(byte)).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        }
    }

    fn write_u64(&mut self, value: u64) {
        self.0 = (value ^ (value >> 29)).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    }
}

type ByKey<V> = HashMap<u64, V, BuildHasherDefault<KeyHasher>>;

/// What a walker's route holds of one cell.
#[derive(Clone, Copy)]
struct Entry {
    /// How many times the cell is on the route; a walk may come back to it.
    count: u32,
    /// The rank last shown, if the cell was on the route before this step.
    shown: Option<Rank>,
    /// The rank on the new route, set once per step.
    next: Rank,
    /// The step that last set `next`.
    stamp: u32,
}

/// The route a walker showed last.
#[derive(Default)]
struct Route {
    cells: Vec<Node>,
    entries: ByKey<Entry>,
    stamp: u32,
    /// The cells to look at in a step, kept to avoid allocating each time.
    candidates: Vec<Node>,
}

impl Route {
    /// Moves on to `next`, returning the cells taken off the route and the cells newly on it or
    /// ranked differently.
    fn advance(&mut self, next: &[Node]) -> (Vec<Node>, Vec<(Node, Rank)>) {
        let Self {
            cells,
            entries,
            stamp,
            candidates,
        } = self;
        let kept = cells.iter().zip(next).take_while(|(old, new)| old == new).count();
        *stamp = stamp.wrapping_add(1);
        candidates.clear();

        for &node in &next[kept..] {
            let entry = entries.entry(key(node)).or_insert(Entry {
                count: 0,
                shown: None,
                next: LOWEST_RANK,
                stamp: stamp.wrapping_sub(1),
            });
            entry.count += 1;
        }
        for &node in &cells[kept..] {
            if let Some(entry) = entries.get_mut(&key(node)) {
                entry.count -= 1;
            }
        }

        // A cell's rank comes from its last place on the route, so cells are ranked newest first,
        // and only the first sight of each counts. Only cells off the common start, or near
        // either head, can change.
        let near_head = next.len().saturating_sub(SHOWN_DEPTH);
        let old_near_head = cells.len().saturating_sub(SHOWN_DEPTH);
        let ranked = next[near_head..]
            .iter()
            .rev()
            .enumerate()
            .map(|(distance, &node)| (node, rank_at(distance)));
        let rest = next[kept.min(near_head)..near_head]
            .iter()
            .chain(&cells[kept.min(old_near_head)..])
            .map(|&node| (node, LOWEST_RANK));
        for (node, rank) in ranked.chain(rest) {
            if let Some(entry) = entries.get_mut(&key(node))
                && entry.stamp != *stamp
            {
                entry.stamp = *stamp;
                entry.next = rank;
                candidates.push(node);
            }
        }

        let (mut removed, mut shown) = (vec![], vec![]);
        for &node in candidates.iter() {
            let id = key(node);
            let entry = entries.get_mut(&id).expect("every candidate has an entry");
            if entry.count == 0 {
                if entry.shown.is_some() {
                    removed.push(node);
                }
                entries.remove(&id);
            } else if entry.shown != Some(entry.next) {
                entry.shown = Some(entry.next);
                shown.push((node, entry.next));
            }
        }
        cells.truncate(kept);
        cells.extend_from_slice(&next[kept..]);
        (removed, shown)
    }
}

/// What a running algorithm and whoever takes its steps share.
struct Shared {
    slot: Cell<Option<Trace>>,
    walkers: Walkers,
    /// The last route of each walker, by its first cell; a single walker is kept under the default cell.
    routes: RefCell<HashMap<Node, Route>>,
    /// Kept to build routes in without allocating each time.
    scratch: RefCell<Vec<Node>>,
    /// What replaying the steps gives for each walker, checked against its whole route.
    #[cfg(all(test, debug_assertions))]
    replayed: RefCell<HashMap<Node, HashMap<Node, Rank>>>,
}

impl Shared {
    fn new(walkers: Walkers) -> Rc<Self> {
        Rc::new(Self {
            slot: Cell::new(None),
            walkers,
            routes: RefCell::default(),
            scratch: RefCell::default(),
            #[cfg(all(test, debug_assertions))]
            replayed: RefCell::default(),
        })
    }

    /// The step from the walker's last route to `route`, which is not empty.
    fn step(&self, route: &[Node]) -> Trace {
        let (root, head) = (route[0], route[route.len() - 1]);
        let walker = match self.walkers {
            Walkers::One => Node::default(),
            Walkers::PerRoot => root,
            Walkers::Heads => {
                return Trace { root, head, ..Trace::default() };
            }
        };
        let (removed, shown) = self.routes.borrow_mut().entry(walker).or_default().advance(route);
        let step = Trace {
            root,
            head,
            removed,
            shown,
            ..Trace::default()
        };
        #[cfg(all(test, debug_assertions))]
        self.check(walker, &step, route);
        step
    }

    /// Replays `step` and compares the result with the ranks of the whole route.
    #[cfg(all(test, debug_assertions))]
    fn check(&self, key: Node, step: &Trace, route: &[Node]) {
        let mut replayed = self.replayed.borrow_mut();
        let shown = replayed.entry(key).or_default();
        for node in &step.removed {
            assert!(shown.remove(node).is_some(), "{node:?} was taken off without being shown");
        }
        shown.extend(step.shown.iter().copied());
        let mut expected = HashMap::new();
        for (distance, &node) in route.iter().rev().enumerate() {
            expected.entry(node).or_insert(rank_at(distance));
        }
        assert_eq!(*shown, expected, "replayed steps differ from the route");
    }
}

/// Where a running algorithm puts its steps.
#[derive(Clone)]
pub struct Emitter(Option<Rc<Shared>>);

impl Emitter {
    /// Whether anyone is looking; steps need not be built otherwise.
    pub(super) fn wants(&self) -> bool {
        self.0.is_some()
    }

    /// Shows the route from where `parent` leads back to, up to `head`, and waits.
    pub(super) async fn emit_chain(&self, head: Node, parent: impl Fn(Node) -> Option<Node>) {
        let Some(shared) = &self.0 else { return };
        if shared.walkers == Walkers::Heads {
            return self.show(shared.step(&[head])).await;
        }
        let mut route = shared.scratch.take();
        route.clear();
        route.push(head);
        let mut current = head;
        while let Some(previous) = parent(current) {
            current = previous;
            route.push(current);
        }
        route.reverse();
        let step = shared.step(&route);
        shared.scratch.replace(route);
        self.show(step).await;
    }

    /// Shows a route, first cell to head, and waits. Shows nothing for an empty one.
    pub(super) async fn emit_route(&self, route: &[Node]) {
        let Some(shared) = &self.0 else { return };
        if route.is_empty() {
            return;
        }
        let step = shared.step(route);
        self.show(step).await;
    }

    /// Shows cells closed again, and waits. Shows nothing for none.
    pub(super) async fn emit_blocked(&self, cells: &[Node]) {
        let (Some(_), Some(&head)) = (&self.0, cells.last()) else { return };
        let step = Trace {
            root: head,
            head,
            blocked: cells.to_vec(),
            ..Trace::default()
        };
        self.show(step).await;
    }

    /// Shows one cell opened as another closes, in one step, and waits.
    pub(super) async fn emit_swap(&self, opened: Node, closed: Node) {
        if !self.wants() {
            return;
        }
        let step = Trace {
            root: opened,
            head: opened,
            shown: vec![(opened, Rank::MAX)],
            blocked: vec![closed],
            ..Trace::default()
        };
        self.show(step).await;
    }

    /// Whether steps that are not part of any walker's route are wanted: someone looks at every step, not only the
    /// cells reached.
    pub(crate) fn wants_more(&self) -> bool {
        self.0.as_ref().is_some_and(|shared| shared.walkers != Walkers::Heads)
    }

    /// Shows a step that is no walker's, such as getting ready to search, and waits. Shows nothing unless
    /// [`wants_more`](Self::wants_more).
    pub(crate) async fn emit_aside(&self, head: Node, shown: Vec<(Node, Rank)>, phase: Phase) {
        if !self.wants_more() {
            return;
        }
        let step = Trace {
            root: head,
            head,
            shown,
            phase,
            ..Trace::default()
        };
        self.show(step).await;
    }

    /// Shows a single cell as the whole route, and waits.
    pub(crate) async fn emit_cell(&self, node: Node) {
        self.emit_route(&[node]).await;
    }

    /// Runs `work` with steps of its own, showing what `turn` makes of each.
    pub(crate) async fn relay<T>(&self, turn: impl Fn(Trace) -> Trace, work: impl AsyncFnOnce(&Emitter) -> T) -> T {
        let Some(shared) = &self.0 else { return work(self).await };
        let own = Shared::new(shared.walkers);
        let emitter = Emitter(Some(own.clone()));
        let mut future = pin!(work(&emitter));
        loop {
            match advance(future.as_mut(), &own.slot) {
                Step::Trace(step) => self.show(turn(step)).await,
                Step::Done(result) => return result,
            }
        }
    }

    /// Hands on a step and waits until the next one is asked for.
    async fn show(&self, step: Trace) {
        let Some(shared) = &self.0 else { return };
        shared.slot.set(Some(step));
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
        // Only showing a step waits.
        Poll::Pending => Step::Trace(slot.take().expect("an algorithm waits only on its steps")),
    }
}

/// An algorithm that can be advanced one step at a time.
pub struct Run<T> {
    future: Pin<Box<dyn Future<Output = T>>>,
    shared: Rc<Shared>,
}

impl<T: 'static> Run<T> {
    /// A run of a single walker, as a solver is.
    pub fn new(work: impl AsyncFnOnce(&Emitter) -> T + 'static) -> Self {
        Self::of(Walkers::One, work)
    }

    /// A run with a walker for each first cell, as a generator is.
    pub(crate) fn per_root(work: impl AsyncFnOnce(&Emitter) -> T + 'static) -> Self {
        Self::of(Walkers::PerRoot, work)
    }

    fn of(walkers: Walkers, work: impl AsyncFnOnce(&Emitter) -> T + 'static) -> Self {
        let shared = Shared::new(walkers);
        let emitter = Emitter(Some(shared.clone()));
        Self {
            future: Box::pin(async move { work(&emitter).await }),
            shared,
        }
    }

    /// Runs to the next step, or to the end. Must not be called again once done.
    pub fn step(&mut self) -> Step<T> {
        advance(self.future.as_mut(), &self.shared.slot)
    }
}

/// Runs `work` to its end, handing every step to `emit`.
fn streamed_by<T>(walkers: Walkers, emit: &mut dyn FnMut(Trace), work: impl AsyncFnOnce(&Emitter) -> T) -> T {
    let shared = Shared::new(walkers);
    let emitter = Emitter(Some(shared.clone()));
    let mut future = pin!(work(&emitter));
    loop {
        match advance(future.as_mut(), &shared.slot) {
            Step::Trace(step) => emit(step),
            Step::Done(result) => return result,
        }
    }
}

/// Runs `work` to its end, handing `reached` the cell each step reaches.
pub(super) fn heads<T>(reached: &mut dyn FnMut(Node), work: impl AsyncFnOnce(&Emitter) -> T) -> T {
    streamed_by(Walkers::Heads, &mut |step| reached(step.head), work)
}

/// Runs `work` to its end without building any steps.
pub(super) fn finished<T>(work: impl AsyncFnOnce(&Emitter) -> T) -> T {
    let emitter = Emitter(None);
    let mut future = pin!(work(&emitter));
    match advance(future.as_mut(), &Cell::new(None)) {
        Step::Done(result) => result,
        Step::Trace(_) => unreachable!("nothing is shown without a listener"),
    }
}

/// An algorithm and its inputs, not yet run. Run it plain, keep its steps, or hand each on as it is taken; the
/// result is the same each way.
#[must_use = "an algorithm does nothing until it is run"]
pub struct Algorithm<F> {
    walkers: Walkers,
    work: F,
}

impl<F> Algorithm<F> {
    /// A single walker, as a solver is.
    pub(crate) fn one(work: F) -> Self {
        Self { walkers: Walkers::One, work }
    }

    /// A walker for each first cell, as a generator is.
    pub(crate) fn per_root(work: F) -> Self {
        Self {
            walkers: Walkers::PerRoot,
            work,
        }
    }
}

impl<T, F: AsyncFnOnce(&Emitter) -> T> Algorithm<F> {
    /// Runs to the end without building any steps.
    pub fn run(self) -> T {
        finished(self.work)
    }

    /// Runs to the end, keeping every step.
    pub fn traced(self) -> (T, Vec<Trace>) {
        let mut traces = vec![];
        let result = streamed_by(self.walkers, &mut |step| traces.push(step), self.work);
        (result, traces)
    }

    /// Runs to the end, handing each step to `emit` as it is taken.
    pub fn each(self, emit: &mut dyn FnMut(Trace)) -> T {
        streamed_by(self.walkers, emit, self.work)
    }

    /// Runs to the end, handing `reached` the cell each step reaches.
    pub fn heads(self, reached: &mut dyn FnMut(Node)) -> T {
        heads(reached, self.work)
    }
}

/// What a single walker shows after each of `steps`, with ranks, for tests to compare.
#[cfg(test)]
pub(super) fn replay(steps: &[Trace]) -> Vec<HashMap<Node, Rank>> {
    let mut shown = HashMap::new();
    let mut after = vec![];
    for step in steps {
        for node in &step.removed {
            shown.remove(node);
        }
        shown.extend(step.shown.iter().copied());
        after.push(shown.clone());
    }
    after
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maze::NodeFactory;

    #[test]
    fn work_happens_only_as_steps_are_asked_for() {
        let done = Rc::new(Cell::new(0));
        let counted = done.clone();
        let mut run = Run::new(async move |steps| {
            for _ in 0..3 {
                counted.set(counted.get() + 1);
                steps.emit_cell(Node::default()).await;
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

    fn steps_of(walkers: Walkers, routes: &[Vec<Node>]) -> Vec<Trace> {
        let mut steps = vec![];
        streamed_by(walkers, &mut |step| steps.push(step), async |emitter| {
            for route in routes {
                emitter.emit_route(route).await;
            }
        });
        steps
    }

    #[test]
    fn a_step_holds_only_what_changed() {
        let factory = NodeFactory::new(1, 60);
        let cell = |col| factory.at(0, col).unwrap();
        let long: Vec<Node> = (0..50).map(cell).collect();
        let longer: Vec<Node> = (0..51).map(cell).collect();
        let steps = steps_of(Walkers::One, &[long.clone(), longer, long]);

        assert_eq!(steps[0].shown.len(), 50);
        // One cell more: it is new, and the cells within reach of the head move one rank down; the
        // 18 cells further back already share the lowest rank and are left out.
        let changed = (steps[1].head, steps[1].removed.len(), steps[1].shown.len());
        assert_eq!(changed, (cell(50), 0, SHOWN_DEPTH + 1));
        assert_eq!(steps[1].shown.iter().find(|(node, _)| *node == cell(50)), Some(&(cell(50), Rank::MAX)));
        // Going back takes the cell off.
        assert_eq!((steps[2].head, steps[2].removed.clone()), (cell(49), vec![cell(50)]));
    }

    #[test]
    fn walkers_keep_apart_or_replace_each_other() {
        let factory = NodeFactory::new(1, 4);
        let cell = |col| factory.at(0, col).unwrap();
        let routes = [vec![cell(0), cell(1)], vec![cell(3), cell(2)]];

        let apart = steps_of(Walkers::PerRoot, &routes);
        assert!(apart[1].removed.is_empty() && apart[1].root == cell(3));
        let replaced = steps_of(Walkers::One, &routes);
        assert_eq!(replaced[1].removed, [cell(0), cell(1)]);
    }

    #[test]
    fn a_walk_that_comes_back_keeps_a_cell_while_it_is_on_the_route() {
        let factory = NodeFactory::new(1, 3);
        let cell = |col| factory.at(0, col).unwrap();
        let (a, b, c) = (cell(0), cell(1), cell(2));
        // Checked against the whole route at every step while testing.
        let steps = steps_of(Walkers::One, &[vec![a, b], vec![a, b, a], vec![a, b, a, c], vec![a, b], vec![c]]);
        assert_eq!(steps[4].removed, [a, b]);
    }
}
