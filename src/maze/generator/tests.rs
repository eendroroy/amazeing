use super::*;
use crate::maze::heuristics::manhattan_heuristic;
use crate::maze::types::{Trace, Tracer};
use crate::maze::{BLOCK, DNodeWeightedForward, NodeFactory, OPEN, UnitShape};

#[test]
fn the_cells_at_the_edge_of_a_grid_are_used() {
    for shape in [UnitShape::Square, UnitShape::Hexagon, UnitShape::Triangle] {
        let mut maze = Maze::new(shape, 15, 15, BLOCK);
        let source = NodeFactory::new(15, 15).at(7, 7).unwrap();
        dfs(&mut maze, &mut Random::new(7), &[source], &mut None);
        let rim = (0..15).flat_map(|i| [(0, i), (14, i), (i, 0), (i, 14)]);
        let open = rim.filter(|&(row, col)| maze.data[row][col] == OPEN).count();
        assert!(open > 10, "{shape}: {open} edge cells open");
    }
}

#[test]
fn randomized_priorities_do_not_overflow() {
    assert_eq!(randomized_priority(&mut Random::new(1), u32::MAX, 1, u32::MAX), u32::MAX);
    assert_eq!(randomized_priority(&mut Random::new(1), 100, 200, 0), 300);
}

#[test]
fn bfs_and_dfs_open_source_and_collect_trace() {
    let mut maze_bfs = Maze::new(UnitShape::Square, 5, 5, BLOCK);
    let mut maze_dfs = maze_bfs.clone();
    let source = NodeFactory::new(5, 5).at(2, 2).unwrap();

    let mut trace_bfs = Some(vec![]);
    bfs(&mut maze_bfs, &mut Random::new(1), &[source], &mut trace_bfs);
    assert_eq!(maze_bfs[source], OPEN);
    assert!(!trace_bfs.unwrap().is_empty());

    let mut trace_dfs = Some(vec![]);
    dfs(&mut maze_dfs, &mut Random::new(1), &[source], &mut trace_dfs);
    assert_eq!(maze_dfs[source], OPEN);
    assert!(!trace_dfs.unwrap().is_empty());

    let mut maze_prim = Maze::new(UnitShape::Square, 5, 5, BLOCK);
    let mut trace_prim = Some(vec![]);
    prim(&mut maze_prim, &mut Random::new(1), &[source], &mut trace_prim);
    assert_eq!(maze_prim[source], OPEN);
    assert!(!trace_prim.unwrap().is_empty());
}

#[test]
fn a_star_variants_and_stream_emit_steps() {
    let mut maze = Maze::new(UnitShape::Square, 5, 5, BLOCK);
    let f = NodeFactory::new(5, 5);
    let source = f.at(2, 2).unwrap();
    let destination = f.at(4, 4).unwrap();

    let mut trace = Some(vec![]);
    a_star::<DNodeWeightedForward>(
        &mut maze,
        &mut Random::new(1),
        &[source],
        destination,
        manhattan_heuristic,
        0,
        &mut trace,
    );
    assert_eq!(maze[source], OPEN);
    assert!(!trace.unwrap().is_empty());

    let mut maze_stream = Maze::new(UnitShape::Square, 5, 5, BLOCK);
    let mut steps = 0usize;
    let mut emit = |_| steps += 1;
    prim_stream(&mut maze_stream, &mut Random::new(1), &[source], &mut emit);
    assert!(steps > 0);

    let mut maze_beam = Maze::new(UnitShape::Square, 5, 5, BLOCK);
    let mut beam_steps = 0usize;
    let mut emit_beam = |_| beam_steps += 1;
    beam_search_stream(
        &mut maze_beam,
        &mut Random::new(1),
        &[source],
        destination,
        manhattan_heuristic,
        0,
        &mut emit_beam,
    );
    assert!(beam_steps > 0);
}

fn stats(maze: &Maze) -> (usize, usize, usize) {
    let cols = maze.cols();
    let mut components = crate::maze::cycles::Components::new(maze.rows() * cols);
    let (mut vertices, mut edges) = (0, 0);
    for row in 0..maze.rows() {
        for col in 0..cols {
            let node = NodeFactory::new(maze.rows(), cols).at(row, col).unwrap();
            if maze[node] != OPEN {
                continue;
            }
            vertices += 1;
            for next in node.neighbours_open_iter(maze, &maze.unit_shape) {
                if node < next {
                    edges += 1;
                    components.union(row * cols + col, next.row * cols + next.col);
                }
            }
        }
    }
    let mut roots = std::collections::HashSet::new();
    for row in 0..maze.rows() {
        for col in 0..cols {
            let node = NodeFactory::new(maze.rows(), cols).at(row, col).unwrap();
            if maze[node] == OPEN {
                roots.insert(components.root(row * cols + col));
            }
        }
    }
    (vertices, edges, roots.len())
}

