use std::collections::BTreeMap;
use std::sync::OnceLock;
use std::time::Duration;

use criterion::{BenchmarkGroup, Criterion, criterion_group, criterion_main, measurement::WallTime};
use serde::Deserialize;
use std::hint::black_box;

use amazeing::bench::{Frames, half_turn};
use amazeing::maze::heuristics::{Heuristic, dijkstra_heuristic};
use amazeing::maze::{
    BLOCK, DNodeWeightedForward, Maze, Node, NodeFactory, OPEN, Random, Terrain, UnitShape, generator, solver,
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BenchmarkConfig {
    benchmarks: BTreeMap<String, BenchmarkSettings>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BenchmarkSettings {
    samples: usize,
    warm_up_seconds: u64,
    measurement_seconds: u64,
    /// The most one run may take, in milliseconds, measured once before the samples.
    #[serde(default)]
    budget_ms: Option<u64>,
}

static CONFIG: OnceLock<BenchmarkConfig> = OnceLock::new();

fn benchmark_settings(name: &str) -> &'static BenchmarkSettings {
    let config = CONFIG.get_or_init(|| {
        toml::from_str(include_str!("bench-config.toml")).expect("invalid benches/bench-config.toml benchmark settings")
    });
    let settings = config
        .benchmarks
        .get(name)
        .unwrap_or_else(|| panic!("missing benchmark configuration for {name}"));
    assert!((10..=1000).contains(&settings.samples), "benchmark {name} samples must be between 10 and 1000");
    assert!(
        settings.warm_up_seconds > 0 && settings.measurement_seconds > 0,
        "benchmark {name} warm-up and measurement times must be positive"
    );
    settings
}

fn configured_group<'a>(c: &'a mut Criterion, name: &str) -> BenchmarkGroup<'a, WallTime> {
    let settings = benchmark_settings(name);
    let mut group = c.benchmark_group("maze");
    group.sample_size(settings.samples);
    group.warm_up_time(Duration::from_secs(settings.warm_up_seconds));
    group.measurement_time(Duration::from_secs(settings.measurement_seconds));
    group
}

/// Runs `work` up to three times and fails the benchmark run when even the fastest run takes longer than `name`'s
/// budget; one slow run on a busy machine is not a failure.
fn within_budget<T>(name: &str, mut work: impl FnMut() -> T) {
    const RUNS: usize = 3;
    let Some(budget) = benchmark_settings(name).budget_ms else { return };
    let mut took = Duration::MAX;
    for _ in 0..RUNS {
        let started = std::time::Instant::now();
        black_box(work());
        took = took.min(started.elapsed());
        if took <= Duration::from_millis(budget) {
            break;
        }
    }
    assert!(
        took <= Duration::from_millis(budget),
        "{name} took {} ms at best of {RUNS} runs, over its budget of {budget} ms in benches/bench-config.toml",
        took.as_millis()
    );
}

criterion_group! {
    name = benches;
    config = Criterion::default().configure_from_args();
    targets = bench_generation_bfs_5x5, bench_generation_dfs_10x10,
        bench_generation_a_star_20x30, bench_cycle_addition_small,
        bench_cycle_addition_medium, bench_cycle_addition_large,
        bench_cycle_addition_xlarge, bench_cycle_addition_hexagon,
        bench_cycle_addition_cairo, bench_solve_dfs_stream, bench_solve_bfs_stream,
        bench_generation_dfs_stream, bench_solve_bfs_voronoi, bench_solve_bfs_penrose,
        bench_solve_dijkstra_terrain, bench_a_star_heuristics, bench_landmarks_preparation,
        bench_large_generation, bench_symmetry, bench_large_solve, bench_large_canvas,
        bench_canvas_frames
}
criterion_main!(benches);

fn bench_generation_bfs_5x5(c: &mut Criterion) {
    let mut group = configured_group(c, "maze_generation_bfs_5x5");
    group.bench_function("maze_generation_bfs_5x5", |b| {
        b.iter_batched(
            || {
                let maze = Maze::new(UnitShape::Square, 5, 5, BLOCK);
                let source = NodeFactory::new(5, 5).at(2, 2).unwrap();
                (maze, source)
            },
            |(mut maze, source)| {
                generator::bfs(black_box(&mut maze), &mut Random::new(1), black_box(&[source])).run();
                black_box(maze);
            },
            criterion::BatchSize::LargeInput,
        )
    });
    group.finish();
}

