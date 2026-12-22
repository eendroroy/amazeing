use super::*;
use crate::engine::{GenerateOptions, GeneratorKind, SolverKind, blank_maze};
use crate::maze::{NodeFactory, OPEN, UnitShape};
use image::AnimationDecoder;
use image::codecs::gif::GifDecoder;
use image::{Frame, buffer::ConvertBuffer};
use std::fs::File;
use std::io::BufReader;

#[test]
fn a_gif_tints_with_the_same_accent_as_the_window() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/theme/red-biased.toml");
    for scheme in [ColorScheme::default(), ColorScheme::load(&path).unwrap()] {
        let effects = GifEffects::from_names(&[ArgEffect::Trail], 1.0, &scheme);
        assert_eq!(effects.accent, crate::gui::accent_hex(&scheme));
    }
    // The window lifts a dark accent to stand out on its panel; a plain average of start and goal would not.
    let scheme = ColorScheme::load(&path).unwrap();
    let (start, goal) = (channels(scheme.color_source), channels(scheme.color_destination));
    let half = |i: usize| (start[i] as u16 + goal[i] as u16).div_ceil(2) as u8;
    assert_ne!(accent(&scheme), u32::from_be_bytes([0, half(0), half(1), half(2)]));
}

fn frames(path: &Path) -> Vec<Frame> {
    let decoder = GifDecoder::new(BufReader::new(File::open(path).unwrap())).unwrap();
    decoder.into_frames().collect_frames().unwrap()
}

#[test]
fn frames_hold_only_what_changed_and_play_back_whole() {
    let path = std::env::temp_dir().join(format!("amazeing-diff-{}.gif", std::process::id()));
    let picture = |index: usize| {
        let mut image = RgbImage::from_pixel(40, 30, image::Rgb([20, 30, 40]));
        for (x, y) in (0..index as u32).map(|i| (5 + i * 3, 4 + i * 2)) {
            image.put_pixel(x, y, image::Rgb([250, 200, 10]));
        }
        if index == 3 {
            image.put_pixel(39, 29, image::Rgb([0, 0, 255]));
        }
        image
    };
    // Frame 5 repeats frame 4: nothing changed.
    encode(&path, 5, |index| picture(index.min(4))).unwrap();
    let bytes = std::fs::read(&path).unwrap();
    let played = frames(&path);
    let _ = std::fs::remove_file(&path);
    assert_eq!(played.len(), 6);
    for (index, frame) in played.iter().enumerate() {
        let whole: RgbImage = frame.buffer().convert();
        assert_eq!(whole, picture(index.min(4)), "frame {index}");
    }
    assert!(bytes.len() < 6 * 40 * 30 / 4, "{} bytes", bytes.len());
    assert_eq!(changed(&picture(1), &picture(2)), (8, 6, 1, 1));
    assert_eq!(changed(&picture(2), &picture(3)), (11, 8, 29, 22));
    assert_eq!(changed(&picture(4), &picture(4)), (0, 0, 1, 1));
}

#[test]
fn groups_cover_every_step_once() {
    for (total, count) in [(10, 3), (3, 3), (100, 7)] {
        let all: Vec<usize> = (0..count).flat_map(|i| group(total, count, i)).collect();
        assert_eq!(all, (0..total).collect::<Vec<_>>());
    }
}

