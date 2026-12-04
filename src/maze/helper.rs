use super::{Maze, Node, OPEN, Rank, Trace, Tracer};
use std::cell::Cell;
use std::collections::HashMap;

thread_local! {
    static TRACE_LIMIT: Cell<usize> = const { Cell::new(usize::MAX) };
}

/// Runs `work` with trace steps cut down to the cell just reached. Building whole routes at
/// every step is far too slow on large mazes when only the visited cells matter.
pub(crate) fn frontier_only<T>(work: impl FnOnce() -> T) -> T {
    limited(1, work)
}

/// Runs `work` with trace steps cut down to the cell just reached and the one before it, enough
/// to rebuild the routes later without keeping every one of them.
pub(crate) fn linked_only<T>(work: impl FnOnce() -> T) -> T {
    limited(2, work)
}

fn limited<T>(limit: usize, work: impl FnOnce() -> T) -> T {
    struct Restore(usize);
    impl Drop for Restore {
        fn drop(&mut self) {
            TRACE_LIMIT.set(self.0);
        }
    }
    let _restore = Restore(TRACE_LIMIT.replace(limit));
    work()
}

/// How many cells of a route each trace step should carry.
pub(crate) fn trace_limit() -> usize {
    TRACE_LIMIT.get()
}

pub(crate) fn emit_step(
    current: Node,
    parent: &HashMap<Node, Node>,
    tracer: &mut Option<Tracer>,
    emit: &mut dyn FnMut(Trace),
    needs_trace: bool,
) {
    if needs_trace {
        let step = reconstruct_trace_path(current, parent);
        if let Some(tracer) = tracer {
            tracer.push(step.clone());
        }
        emit(step);
    }
}

pub(crate) fn validate_node(maze: &Maze, node: Node) {
    if node.row >= maze.rows() || node.col >= maze.cols() {
        panic!(
            "Invalid node({},{}), available nodes (0,0 - {},{})",
            node.row,
            node.col,
            maze.rows() - 1,
            maze.cols() - 1
        );
    }
}

pub(crate) fn validate_node_open(maze: &Maze, node: Node) {
    if maze[node] != OPEN {
        panic!("Invalid node({},{} [{}])", node.row, node.col, maze[node])
    }
}

pub(crate) fn reconstruct_path(destination: Node, parent: &HashMap<Node, Node>) -> Vec<Node> {
    let mut path = Vec::new();
    let mut current = destination;
    while let Some(&prev) = parent.get(&current) {
        path.push(current);
        current = prev;
    }
    path.push(current);
    path.reverse();
    path
}

pub(crate) fn reconstruct_indexed_path(destination: Node, parent: &[Option<Node>], cols: usize) -> Vec<Node> {
    let mut path = Vec::new();
    let mut current = destination;
    path.push(current);
    while let Some(previous) = parent[current.row * cols + current.col] {
        current = previous;
        path.push(current);
    }
    path.reverse();
    path
}

pub(crate) fn reconstruct_trace_path(destination: Node, parent: &HashMap<Node, Node>) -> Trace {
    let mut path = HashMap::new();
    let mut current = destination;
    let mut rank = Rank::MAX;
    path.insert(current, rank);
    let limit = trace_limit();
    while path.len() < limit
        && let Some(&next) = parent.get(&current)
    {
        current = next;
        rank -= 1;
        path.insert(current, rank);
    }
    path
}

pub(crate) fn reconstruct_indexed_trace_path(destination: Node, parent: &[Option<Node>], cols: usize) -> Trace {
    let mut path = HashMap::new();
    let mut current = destination;
    let mut rank = Rank::MAX;
    path.insert(current, rank);
    let limit = trace_limit();
    while path.len() < limit
        && let Some(previous) = parent[current.row * cols + current.col]
    {
        current = previous;
        rank -= 1;
        path.insert(current, rank);
    }
    path
}

pub(crate) fn validate(maze: &Maze, source: Node, destination: Node) {
    validate_node(maze, source);
    validate_node_open(maze, source);
    validate_node(maze, destination);
    validate_node_open(maze, destination);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maze::{Maze, NodeFactory, OPEN, UnitShape, VOID};

    #[test]
    fn reconstruct_helpers_build_expected_sequences() {
        let f = NodeFactory::new(3, 3);
        let a = f.at(0, 0).unwrap();
        let b = f.at(0, 1).unwrap();
        let c = f.at(0, 2).unwrap();

        let mut parent = HashMap::new();
        parent.insert(b, a);
        parent.insert(c, b);

        let path = reconstruct_path(c, &parent);
        assert_eq!(path, vec![a, b, c]);

        let trace = reconstruct_trace_path(c, &parent);
        assert_eq!(trace.get(&c), Some(&Rank::MAX));
        assert_eq!(trace.get(&b), Some(&(Rank::MAX - 1)));
        assert_eq!(trace.get(&a), Some(&(Rank::MAX - 2)));
    }

    #[test]
    fn reconstruct_indexed_helpers_build_expected_sequences() {
        let f = NodeFactory::new(3, 3);
        let a = f.at(0, 0).unwrap();
        let b = f.at(0, 1).unwrap();
        let c = f.at(0, 2).unwrap();
        let mut parent = vec![None; 9];
        parent[b.row * 3 + b.col] = Some(a);
        parent[c.row * 3 + c.col] = Some(b);

        assert_eq!(reconstruct_indexed_path(c, &parent, 3), vec![a, b, c]);
        let trace = reconstruct_indexed_trace_path(c, &parent, 3);
        assert_eq!(trace.get(&c), Some(&Rank::MAX));
        assert_eq!(trace.get(&b), Some(&(Rank::MAX - 1)));
        assert_eq!(trace.get(&a), Some(&(Rank::MAX - 2)));
    }

    #[test]
    fn frontier_only_shortens_traces_and_is_restored() {
        let f = NodeFactory::new(1, 3);
        let (a, b) = (f.at(0, 0).unwrap(), f.at(0, 1).unwrap());
        let parent = HashMap::from([(b, a)]);
        let short = frontier_only(|| reconstruct_trace_path(b, &parent));
        assert_eq!(short, HashMap::from([(b, Rank::MAX)]));
        assert_eq!(reconstruct_trace_path(b, &parent).len(), 2);
        assert!(std::panic::catch_unwind(|| frontier_only(|| panic!())).is_err());
        assert_eq!(trace_limit(), usize::MAX);
    }

    #[test]
    fn validate_accepts_open_source_and_destination() {
        let mut maze = Maze::new(UnitShape::Square, 3, 3, VOID);
        let f = NodeFactory::new(3, 3);
        let s = f.at(0, 0).unwrap();
        let d = f.at(0, 1).unwrap();
        maze[s] = OPEN;
        maze[d] = OPEN;
        validate(&maze, s, d);
    }

    #[test]
    #[should_panic]
    fn validate_panics_for_out_of_bounds_node() {
        let maze = Maze::new(UnitShape::Square, 2, 2, OPEN);
        let bad = NodeFactory::new(3, 3).at(2, 2).unwrap();
        validate_node(&maze, bad);
    }

    #[test]
    #[should_panic]
    fn validate_node_open_panics_for_block() {
        let maze = Maze::new(UnitShape::Square, 2, 2, VOID);
        let node = NodeFactory::new(2, 2).at(1, 1).unwrap();
        validate_node_open(&maze, node);
    }
}
