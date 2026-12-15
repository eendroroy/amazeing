use crate::app::common::exit_with;
use crate::cli::GenerateArgs;
use crate::engine::{
    GenerateOptions, GroundMap, MapPoint, MapSettings, PickGround, RoadStyle, apply_mask, blank_maze, far_ends,
    generate_maze, load_mask, map_maze, middle_cell, start_cell,
};
use crate::file::dump_maze_to_file;
use crate::maze::heuristics::Heuristic;
use crate::maze::node::WeightDirection;
use crate::maze::{Maze, Random};

/// The blank grid to carve, cut to a mask or a map when asked; or, for a map's streets, the
/// finished maze.
fn grid(args: &GenerateArgs) -> (Maze, bool) {
    let (rows, cols) = (args.rows as usize, args.cols as usize);
    let mut maze = blank_maze(args.shape, rows, cols, 1.0);
    let dropped = if let Some(path) = &args.map {
        let picture = load_mask(path).unwrap_or_else(|error| exit_with(&error));
        let settings = MapSettings {
            kind: args.map_kind,
            style: if args.road_color.is_empty() {
                args.road_style
            } else {
                RoadStyle::Picked
            },
            points: args
                .road_color
                .iter()
                .map(|&color| MapPoint {
                    ground: PickGround::Road,
                    at: None,
                    color,
                })
                .collect(),
            tolerance: args.tolerance,
            coverage: args.coverage,
            water: !args.no_water,
            parks: !args.no_parks,
            ..MapSettings::default()
        };
        let made = GroundMap::read(&picture, rows, cols, &settings)
            .and_then(|map| map_maze(args.shape, rows, cols, &map, &settings))
            .unwrap_or_else(|error| exit_with(&error));
        maze = made.maze;
        made.dropped
    } else if let Some(path) = &args.mask {
        let mask = load_mask(path).unwrap_or_else(|error| exit_with(&error));
        apply_mask(&mut maze, &mask).unwrap_or_else(|error| exit_with(&error))
    } else {
        0
    };
    if dropped > 0 {
        eprintln!("left out {dropped} unconnected part(s) of the picture");
    }
    let finished = args.map.is_some() && !args.map_kind.carves();
    (maze, finished)
}

pub(super) fn run(args: GenerateArgs) {
    let seed = args.seed.unwrap_or_else(Random::fresh_seed);
    let (mut maze, finished) = grid(&args);
    if finished {
        if let Some((start, goal)) = far_ends(&maze) {
            println!("start {},{} goal {},{}", start.row, start.col, goal.row, goal.col);
        }
    } else {
        carve(&args, &mut maze, seed);
    }
    if let Err(error) = dump_maze_to_file(&args.output, &maze) {
        exit_with(&format!("could not write '{}': {error}", args.output.display()));
    }
    if !finished {
        println!("seed {seed}");
    }
}

fn carve(args: &GenerateArgs, maze: &mut Maze, seed: u32) {
    // A cut grid may be too narrow for an inner cell near the middle; start where one is.
    let cut = args.map.is_some() || args.mask.is_some();
    let Some(source) = (if cut { start_cell(maze) } else { middle_cell(maze) }) else {
        exit_with("the grid is too small to hold a maze");
    };
    if args.generator.needs_destination() {
        exit_with(&format!("--generator {} needs a goal; use `amazeing build`", args.generator));
    }
    if let Some(reason) = args.generator.refusal(maze, 1) {
        exit_with(&format!("--generator {} {reason}", args.generator));
    }
    let options = GenerateOptions {
        generator: args.generator,
        heuristic: Heuristic::Dijkstra,
        jumble_factor: 2,
        weight_direction: WeightDirection::Backward,
        max_extra_cycles: 0,
        braid: 0,
        sparse: 0,
        terrain: 0,
        mix: 50,
        seed,
        routes: Default::default(),
    };
    for note in generate_maze(maze, &[source], None, &options).notes {
        eprintln!("{note}");
    }
}