#[test]
fn a_generation_gif_carves_from_the_blank_grid_and_ends_on_the_maze_the_seed_makes() {
    let folder = std::env::temp_dir().join(format!("amazeing-gen-gif-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let scheme = ColorScheme::default();
    let style = Style {
        scheme: &scheme,
        zoom: 0.25,
        perimeter: false,
        seam_marks: false,
        thin_walls: false,
        walls_only: false,
        wall_width: crate::geometry::walls::WALL_WIDTH,
        frames: 8,
        effects: GifEffects::default(),
    };
    let blank = blank_maze(UnitShape::Square, 9, 9, 1.0);
    let node = |r, c| NodeFactory::new(9, 9).at(r, c).unwrap();
    let options = GenerateOptions {
        generator: GeneratorKind::Dfs,
        seed: 7,
        ..Default::default()
    };
    let selection = Selection {
        sources: vec![node(4, 4)],
        destination: None,
    };
    let mut made = blank.clone();
    crate::engine::generate_maze(&mut made, &selection.sources, None, &options);
    let goal = crate::engine::farthest_from(&made, node(4, 4));

    let path = folder.join("made.gif");
    generation_gif(&path, &blank, &selection, options, (&selection.sources, goal), &style).unwrap();
    let drawn = frames(&path);
    assert!((3..=9).contains(&drawn.len()), "{} frames", drawn.len());
    assert_ne!(drawn[0].buffer(), drawn[drawn.len() - 1].buffer(), "the maze is carved");

    // The last frame is the maze the seed makes, with its ends.
    let painter = Painter::new(UnitShape::Square, 9, 9, 0.25).unwrap();
    let mut colors = cell_colors(&made, &scheme, &[], &vec![]);
    colors[4][4] = scheme.color_source;
    let goal = goal.unwrap();
    colors[goal.row][goal.col] = scheme.color_destination;
    let expected: image::RgbaImage = painter.draw(&colors, scheme.color_bg, None).convert();
    assert_eq!(drawn[drawn.len() - 1].buffer(), &expected);

    let nothing = Selection::default();
    assert!(generation_gif(&path, &blank, &nothing, options, (&[], None), &style).is_err());
    let style = Style { walls_only: true, ..style };
    generation_gif(&path, &blank, &selection, options, (&selection.sources, Some(goal)), &style).unwrap();
    let drawn = frames(&path);
    let expected: image::RgbaImage = painter
        .with_walls_only(&made, style.wall_width)
        .draw(&colors, scheme.color_bg, None)
        .convert();
    assert_eq!(drawn.last().unwrap().buffer(), &expected);
    assert_ne!(drawn[0].buffer(), &expected);
}

#[test]
fn gifs_respect_the_frame_limit() {
    let folder = std::env::temp_dir().join(format!("amazeing-gif-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let scheme = ColorScheme::default();
    let style = Style {
        scheme: &scheme,
        zoom: 0.25,
        perimeter: true,
        seam_marks: true,
        thin_walls: false,
        walls_only: false,
        wall_width: crate::geometry::walls::WALL_WIDTH,
        frames: 6,
        effects: GifEffects::default(),
    };
    let blank = blank_maze(UnitShape::Square, 9, 9, 1.0);
    let node = |r, c| NodeFactory::new(9, 9).at(r, c).unwrap();
    let options = GenerateOptions {
        generator: GeneratorKind::Dfs,
        max_extra_cycles: 1,
        seed: 4,
        ..Default::default()
    };
    let a = folder.join("a.gif");
    let mut maze = blank;
    crate::engine::generate_maze(&mut maze, &[node(4, 4)], None, &options);

    let open: Vec<Node> = (0..81).map(|i| node(i / 9, i % 9)).filter(|&n| maze[n] == OPEN).collect();
    let solve = SolveOptions {
        solver: SolverKind::Bfs,
        ..Default::default()
    };
    solve_gif(&a, &maze, open[0], open[open.len() - 1], &solve, &style).unwrap();
    let drawn = frames(&a);
    assert!((2..=7).contains(&drawn.len()));
    assert_ne!(drawn[0].buffer(), drawn[drawn.len() - 1].buffer());
    assert!(solve_gif(&folder.join("no/where.gif"), &maze, open[0], open[1], &solve, &style).is_err());

    // A race of three lays two lanes across and two down, with one place left blank.
    let b = folder.join("b.gif");
    let solvers = [SolverKind::Bfs, SolverKind::Dfs, SolverKind::AStar].map(|solver| SolveOptions { solver, ..solve });
    race_gif(&b, &maze, open[0], open[open.len() - 1], &solvers, &style).unwrap();
    let raced = frames(&b);
    let (width, height) = drawn[0].buffer().dimensions();
    assert_eq!(raced[0].buffer().dimensions(), (2 * width + GAP, 2 * height + GAP));
    assert!((2..=7).contains(&raced.len()));
    let last = raced[raced.len() - 1].buffer();
    let corner = last.get_pixel(width + GAP + 1, height + GAP + 1);
    let bg = rgb(scheme.color_bg);
    assert_eq!(corner.0[..3], bg.0, "the empty place is background");
    // Each lane ends on its route, and lanes are split by the perimeter colour.
    let near = |pixel: &image::Rgba<u8>, color: u32| {
        let want = rgb(color).0;
        (0..3).all(|i| pixel.0[i].abs_diff(want[i]) <= 12)
    };
    for (column, row) in [(0, 0), (1, 0), (0, 1)] {
        let (x0, y0) = (column * (width + GAP), row * (height + GAP));
        let tile = (x0..x0 + width).flat_map(|x| (y0..y0 + height).map(move |y| (x, y)));
        assert!(tile.into_iter().any(|(x, y)| near(last.get_pixel(x, y), scheme.color_path)), "lane at {column},{row}");
    }
    assert!((0..height).all(|y| near(last.get_pixel(width + 1, y), scheme.color_perimeter)));
    std::fs::remove_dir_all(folder).unwrap();
}

/// A small made maze, its first and last open cells, and a breadth-first solve.
fn sample() -> (Maze, Node, Node, SolveOptions) {
    let node = |r, c| NodeFactory::new(15, 15).at(r, c).unwrap();
    let mut maze = blank_maze(UnitShape::Square, 15, 15, 1.0);
    let options = GenerateOptions {
        generator: GeneratorKind::Dfs,
        max_extra_cycles: 1,
        seed: 7,
        ..Default::default()
    };
    crate::engine::generate_maze(&mut maze, &[node(7, 7)], None, &options);
    let open: Vec<Node> = (0..225).map(|i| node(i / 15, i % 15)).filter(|&n| maze[n] == OPEN).collect();
    let solve = SolveOptions {
        solver: SolverKind::Bfs,
        ..Default::default()
    };
    (maze, open[0], open[open.len() - 1], solve)
}

#[test]
fn effects_in_a_gif_follow_the_steps_and_end_on_the_plain_route() {
    let folder = std::env::temp_dir().join(format!("amazeing-gif-effects-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let scheme = ColorScheme::default();
    let (maze, source, destination, solve) = sample();
    let write = |name: &str, effects: GifEffects| {
        let style = Style {
            scheme: &scheme,
            zoom: 0.5,
            perimeter: false,
            seam_marks: false,
            thin_walls: false,
            walls_only: false,
            wall_width: crate::geometry::walls::WALL_WIDTH,
            frames: 40,
            effects,
        };
        let path = folder.join(name);
        solve_gif(&path, &maze, source, destination, &solve, &style).unwrap();
        frames(&path).into_iter().map(|frame| frame.into_buffer()).collect::<Vec<_>>()
    };
    let plain = write("plain.gif", GifEffects::default());
    let chosen = GifEffects {
        torch: true,
        ripple: true,
        trail: true,
        reveal: true,
        flow: true,
        accent: scheme.color_path,
        ..GifEffects::default()
    };
    let lit = write("lit.gif", chosen);
    assert_eq!(lit, write("again.gif", chosen), "the same maze and effects give the same GIF");
    assert!(lit.len() <= 41, "{} frames", lit.len());
    assert_ne!(lit[lit.len() / 2], plain[lit.len() / 2]);
    assert_eq!(lit.last(), plain.last(), "the held frame shows the route plainly");

    let flowing = write(
        "flow.gif",
        GifEffects {
            flow: true,
            accent: scheme.color_path,
            ..GifEffects::default()
        },
    );
    let held = flowing.last().unwrap();
    assert_eq!(Some(held), plain.last());
    let after_the_run = flowing[..flowing.len() - 1].iter().rev().take(4);
    assert!(after_the_run.into_iter().any(|frame| frame != held), "the band crosses the route after the run");
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn gif_effects_come_from_the_same_names_as_presets() {
    let scheme = ColorScheme::default();
    let names = [
        ArgEffect::Torch,
        ArgEffect::Ripple,
        ArgEffect::Trail,
        ArgEffect::Flow,
        ArgEffect::Frontier,
        ArgEffect::Backtrack,
    ];
    let effects = GifEffects::from_names(&names, 1.5, &scheme);
    assert!(effects.torch && effects.ripple && effects.trail && effects.flow && !effects.reveal);
    assert!(effects.frontier.is_some() && effects.backtrack && effects.beacon.is_none());
    let beacon = |names: &[ArgEffect]| GifEffects::from_names(names, 1.0, &scheme).beacon;
    assert_eq!(beacon(&[ArgEffect::Beacon]), Some(Breath::Slow));
    assert_eq!(beacon(&[ArgEffect::Beacon, ArgEffect::Calm]), Some(Breath::Still));
    assert_eq!(effects.strength, 1.5);
    let calm = GifEffects::from_names(&[names.as_slice(), &[ArgEffect::Calm]].concat(), 1.0, &scheme);
    assert!(
        calm.torch
            && calm.trail
            && calm.frontier == Some(Breath::Still)
            && calm.backtrack
            && !calm.ripple
            && !calm.flow
    );
    assert!(!GifEffects::from_names(&[ArgEffect::Pop], 1.0, &scheme).any());
}

#[test]
fn walls_only_gif_finishes_with_colored_boundaries() {
    let path = std::env::temp_dir().join(format!("amazeing-walls-only-{}.gif", std::process::id()));
    let scheme = ColorScheme::default();
    let (maze, source, destination, solve) = sample();
    let style = Style {
        scheme: &scheme,
        zoom: 0.5,
        perimeter: false,
        seam_marks: false,
        thin_walls: false,
        walls_only: true,
        wall_width: 3.0,
        frames: 10,
        effects: GifEffects::from_names(&[ArgEffect::Torch, ArgEffect::Trail], 1.0, &scheme),
    };
    solve_gif(&path, &maze, source, destination, &solve, &style).unwrap();
    let drawn = frames(&path);
    let last = drawn.last().unwrap();
    assert!(last.buffer().pixels().any(|pixel| pixel.0[..3] != rgb(scheme.color_bg).0));
    std::fs::remove_file(path).unwrap();
}

#[test]
fn thin_walls_in_a_gif_take_the_light() {
    let folder = std::env::temp_dir().join(format!("amazeing-gif-walls-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let scheme = ColorScheme::default();
    let (maze, source, destination, solve) = sample();
    let write = |name: &str, effects: GifEffects| {
        let style = Style {
            scheme: &scheme,
            zoom: 0.5,
            perimeter: false,
            seam_marks: false,
            thin_walls: true,
            walls_only: false,
            wall_width: crate::geometry::walls::WALL_WIDTH,
            frames: 20,
            effects,
        };
        let path = folder.join(name);
        solve_gif(&path, &maze, source, destination, &solve, &style).unwrap();
        frames(&path).into_iter().map(|frame| frame.into_buffer()).collect::<Vec<_>>()
    };
    let plain = write("plain.gif", GifEffects::default());
    let torch = write(
        "torch.gif",
        GifEffects {
            torch: true,
            ..GifEffects::default()
        },
    );
    let wall = rgb(scheme.color_block);
    let walls = |frame: &image::RgbaImage| frame.pixels().filter(|pixel| pixel.0[..3] == wall.0).count();
    let middle = plain.len() / 2;
    assert!(walls(&plain[middle]) > 0);
    assert!(walls(&torch[middle]) < walls(&plain[middle]) / 2, "the torch dims the walls");
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn a_gif_draws_the_frontier_and_backtrack() {
    let folder = std::env::temp_dir().join(format!("amazeing-gif-doors-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let scheme = ColorScheme::default();
    let (maze, source, destination, solve) = sample();
    // Depth first leaves side branches behind it, which the frontier shows.
    let solve = SolveOptions {
        solver: SolverKind::Dfs,
        ..solve
    };
    let write = |name: &str, effects: GifEffects| {
        let style = Style {
            scheme: &scheme,
            zoom: 0.5,
            perimeter: false,
            seam_marks: false,
            thin_walls: false,
            walls_only: false,
            wall_width: crate::geometry::walls::WALL_WIDTH,
            frames: 20,
            effects,
        };
        let path = folder.join(name);
        solve_gif(&path, &maze, source, destination, &solve, &style).unwrap();
        frames(&path).into_iter().map(|frame| frame.into_buffer()).collect::<Vec<_>>()
    };
    let plain = write("plain.gif", GifEffects::default());
    let frontier = write(
        "frontier.gif",
        GifEffects {
            frontier: Some(Breath::Slow),
            ..GifEffects::default()
        },
    );
    let backtrack = write(
        "backtrack.gif",
        GifEffects {
            backtrack: true,
            ..GifEffects::default()
        },
    );
    let differs = |a: &[image::RgbaImage]| a.iter().zip(&plain).filter(|(a, b)| a != b).count();
    assert!(differs(&frontier) > 0, "the frontier shows while the run goes on");
    assert!(differs(&backtrack) > 0, "backtrack shows while the run goes on");
    assert_ne!(frontier, backtrack);
    let beacon = write(
        "beacon.gif",
        GifEffects {
            beacon: Some(Breath::Slow),
            ..GifEffects::default()
        },
    );
    assert!(differs(&beacon) > 0, "the beacon shows while the run goes on");
    assert_eq!(frontier.last(), plain.last(), "the held picture is plain");
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn a_gifs_light_and_rings_cross_joined_edges() {
    let blank = |wrap| crate::engine::wrapped_blank(UnitShape::Square, 12, 12, wrap, 1.0).unwrap();
    let scheme = ColorScheme::default();
    let effects = GifEffects::from_names(&[ArgEffect::Torch, ArgEffect::Ripple], 1.0, &scheme);
    // The far end of row 5 while the newest cell is at its start, lit and with a ring just starting.
    let shown = |wrap| {
        let maze = blank(wrap);
        let style = Style {
            scheme: &scheme,
            zoom: 1.0,
            perimeter: false,
            seam_marks: false,
            thin_walls: false,
            walls_only: false,
            wall_width: crate::geometry::walls::WALL_WIDTH,
            frames: 20,
            effects,
        };
        let painter = painter_for(&maze, &style).unwrap();
        let (width, height) = painter.size();
        let scene = Scene {
            centres: painter.centres(),
            seam: painter.seam(&maze),
            sizes: Sizes::new(width.min(height) as f32, painter.cell_size(), 1.0),
            background: scheme.color_bg,
            pace: 1.0,
        };
        let node = |row, col| maze.factory().at(row, col).unwrap();
        let mut lane = Lane::new(&maze, (node(0, 0), node(11, 5)), vec![node(5, 0)], vec![], &scheme);
        lane.show(0..1, 0);
        let light = lane.light(0, &effects, &scene);
        lane.lit(0, &effects, &scene, &light)[5].clone()
    };
    let (flat, joined) = (shown(crate::maze::Wrap::None), shown(crate::maze::Wrap::Horizontal));
    assert_ne!(flat[11], flat[1], "the far end of a flat row is in the dark");
    assert_eq!(joined[11], joined[1], "over the joined edge it is as near as the next cell");
    assert_eq!(joined[1], flat[1]);
}