#[test]
fn tree_style_generators_make_acyclic_mazes_on_every_shape() {
    type Generator = fn(&mut Maze, &mut Random, &[Node], &mut Option<Tracer>);
    let generators: [(&str, Generator); 3] =
        [("growing-tree", growing_tree), ("hunt-and-kill", hunt_and_kill), ("kruskal", kruskal)];
    for shape in UnitShape::ALL {
        for (name, generate) in generators {
            let mut maze = Maze::new(shape, 21, 21, BLOCK);
            let source = NodeFactory::new(21, 21).at(10, 10).unwrap();
            let mut trace = Some(vec![]);
            generate(&mut maze, &mut Random::new(1), &[source], &mut trace);
            assert_eq!(maze[source], OPEN, "{shape} {name}");
            assert!(!trace.unwrap().is_empty(), "{shape} {name}");
            let (vertices, edges, components) = stats(&maze);
            assert_eq!(edges + components, vertices, "{shape} {name}: not a forest");
            assert_eq!(components, 1, "{shape} {name}: disconnected");
            assert!(vertices > 5, "{shape} {name}: sparse ({vertices})");
        }
    }
}

#[test]
fn tree_style_stream_variants_emit_steps() {
    type Generator = fn(&mut Maze, &mut Random, &[Node], &mut dyn FnMut(Trace));
    for generate in [growing_tree_stream as Generator, hunt_and_kill_stream, kruskal_stream] {
        let mut maze = Maze::new(UnitShape::Square, 9, 9, BLOCK);
        let mut steps = 0usize;
        generate(&mut maze, &mut Random::new(1), &[NodeFactory::new(9, 9).at(4, 4).unwrap()], &mut |_| steps += 1);
        assert!(steps > 0);
    }
}

type Generator = fn(&mut Maze, &mut Random, &[Node], &mut Option<Tracer>);

fn growing_forest_default(maze: &mut Maze, random: &mut Random, sources: &[Node], tracer: &mut Option<Tracer>) {
    growing_forest(maze, random, sources, DEFAULT_MIX, tracer);
}

/// The generators that may stall on trihexagonal and unseal there.
const UNSEALING: [(&str, Generator); 4] =
    [("bfs", bfs), ("prim", prim), ("kruskal", kruskal), ("growing-forest", growing_forest_default)];

fn open_share(maze: &Maze) -> f64 {
    let cells = maze.data.iter().flatten().filter(|&&cell| cell != crate::maze::VOID).count();
    let open = maze.data.iter().flatten().filter(|&&cell| cell == OPEN).count();
    open as f64 / cells as f64
}

fn made(shape: UnitShape, size: usize, generate: Generator, seed: u32) -> (Maze, Node) {
    let mut maze = Maze::new(shape, size, size, BLOCK);
    let source = NodeFactory::new(size, size).at(size / 2, size / 2).unwrap();
    generate(&mut maze, &mut Random::new(seed), &[source], &mut Some(vec![]));
    (maze, source)
}

#[test]
fn trihexagonal_mazes_do_not_seal_early() {
    for seed in 1..=3 {
        let (dfs_maze, _) = made(UnitShape::Trihexagonal, 30, dfs, seed);
        let floor = open_share(&dfs_maze) * 0.5;
        for (name, generate) in UNSEALING {
            let (maze, _) = made(UnitShape::Trihexagonal, 30, generate, seed);
            let share = open_share(&maze);
            assert!(share >= floor, "{name} seed {seed}: {share:.2} open, dfs half is {floor:.2}");
            let (vertices, edges, components) = stats(&maze);
            assert_eq!((edges + 1, components), (vertices, 1), "{name} seed {seed}: not one tree");
        }
    }
}

/// FNV-1a over the cells, steady across Rust versions.
fn fingerprint(hash: &mut u64, maze: &Maze) {
    for &cell in maze.data.iter().flatten() {
        *hash ^= cell as u8 as u64;
        *hash = hash.wrapping_mul(0x100_0000_01b3);
    }
}

#[test]
fn unsealing_leaves_mazes_on_other_shapes_as_they_were() {
    let mut hashes = vec![];
    for (name, generate) in UNSEALING {
        let mut hash = 0xcbf2_9ce4_8422_2325;
        // Ammann–Beenker came after these hashes; it has no older mazes to keep.
        for shape in UnitShape::ALL
            .into_iter()
            .filter(|&shape| !matches!(shape, UnitShape::Trihexagonal | UnitShape::AmmannBeenker))
        {
            for seed in 1..=3 {
                fingerprint(&mut hash, &made(shape, 20, generate, seed).0);
            }
        }
        hashes.push((name, hash));
    }
    // Taken before unsealing was added, then again when `octagon` went and `octagon-square` took its
    // neighbours from its tiling in another order; the other shapes were checked to give the same mazes.
    let before = [
        ("bfs", 0xa07b_7873_344d_03b4),
        ("prim", 0x9bef_b2b5_1bdb_af68),
        ("kruskal", 0xdb33_dc9e_4975_4fc1),
        ("growing-forest", 0x3cce_d206_696c_8945),
    ];
    assert_eq!(hashes, before);
}