fn bench_generation_dfs_10x10(c: &mut Criterion) {
    let mut group = configured_group(c, "maze_generation_dfs_10x10");
    group.bench_function("maze_generation_dfs_10x10", |b| {
        b.iter_batched(
            || {
                let maze = Maze::new(UnitShape::Square, 10, 10, BLOCK);
                let source = NodeFactory::new(10, 10).at(4, 4).unwrap();
                (maze, source)
            },
            |(mut maze, source)| {
                generator::dfs(black_box(&mut maze), &mut Random::new(1), black_box(&[source])).run();
                black_box(maze);
            },
            criterion::BatchSize::LargeInput,
        )
    });
    group.finish();
}

fn bench_generation_a_star_20x30(c: &mut Criterion) {
    let mut group = configured_group(c, "maze_generation_a_star_20x30");
    group.bench_function("maze_generation_a_star_20x30", |b| {
        b.iter_batched(
            || {
                let maze = Maze::new(UnitShape::Square, 20, 30, BLOCK);
                let factory = NodeFactory::new(20, 30);
                let source = factory.at(5, 5).unwrap();
                let destination = factory.at(19, 29).unwrap();
                (maze, source, destination)
            },
            |(mut maze, source, destination)| {
                generator::a_star::<DNodeWeightedForward>(
                    black_box(&mut maze),
                    &mut Random::new(1),
                    black_box(&[source]),
                    black_box(destination),
                    black_box(amazeing::maze::heuristics::manhattan_heuristic as fn(Node, Node) -> u32),
                    black_box(0),
                )
                .run();
                black_box(maze);
            },
            criterion::BatchSize::LargeInput,
        )
    });
    group.finish();
}

fn bench_cycle_addition_small(c: &mut Criterion) {
    let mut group = configured_group(c, "cycle_addition_small_15x15");
    group.bench_function("cycle_addition_small_15x15", |b| {
        b.iter_batched(
            || {
                let mut maze = Maze::new(UnitShape::Square, 15, 15, BLOCK);
                let source = NodeFactory::new(15, 15).at(7, 7).unwrap();
                generator::bfs(&mut maze, &mut Random::new(1), &[source]).run();
                (maze, source)
            },
            |(mut maze, source)| {
                let added =
                    amazeing::maze::cycles::add_sparse_cycles(&mut maze, &mut Random::new(1), 2, &[source], None);
                black_box((maze, added));
            },
            criterion::BatchSize::LargeInput,
        )
    });
    group.finish();
}

fn bench_cycle_addition_medium(c: &mut Criterion) {
    let mut group = configured_group(c, "cycle_addition_medium_50x50");
    group.bench_function("cycle_addition_medium_50x50", |b| {
        b.iter_batched(
            || {
                let mut maze = Maze::new(UnitShape::Square, 50, 50, BLOCK);
                let source = NodeFactory::new(50, 50).at(20, 20).unwrap();
                generator::bfs(&mut maze, &mut Random::new(1), &[source]).run();
                (maze, source)
            },
            |(mut maze, source)| {
                let added =
                    amazeing::maze::cycles::add_sparse_cycles(&mut maze, &mut Random::new(1), 5, &[source], None);
                black_box((maze, added));
            },
            criterion::BatchSize::LargeInput,
        )
    });
    group.finish();
}

fn bench_cycle_addition_large(c: &mut Criterion) {
    let mut group = configured_group(c, "cycle_addition_large_100x100");
    group.bench_function("cycle_addition_large_100x100", |b| {
        b.iter_batched(
            || {
                let mut maze = Maze::new(UnitShape::Square, 100, 100, BLOCK);
                let source = NodeFactory::new(100, 100).at(30, 30).unwrap();
                generator::bfs(&mut maze, &mut Random::new(1), &[source]).run();
                (maze, source)
            },
            |(mut maze, source)| {
                let added =
                    amazeing::maze::cycles::add_sparse_cycles(&mut maze, &mut Random::new(1), 10, &[source], None);
                black_box((maze, added));
            },
            criterion::BatchSize::LargeInput,
        )
    });
    group.finish();
}

fn bench_cycle_addition_xlarge(c: &mut Criterion) {
    let mut group = configured_group(c, "cycle_addition_xlarge_200x300");
    group.bench_function("cycle_addition_xlarge_200x300", |b| {
        b.iter_batched(
            || {
                let mut maze = Maze::new(UnitShape::Square, 200, 300, BLOCK);
                let source = NodeFactory::new(200, 300).at(50, 50).unwrap();
                generator::bfs(&mut maze, &mut Random::new(1), &[source]).run();
                (maze, source)
            },
            |(mut maze, source)| {
                let added =
                    amazeing::maze::cycles::add_sparse_cycles(&mut maze, &mut Random::new(1), 15, &[source], None);
                black_box((maze, added));
            },
            criterion::BatchSize::LargeInput,
        )
    });
    group.finish();
}

fn bench_cycle_addition_hexagon(c: &mut Criterion) {
    let mut group = configured_group(c, "cycle_addition_hexagon_40x40");
    group.bench_function("cycle_addition_hexagon_40x40", |b| {
        b.iter_batched(
            || {
                let mut maze = Maze::new(UnitShape::Hexagon, 40, 40, BLOCK);
                let source = NodeFactory::new(40, 40).at(15, 15).unwrap();
                generator::bfs(&mut maze, &mut Random::new(1), &[source]).run();
                (maze, source)
            },
            |(mut maze, source)| {
                let added =
                    amazeing::maze::cycles::add_sparse_cycles(&mut maze, &mut Random::new(1), 8, &[source], None);
                black_box((maze, added));
            },
            criterion::BatchSize::LargeInput,
        )
    });
    group.finish();
}

fn bench_cycle_addition_cairo(c: &mut Criterion) {
    let mut group = configured_group(c, "cycle_addition_cairo_30x30");
    group.bench_function("cycle_addition_cairo_30x30", |b| {
        b.iter_batched(
            || {
                let mut maze = Maze::new(UnitShape::Cairo, 30, 30, BLOCK);
                let source = NodeFactory::new(30, 30).at(10, 10).unwrap();
                generator::bfs(&mut maze, &mut Random::new(1), &[source]).run();
                (maze, source)
            },
            |(mut maze, source)| {
                let added =
                    amazeing::maze::cycles::add_sparse_cycles(&mut maze, &mut Random::new(1), 6, &[source], None);
                black_box((maze, added));
            },
            criterion::BatchSize::LargeInput,
        )
    });
    group.finish();
}

/// A depth-first maze of this shape grown from the middle, with its first and last open cells.
fn made(shape: UnitShape, rows: usize, cols: usize) -> (Maze, Node, Node) {
    let mut maze = Maze::new(shape, rows, cols, BLOCK);
    let factory = NodeFactory::new(rows, cols);
    generator::dfs(&mut maze, &mut Random::new(7), &[factory.at(rows / 2, cols / 2).unwrap()]).run();
    let open: Vec<Node> = (0..rows * cols)
        .filter_map(|index| factory.at(index / cols, index % cols))
        .filter(|&node| maze[node] == OPEN)
        .collect();
    (maze, open[0], open[open.len() - 1])
}

/// Every step of a solve is handed over, as the app's animation takes them.
fn bench_solve_dfs_stream(c: &mut Criterion) {
    let (maze, source, destination) = made(UnitShape::Square, 101, 101);
    let mut group = configured_group(c, "solve_dfs_stream_101x101");
    group.bench_function("solve_dfs_stream_101x101", |b| {
        b.iter(|| {
            let mut steps = 0usize;
            solver::dfs(&maze, source, destination).each(&mut |step| {
                steps += 1;
                black_box(step);
            });
            black_box(steps)
        })
    });
    group.finish();
}

fn bench_solve_bfs_stream(c: &mut Criterion) {
    let (maze, source, destination) = made(UnitShape::Square, 101, 101);
    let mut group = configured_group(c, "solve_bfs_stream_101x101");
    group.bench_function("solve_bfs_stream_101x101", |b| {
        b.iter(|| {
            let mut steps = 0usize;
            solver::bfs(&maze, source, destination).each(&mut |step| {
                steps += 1;
                black_box(step);
            });
            black_box(steps)
        })
    });
    group.finish();
}

fn bench_generation_dfs_stream(c: &mut Criterion) {
    let mut group = configured_group(c, "generation_dfs_stream_101x101");
    group.bench_function("generation_dfs_stream_101x101", |b| {
        b.iter_batched(
            || Maze::new(UnitShape::Square, 101, 101, BLOCK),
            |mut maze| {
                let source = NodeFactory::new(101, 101).at(50, 50).unwrap();
                let mut steps = 0usize;
                generator::dfs(&mut maze, &mut Random::new(1), &[source]).each(&mut |step| {
                    steps += 1;
                    black_box(step);
                });
                black_box(steps)
            },
            criterion::BatchSize::LargeInput,
        )
    });
    group.finish();
}

fn bench_solve_bfs_voronoi(c: &mut Criterion) {
    let (maze, source, destination) = made(UnitShape::Voronoi(3), 60, 60);
    let mut group = configured_group(c, "solve_bfs_voronoi_60x60");
    group.bench_function("solve_bfs_voronoi_60x60", |b| {
        b.iter(|| black_box(solver::bfs(&maze, source, destination).run()))
    });
    group.finish();
}

fn bench_solve_bfs_penrose(c: &mut Criterion) {
    let (maze, source, destination) = made(UnitShape::Penrose, 60, 60);
    let mut group = configured_group(c, "solve_bfs_penrose_60x60");
    group.bench_function("solve_bfs_penrose_60x60", |b| {
        b.iter(|| black_box(solver::bfs(&maze, source, destination).run()))
    });
    group.finish();
}

fn bench_solve_dijkstra_terrain(c: &mut Criterion) {
    let (mut maze, source, destination) = made(UnitShape::Square, 101, 101);
    for row in 0..maze.rows() {
        for col in 0..maze.cols() {
            match (row * 7 + col * 3) % 5 {
                0 => maze.set_terrain(row, col, Terrain::Mud),
                1 => maze.set_terrain(row, col, Terrain::Water),
                _ => {}
            }
        }
    }
    let mut group = configured_group(c, "solve_dijkstra_terrain_101x101");
    group.bench_function("solve_dijkstra_terrain_101x101", |b| {
        b.iter(|| black_box(solver::a_star(&maze, source, destination, dijkstra_heuristic).run()))
    });
    group.finish();
}

/// Perfect mazes of a few shapes, where heuristics that know only the grid help least.
fn heuristic_mazes() -> Vec<(&'static str, Maze, Node, Node)> {
    [
        ("square_101x101", UnitShape::Square),
        ("hexagon_75x75", UnitShape::Hexagon),
        ("cairo_75x75", UnitShape::Cairo),
    ]
    .into_iter()
    .map(|(name, shape)| {
        let side = if shape == UnitShape::Square { 101 } else { 75 };
        let (maze, source, destination) = made(shape, side, side);
        (name, maze, source, destination)
    })
    .collect()
}

/// A* with each heuristic safe on every shape, its estimate got inside the timing as a solve gets it: `landmarks` are
/// made once per maze and kept, so this times a repeated solve of one maze.
fn bench_a_star_heuristics(c: &mut Criterion) {
    let mut group = configured_group(c, "a_star_heuristics");
    for (name, maze, source, destination) in heuristic_mazes() {
        for (label, heuristic) in
            [("dijkstra", Heuristic::Dijkstra), ("auto", Heuristic::Auto), ("landmarks", Heuristic::Landmarks)]
        {
            group.bench_function(format!("a_star_{label}_{name}"), |b| {
                b.iter(|| {
                    let estimate = heuristic.estimate(&maze);
                    black_box(solver::a_star_estimated(&maze, source, destination, &estimate).run())
                })
            });
        }
    }
    group.finish();
}

/// Picking the landmarks and measuring the maze from them, alone. The mazes take turns, and there are more of them
/// than are kept, so each is made afresh.
fn bench_landmarks_preparation(c: &mut Criterion) {
    let mazes: Vec<Maze> = (0..8)
        .map(|seed| {
            let mut maze = Maze::new(UnitShape::Square, 101, 101, BLOCK);
            let start = NodeFactory::new(101, 101).at(50, 50).unwrap();
            generator::dfs(&mut maze, &mut Random::new(seed), &[start]).run();
            maze
        })
        .collect();
    let mut turn = 0;
    let mut group = configured_group(c, "landmarks_preparation_101x101");
    group.bench_function("landmarks_preparation_101x101", |b| {
        b.iter(|| {
            turn = (turn + 1) % mazes.len();
            black_box(Heuristic::Landmarks.estimate(&mazes[turn]))
        })
    });
    group.finish();
}

/// A depth-first maze of `side` × `side`, grown from the middle.
fn large(side: usize) -> Maze {
    let mut maze = Maze::new(UnitShape::Square, side, side, BLOCK);
    let start = NodeFactory::new(side, side).at(side / 2, side / 2).unwrap();
    generator::dfs(&mut maze, &mut Random::new(7), &[start]).run();
    maze
}

fn bench_large_generation(c: &mut Criterion) {
    for side in [500, 1000] {
        let name = format!("maze_generation_dfs_{side}x{side}");
        within_budget(&name, || large(side));
        let mut group = configured_group(c, &name);
        group.bench_function(&name, |b| b.iter(|| black_box(large(side))));
        group.finish();
    }
}

fn bench_large_solve(c: &mut Criterion) {
    for side in [500, 1000] {
        let (maze, source, destination) = made(UnitShape::Square, side, side);
        let name = format!("solve_bfs_{side}x{side}");
        within_budget(&name, || solver::bfs(&maze, source, destination).run());
        let mut group = configured_group(c, &name);
        group.bench_function(&name, |b| b.iter(|| black_box(solver::bfs(&maze, source, destination).run())));
        group.finish();
    }
}

/// Matching the cells of a large grid, once for each size symmetry is asked of.
fn bench_symmetry(c: &mut Criterion) {
    let name = "symmetry_hexagon_500x500";
    let found = || half_turn(UnitShape::Hexagon, 500, 500);
    within_budget(name, found);
    let mut group = configured_group(c, name);
    group.bench_function(name, |b| b.iter(|| black_box(found())));
    group.finish();
}

/// A frame of the canvas after a pan, on a 1600 × 1000 window: the whole maze fitted, or eight times closer, where
/// most of it is off screen.
fn bench_large_canvas(c: &mut Criterion) {
    for (label, zoom, thin) in [
        ("fitted", 1.0, false),
        ("fitted_thin", 1.0, true),
        ("zoomed", 8.0, false),
        ("zoomed_thin", 8.0, true),
    ] {
        for side in [500, 1000] {
            let name = format!("canvas_pan_{label}_{side}x{side}");
            let mut frames = Frames::new(large(side), 1600.0, 1000.0, zoom, thin);
            frames.pan(1.0);
            within_budget(&name, || frames.pan(1.0));
            let mut group = configured_group(c, &name);
            let mut step = 1.0;
            group.bench_function(&name, |b| {
                b.iter(|| {
                    step = -step;
                    black_box(frames.pan(step))
                })
            });
            group.finish();
        }
    }
}

/// Frames that do more than pan, on a 1600 × 1000 window: every effect on, the marks drawn over a torus and over
/// tunnels, and a thousand cells recoloured.
fn bench_canvas_frames(c: &mut Criterion) {
    let new = |zoom, thin| Frames::new(large(500), 1600.0, 1000.0, zoom, thin);
    bench_frame(c, "canvas_lit_zoomed_500x500", new(8.0, false), |frames, _| frames.lit());
    bench_frame(c, "canvas_lit_fitted_thin_500x500", new(1.0, true), |frames, _| frames.lit());
    let torus = Frames::torus(500, 1600.0, 1000.0);
    bench_frame(c, "canvas_overlays_wrapped_500x500", torus, Frames::overlays);
    let woven = Frames::woven(500, 1600.0, 1000.0);
    bench_frame(c, "canvas_overlays_woven_500x500", woven, Frames::overlays);
    bench_frame(c, "canvas_recolour_500x500", new(1.0, false), |frames, _| frames.recolour());
}

/// Benchmarks `frame`, given a point to pan by, there and back by turns.
fn bench_frame(c: &mut Criterion, name: &str, mut frames: Frames, frame: fn(&mut Frames, f32) -> usize) {
    frame(&mut frames, 1.0);
    within_budget(name, || frame(&mut frames, 1.0));
    let mut group = configured_group(c, name);
    let mut step = 1.0;
    group.bench_function(name, |b| {
        b.iter(|| {
            step = -step;
            black_box(frame(&mut frames, step))
        })
    });
    group.finish();
}
