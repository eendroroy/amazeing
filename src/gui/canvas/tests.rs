use super::*;
use crate::cli::ArgEffect;
use crate::maze::living::Living;

/// The zoom at which `shape` at `rows` × `cols` fits `area`.
fn fitted_zoom(shape: UnitShape, rows: usize, cols: usize, area: Vec2) -> f32 {
    let mut canvas = Canvas::new(crate::engine::blank_maze(shape, rows, cols, 1.0), &ColorScheme::default());
    canvas.view = Viewport::fit(canvas.size, area);
    canvas.zoom()
}

#[test]
fn a_hexagon_maze_of_45_by_56_fits_a_typical_canvas_at_about_100_percent() {
    let zoom = fitted_zoom(UnitShape::Hexagon, 45, 56, vec2(1041.0, 780.0));
    assert!((0.95..=1.05).contains(&zoom), "{zoom}");
}

#[test]
fn a_square_maze_of_the_same_size_fits_at_about_the_same_zoom() {
    // Today's square unit is not the hexagon's, but 100% means the same cell size.
    let square = fitted_zoom(UnitShape::Square, 45, 56, vec2(1041.0, 780.0));
    assert!((0.9..=1.05).contains(&square), "{square}");
}
use crate::gui::effects::{MOST_PULSES, PULSE_GAP};
use crate::maze::{BLOCK, UnitShape, VOID};

/// Run with `cargo test --release -- --ignored --nocapture race_frame`.

#[test]
fn overlay_shares_stand_apart_from_each_other_passages_and_walls_in_every_theme() {
    let hex = crate::gui::look::packed;
    for name in crate::gui::themes::names() {
        let scheme = crate::gui::themes::bundled(name).unwrap();
        let shares = [Share::First, Share::Second, Share::Both]
            .map(|share| hex(fill(&scheme, OPEN, Some(Mark::Reached(share)))));
        for (index, &share) in shares.iter().enumerate() {
            assert!(cli::contrast(share, scheme.color_open) >= 1.4, "{name} {index} on passages");
            assert!(cli::contrast(share, scheme.color_block) >= 1.4, "{name} {index} by walls");
            for &other in &shares[index + 1..] {
                assert!(apart(share, other) >= 0.1, "{name} {index} against another share");
            }
        }
    }
}

#[test]
fn the_best_path_stands_apart_from_passages_walls_and_the_path_in_every_theme() {
    let hex = crate::gui::look::packed;
    for name in crate::gui::themes::names() {
        let scheme = crate::gui::themes::bundled(name).unwrap();
        let shade = hex(fill(&scheme, OPEN, Some(Mark::BestPath)));
        assert!(cli::contrast(shade, scheme.color_open) >= 2.0, "{name} on passages");
        assert!(cli::contrast(shade, scheme.color_block) >= 2.0, "{name} by walls");
        assert!(apart(shade, scheme.color_path) >= 0.08, "{name} against the path");
    }
    // Dark schemes keep their lighter shades; light ones darken a colour that is lighter than walls.
    let twilight = crate::gui::themes::bundled("twilight-aurora").unwrap();
    let parchment = cli::light_example();
    let best = |scheme: &ColorScheme| hex(fill(scheme, OPEN, Some(Mark::BestPath)));
    assert!(cli::contrast(best(&twilight), 0xffffff) < cli::contrast(twilight.color_path, 0xffffff));
    assert!(cli::contrast(best(&parchment), 0xffffff) > cli::contrast(parchment.color_path, 0xffffff));
}

#[test]
#[ignore = "a measurement, not a check"]
fn race_frame_cost() {
    let mut canvases: Vec<Canvas> = (0..4)
        .map(|_| Canvas::new(Maze::new(UnitShape::Square, 300, 500, OPEN), &ColorScheme::default()))
        .collect();
    canvases.iter_mut().for_each(|canvas| drop(canvas.mesh(whole(Pos2::ZERO))));
    let started = std::time::Instant::now();
    for frame in 0..10 {
        for canvas in &mut canvases {
            // Each lane shows a step: a few cells change.
            let marks: Vec<_> = (0..4).map(|i| (canvas.node(frame, i).unwrap(), Mark::Traversed)).collect();
            canvas.apply(&marks);
            canvas.mesh(whole(Pos2::ZERO));
        }
    }
    println!("four 300x500 lanes, marked: {:.2} ms per frame", started.elapsed().as_secs_f64() * 100.0);
    let started = std::time::Instant::now();
    for _ in 0..10 {
        for canvas in &mut canvases {
            canvas.view.offset += vec2(1.0, 0.0);
            canvas.mesh(whole(Pos2::ZERO));
        }
    }
    println!("four 300x500 lanes, panned: {:.1} ms per frame", started.elapsed().as_secs_f64() * 100.0);
}

/// Run with `cargo test --release -- --ignored --nocapture pan_and_mark_frame_cost`.
#[test]
#[ignore = "a measurement, not a check"]
fn pan_and_mark_frame_cost() {
    let mut canvas = Canvas::new(Maze::new(UnitShape::Square, 300, 500, OPEN), &ColorScheme::default());
    canvas.mesh(whole(Pos2::ZERO));
    let started = std::time::Instant::now();
    for _ in 0..20 {
        canvas.view.offset += vec2(1.0, 0.0);
        canvas.mesh(whole(Pos2::ZERO));
    }
    println!("300x500 panned: {:.2} ms per frame", started.elapsed().as_secs_f64() * 50.0);
    let node = canvas.node(10, 10).unwrap();
    let started = std::time::Instant::now();
    for rank in 0..20 {
        canvas.apply(&[(node, Mark::Visiting(Rank::MAX - rank))]);
        canvas.mesh(whole(Pos2::ZERO));
    }
    println!("300x500 one cell marked: {:.2} ms per frame", started.elapsed().as_secs_f64() * 50.0);
}

/// The mesh on screen must be the one a fresh build would give, and so must the walls.
fn assert_fresh(canvas: &mut Canvas, origin: Pos2, after: &str) {
    let fresh = canvas.build_mesh(|point| canvas.to_screen(origin, point)).mesh;
    let shown = canvas.mesh(whole(origin));
    assert_eq!((&shown.vertices, &shown.indices), (&fresh.vertices, &fresh.indices), "after {after}");
    let Some(kept) = canvas.thin.as_ref().map(|thin| thin.walls.clone()) else {
        return;
    };
    let shown = canvas.walls_shape(whole(origin), view().wall_width, None).unwrap();
    canvas.refresh_walls(0..canvas.polygons.len());
    assert_eq!(kept, canvas.thin.as_ref().unwrap().walls, "walls after {after}");
    let fresh = canvas.walls_shape(whole(origin), view().wall_width, None).unwrap();
    assert_eq!((&shown.vertices, &shown.indices), (&fresh.vertices, &fresh.indices), "wall bars after {after}");
}

/// An area big enough to show every cell, at `origin`.
fn whole(origin: Pos2) -> Rect {
    Rect::from_min_size(origin, Vec2::splat(1.0e6))
}

fn view() -> View {
    View {
        locked: false,
        swipes: false,
        margin: None,
        covered: 0.0,
        perimeter: false,
        seam_marks: true,
        thin_walls: true,
        walls_only: false,
        text: None,
        draft: false,
        wall_width: walls::WALL_WIDTH,
        painting: false,
        effects: EffectOptions::default(),
        light: None,
        pins: vec![],
    }
}

#[test]
fn a_recoloured_or_moved_mesh_matches_one_built_afresh() {
    for thin in [false, true] {
        recoloured_or_moved(thin);
    }
}

fn recoloured_or_moved(thin: bool) {
    let scheme = ColorScheme::default();
    let mut maze = Maze::new(UnitShape::Hexagon, 4, 5, OPEN);
    maze.data[0][0] = VOID;
    let mut canvas = Canvas::new(maze, &scheme);
    canvas.set_thin(thin);
    let origin = Pos2::new(3.0, 4.0);
    let node = |canvas: &Canvas, row, col| canvas.node(row, col).unwrap();
    assert_fresh(&mut canvas, origin, "the first build");

    canvas.view.offset += vec2(5.0, -2.0);
    canvas.view.scale = 3.0;
    assert_fresh(&mut canvas, origin, "a pan and zoom");
    canvas.apply(&[(node(&canvas, 1, 1), Mark::Visiting(Rank::MAX))]);
    assert_fresh(&mut canvas, origin, "a mark");
    let marks = [(node(&canvas, 1, 2), Mark::Path), (node(&canvas, 1, 1), Mark::Traversed)];
    let changes = canvas.apply_recorded(&marks);
    assert_fresh(&mut canvas, origin, "recorded marks");
    canvas.replay(&changes, true);
    assert_fresh(&mut canvas, origin, "a step back");
    canvas.set_cell((2, 2), BLOCK);
    assert_fresh(&mut canvas, origin, "a wall");
    canvas.set_cell((0, 0), OPEN);
    assert_fresh(&mut canvas, origin, "a void cell opened");
    canvas.set_cell((2, 3), VOID);
    assert_fresh(&mut canvas, origin, "a cell made void");
    canvas.set_terrain((1, 3), Terrain::Mud);
    assert_fresh(&mut canvas, origin, "terrain");
    let other = ColorScheme {
        color_open: 0x12_34_56,
        ..scheme
    };
    canvas.set_scheme(&other);
    assert_fresh(&mut canvas, origin, "a theme");
    canvas.reset_colors();
    assert_fresh(&mut canvas, origin, "a reset");
    let mut maze = Maze::new(UnitShape::Hexagon, 4, 5, BLOCK);
    maze.data[3][4] = VOID;
    canvas.set_maze(maze);
    assert_fresh(&mut canvas, origin, "a new maze");
    canvas.apply(&[(node(&canvas, 2, 2), Mark::Visiting(Rank::MAX))]);
    assert_fresh(&mut canvas, origin, "a cell carved out of walls");
}

/// The segments of an SVG path's `M x,y L x,y` pieces.
fn svg_walls(svg: &str) -> Vec<Segment> {
    let Some(start) = svg.find("<path d=\"") else {
        return vec![];
    };
    let path = &svg[start + 9..];
    let path = &path[..path.find('"').unwrap()];
    let point = |text: &str| {
        let (x, y) = text.split_once(',').unwrap();
        (x.parse::<f32>().unwrap(), y.parse::<f32>().unwrap())
    };
    path.split('M')
        .filter(|piece| !piece.is_empty())
        .map(|piece| {
            let (a, b) = piece.trim().split_once('L').unwrap();
            (point(a), point(b))
        })
        .collect()
}

#[test]
fn thin_walls_agree_on_the_canvas_in_svg_and_in_png() {
    let scheme = ColorScheme::default();
    for shape in UnitShape::ALL {
        let (rows, cols) = if matches!(shape, UnitShape::Penrose | UnitShape::AmmannBeenker) {
            (14, 14)
        } else {
            (6, 7)
        };
        let mut maze = Maze::new(shape, rows, cols, OPEN);
        for index in (0..rows * cols).filter(|i| i % 3 == 1) {
            maze.data[index / cols][index % cols] = BLOCK;
        }
        maze.data[0][0] = VOID;
        let mut canvas = Canvas::new(maze.clone(), &scheme);
        canvas.set_thin(true);
        let thin = canvas.thin.as_ref().unwrap();
        let walls: Vec<Segment> = thin.walls.concat();
        assert!(!walls.is_empty(), "{shape}");

        // The canvas draws passages as their grown outlines and wall cells as the background.
        let painted = canvas.build_mesh(|(x, y)| Pos2::new(x, y));
        for (index, &(start, count)) in painted.cells.iter().enumerate().filter(|(_, cell)| cell.1 > 0) {
            let vertices = &painted.mesh.vertices[start as usize..(start + count) as usize];
            let corners: Vec<Point> = vertices.iter().map(|v| (v.pos.x, v.pos.y)).collect();
            assert_eq!(corners, thin.outlines[index], "{shape} {index}");
            let open = maze.data[index / cols][index % cols] == OPEN;
            let background = vertices[0].color == color(scheme.color_bg);
            assert_eq!(open, !background, "{shape} {index}");
        }

        // The SVG draws the same walls and only the passages.
        let look = crate::svg::Look {
            thin_walls: true,
            walls_only: false,
            ..Default::default()
        };
        let svg = crate::svg::to_svg(&maze, &scheme, look, &[], &vec![]);
        let drawn = svg_walls(&svg);
        assert_eq!(drawn.len(), walls.len(), "{shape}");
        for (&(a, b), &(c, d)) in walls.iter().zip(&drawn) {
            let near = |p: Point, q: Point| (p.0 - q.0).abs() < 0.01 && (p.1 - q.1).abs() < 0.01;
            assert!(near(a, c) && near(b, d), "{shape}: {a:?} {b:?} against {c:?} {d:?}");
        }
        let passages = (0..rows * cols)
            .filter(|&i| maze.data[i / cols][i % cols] == OPEN && !thin.outlines[i].is_empty())
            .count();
        assert_eq!(svg.matches("<polygon").count(), passages, "{shape}");

        // The PNG draws a wall across the middle of every wall the canvas draws.
        let picture = crate::raster::Painter::new(shape, rows, cols, 1.0)
            .unwrap()
            .with_thin_walls(&maze, scheme.color_block, walls::WALL_WIDTH)
            .draw(&crate::svg::cell_colors(&maze, &scheme, &[], &vec![]), scheme.color_bg, None);
        let pixel = |(x, y): Point| crate::raster::rgb_of(*picture.get_pixel(x as u32, y as u32));
        for &(a, b) in &walls {
            let middle = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
            assert_eq!(pixel(middle), scheme.color_block, "{shape}: no wall at {middle:?}");
        }
        for (index, outline) in thin.outlines.iter().enumerate().filter(|(_, o)| !o.is_empty()) {
            let open = maze.data[index / cols][index % cols] == OPEN;
            let at = pixel(centre(outline));
            assert!(if open { at != scheme.color_bg } else { at != scheme.color_open }, "{shape} {index}");
        }

        // On the smallest GIF, walls stay a pixel thick, so they still show.
        let zoom = 0.1;
        let small = crate::raster::Painter::new(shape, rows, cols, zoom)
            .unwrap()
            .with_thin_walls(&maze, scheme.color_block, walls::WALL_WIDTH)
            .draw(&crate::svg::cell_colors(&maze, &scheme, &[], &vec![]), scheme.color_bg, None);
        let tiles = walls::outlines(&maze, zoom);
        for (a, b) in walls::maze_walls(&maze, &tiles, zoom) {
            let middle = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
            // A wall along the outer edge may lie on the picture's last column or row.
            let (x, y) = ((middle.0 as u32).min(small.width() - 1), (middle.1 as u32).min(small.height() - 1));
            let at = crate::raster::rgb_of(*small.get_pixel(x, y));
            assert!(at != scheme.color_bg && at != scheme.color_open, "{shape}: wall at {middle:?} faded");
        }
    }
}

#[test]
fn thin_walls_leave_hit_testing_to_the_cells() {
    for shape in UnitShape::ALL {
        let (rows, cols) = if matches!(shape, UnitShape::Penrose | UnitShape::AmmannBeenker) {
            (14, 14)
        } else {
            (4, 5)
        };
        let mut canvas = Canvas::new(Maze::new(shape, rows, cols, OPEN), &ColorScheme::default());
        // The first cell past the top row; the irregular grids leave some places empty.
        let wall = (cols..rows * cols).find(|&i| !canvas.polygons[i].is_empty()).unwrap();
        canvas.set_cell((wall / cols, wall % cols), BLOCK);
        let before: Vec<_> = (0..rows * cols)
            .filter(|&i| !canvas.polygons[i].is_empty())
            .map(|i| canvas.cell_at(centre(&canvas.polygons[i])))
            .collect();
        canvas.set_thin(true);
        let after: Vec<_> = (0..rows * cols)
            .filter(|&i| !canvas.polygons[i].is_empty())
            .map(|i| canvas.cell_at(centre(&canvas.polygons[i])))
            .collect();
        assert_eq!(before, after, "{shape}");
        // A wall cell, drawn as nothing, can still be picked to open it.
        let picked = canvas.cell_at(centre(&canvas.polygons[wall]));
        assert_eq!(picked, Some((wall / cols, wall % cols)), "{shape}");
    }
}

#[test]
fn thin_walls_follow_carved_cells() {
    let scheme = ColorScheme::default();
    let mut canvas = Canvas::new(Maze::new(UnitShape::Square, 5, 5, BLOCK), &scheme);
    canvas.set_thin(true);
    let walls = |canvas: &Canvas, row: usize, col: usize| canvas.thin.as_ref().unwrap().walls[row * 5 + col].len();
    assert_eq!(canvas.thin.as_ref().unwrap().walls.concat(), vec![]);
    // A generator carving through walls opens cells by marking them.
    canvas.apply(&[(canvas.node(2, 2).unwrap(), Mark::Visiting(Rank::MAX))]);
    assert_eq!(walls(&canvas, 2, 2), 4);
    canvas.apply(&[(canvas.node(2, 3).unwrap(), Mark::Open)]);
    assert_eq!((walls(&canvas, 2, 2), walls(&canvas, 2, 3)), (3, 3));
    assert_eq!(canvas.colours()[0], color(scheme.color_bg));

    let mut canvas = Canvas::new(Maze::new(UnitShape::Square, 1, 3, OPEN), &scheme);
    canvas.set_thin(true);
    let edge = |canvas: &Canvas| {
        let walls = &canvas.thin.as_ref().unwrap().walls;
        (walls[1].len(), walls[2].len())
    };
    // The middle cell has walls above and below; the last one has three.
    assert_eq!(edge(&canvas), (2, 3));
    canvas.set_cell((0, 2), BLOCK);
    assert_eq!(edge(&canvas), (3, 0));

    // A new thickness draws the bars again, that thick.
    let thick = View { wall_width: 7.0, ..view() };
    let before = canvas.walls_shape(whole(Pos2::ZERO), view().wall_width, None).unwrap();
    let after = canvas.walls_shape(whole(Pos2::ZERO), thick.wall_width, None).unwrap();
    assert!(!Arc::ptr_eq(&before, &after));
    let across = |mesh: &Mesh| mesh.vertices[0].pos.distance(mesh.vertices[3].pos);
    assert!((across(&before) - walls::WALL_WIDTH).abs() < 0.01 && (across(&after) - 7.0).abs() < 0.01);

    // A solver's marks change no wall, so the bars on screen are kept.
    let bars = canvas.walls_shape(whole(Pos2::ZERO), view().wall_width, None).unwrap();
    canvas.apply(&[(canvas.node(0, 0).unwrap(), Mark::Path)]);
    assert!(Arc::ptr_eq(&bars, &canvas.walls_shape(whole(Pos2::ZERO), view().wall_width, None).unwrap()));
    canvas.set_cell((0, 1), BLOCK);
    assert!(!Arc::ptr_eq(&bars, &canvas.walls_shape(whole(Pos2::ZERO), view().wall_width, None).unwrap()));
}

#[test]
fn open_terrain_has_its_own_colour_and_shows_through_marks() {
    let scheme = ColorScheme::default();
    let mut canvas = Canvas::new(Maze::new(UnitShape::Square, 1, 3, OPEN), &scheme);
    canvas.set_terrain((0, 1), Terrain::Mud);
    canvas.set_terrain((0, 2), Terrain::Water);
    let fills = canvas.colours();
    assert_eq!(fills, [color(scheme.color_open), color(scheme.color_mud), color(scheme.color_water)]);
    let path = [0, 1, 2].map(|col| (canvas.node(0, col).unwrap(), Mark::Path));
    canvas.apply(&path);
    let [plain, mud, water] = canvas.colours()[..] else { unreachable!() };
    // Plain ground takes the mark; mud and water mix theirs in, and stay apart.
    assert_eq!(plain, color(scheme.color_path));
    assert!(mud != plain && water != plain && mud != water);
    let amount = f32::from(GROUND_SHOWS) / 255.0;
    assert_eq!(mud, mix(color(scheme.color_path), color(scheme.color_mud), amount));
}

#[test]
fn rounded_cells_keep_their_size_and_ring_cells_are_covered_whole() {
    let canvas = Canvas::new(Maze::new(UnitShape::Square, 3, 3, OPEN), &ColorScheme::default());
    let (polygon, shape) = (&canvas.polygons[4], &canvas.shapes[4]);
    assert_eq!(shape.len(), polygon.len() * 5);
    let span = |points: &[Point]| {
        points.iter().map(|p| p.0).fold(f32::MIN, f32::max) - points.iter().map(|p| p.0).fold(f32::MAX, f32::min)
    };
    assert!((span(shape) - span(polygon)).abs() < 0.01, "rounding trims corners, not sides");

    let area = |points: &[Point]| {
        (0..points.len())
            .map(|i| {
                let (a, b) = (points[i], points[(i + 1) % points.len()]);
                a.0 * b.1 - b.0 * a.1
            })
            .sum::<f32>()
            .abs()
            / 2.0
    };
    let circle = Canvas::new(Maze::new(UnitShape::Circular, 4, 8, OPEN), &ColorScheme::default());
    let mesh = circle.build_mesh(|(x, y)| Pos2::new(x, y)).mesh;
    let covered = mesh
        .indices
        .chunks(3)
        .map(|t| area(&[t[0], t[1], t[2]].map(|i| (mesh.vertices[i as usize].pos.x, mesh.vertices[i as usize].pos.y))))
        .sum::<f32>();
    let drawn: f32 = circle.shapes.iter().map(|shape| area(shape)).sum();
    let sharp: f32 = circle.polygons.iter().map(|polygon| area(polygon)).sum();
    assert!((covered - drawn).abs() < drawn * 1e-3, "triangles {covered} cover the cells {drawn}");
    assert!(drawn < sharp * 0.995, "ring cells lose their corners: {drawn} of {sharp}");
}

#[test]
fn mesh_and_hit_test_skip_void_cells() {
    for shape in UnitShape::ALL {
        // A small Penrose grid is mostly void places; it is covered by its own tests.
        if matches!(shape, UnitShape::Penrose | UnitShape::AmmannBeenker) {
            continue;
        }
        let mut maze = Maze::new(shape, 3, 4, OPEN);
        maze.data[0][0] = VOID;
        let canvas = Canvas::new(maze, &ColorScheme::default());
        let mesh = canvas.build_mesh(|(x, y)| Pos2::new(x, y)).mesh;
        let visible: usize = canvas.shapes[1..].iter().map(Vec::len).sum();
        assert_eq!(mesh.vertices.len(), visible, "{shape}");
        assert!(mesh.is_valid(), "{shape}");

        let at = |i: usize| canvas.cell_at(centre(&canvas.polygons[i]));
        assert_eq!(at(5), Some((1, 1)), "{shape}");
        assert_ne!(at(0), Some((0, 0)), "{shape}");

        let light = Light {
            cell: canvas.node(1, 1).unwrap(),
            time: 1.0,
            motion: 1.0,
            accent: Color32::WHITE,
            trail: None,
            background: Color32::BLACK,
            finale: None,
            fade: 1.0,
            breath: 1.0,
        };
        let effects = EffectOptions::from_args(&[ArgEffect::Torch, ArgEffect::Ripple], 1.0);
        let mut canvas = canvas;
        let lit = canvas.lit(&effects, light, vec2(200.0, 150.0));
        let lit = canvas.lit_mesh(whole(Pos2::ZERO), &lit);
        assert!(lit.is_valid(), "{shape}");
        assert_eq!(lit.vertices.len(), mesh.vertices.len(), "{shape}");
        assert_ne!(lit.vertices, mesh.vertices, "{shape}");
    }
}

/// A canvas of `side`² cells, fitted to a 600-point square, with the light on its middle cell.
fn lit_square(side: usize) -> Canvas {
    let mut canvas = Canvas::new(Maze::new(UnitShape::Square, side, side, OPEN), &ColorScheme::default());
    canvas.view = Viewport::fit(canvas.size, vec2(600.0, 600.0));
    canvas
}

fn light_at(canvas: &Canvas, side: usize) -> Light {
    Light {
        cell: canvas.node(side / 2, side / 2).unwrap(),
        time: 0.7,
        motion: 0.7,
        accent: Color32::WHITE,
        trail: None,
        background: Color32::BLACK,
        finale: None,
        fade: 1.0,
        breath: 1.0,
    }
}

#[test]
fn effects_cover_the_same_share_of_the_canvas_at_any_cell_count() {
    let effects = EffectOptions::from_args(&[ArgEffect::Torch], 1.0);
    let shares: Vec<f32> = [20, 60]
        .into_iter()
        .map(|side| {
            let canvas = lit_square(side);
            let lit = canvas.lit(&effects, light_at(&canvas, side), vec2(600.0, 600.0));
            canvas.in_reach(&lit).len() as f32 / (side * side) as f32
        })
        .collect();
    assert!((shares[0] - shares[1]).abs() < 0.08, "share of cells in reach: {shares:?}");
    assert!(shares[1] > 0.1 && shares[1] < 0.4, "{shares:?}");
}

#[test]
fn zooming_keeps_the_effects_size_on_screen() {
    let effects = EffectOptions::from_args(&[ArgEffect::Torch], 1.0);
    let mut canvas = lit_square(30);
    let light = light_at(&canvas, 30);
    let before = canvas.lit(&effects, light, vec2(600.0, 600.0));
    let (screen, cells) = (before.reach() * before.scale, canvas.in_reach(&before).len());
    canvas.view.scale *= 2.0;
    let after = canvas.lit(&effects, light, vec2(600.0, 600.0));
    assert!((after.reach() * after.scale - screen).abs() < 1e-3, "the same size on screen");
    assert!(canvas.in_reach(&after).len() < cells / 2, "fewer, larger cells inside it");
}

#[test]
fn only_cells_in_reach_are_drawn_again() {
    let effects = EffectOptions::from_args(&[ArgEffect::Ripple], 1.0);
    let mut canvas = lit_square(40);
    let plain = canvas.mesh(whole(Pos2::ZERO));
    let lit = canvas.lit(&effects, light_at(&canvas, 40), vec2(600.0, 600.0));
    assert!(lit.bends);
    let reached: std::collections::HashSet<usize> = canvas.in_reach(&lit).into_iter().collect();
    let drawn = canvas.lit_mesh(whole(Pos2::ZERO), &lit);
    let world = canvas.cache.world().unwrap();
    for (index, &(start, count)) in world.cells.iter().enumerate() {
        let range = start as usize..(start + count) as usize;
        if !reached.contains(&index) {
            assert_eq!(drawn.vertices[range.clone()], plain.vertices[range], "cell {index} is out of reach");
        }
    }
    assert!(reached.len() < world.cells.len() / 2);
}

#[test]
fn too_many_cells_in_reach_keep_cells_still() {
    let effects = EffectOptions::from_args(&[ArgEffect::Torch, ArgEffect::Ripple], 2.0);
    let canvas = lit_square(400);
    let lit = canvas.lit(&effects, light_at(&canvas, 400), vec2(600.0, 600.0));
    assert!(canvas.in_reach(&lit).len() > MOST_BENT_CELLS);
    assert!(!lit.bends, "only colours change");
}

/// A plain 20×20 canvas and the light far from its top-left corner, for the effects along the run.
fn along_canvas() -> (Canvas, Light) {
    let mut canvas = lit_square(20);
    canvas.mesh(whole(Pos2::ZERO));
    let light = light_at(&canvas, 36);
    (canvas, light)
}

/// The cells whose drawing differs between two meshes of the same canvas.
fn changed(canvas: &Canvas, plain: &Mesh, drawn: &Mesh) -> std::collections::BTreeSet<usize> {
    let world = canvas.cache.world().unwrap();
    (0..world.cells.len())
        .filter(|&index| {
            let (start, count) = world.cells[index];
            let range = start as usize..(start + count) as usize;
            drawn.vertices[range.clone()] != plain.vertices[range]
        })
        .collect()
}

fn visiting(canvas: &Canvas, cells: &[(usize, usize)]) -> Vec<(Node, Mark)> {
    cells
        .iter()
        .map(|&(row, col)| (canvas.node(row, col).unwrap(), Mark::Visiting(Rank::MAX)))
        .collect()
}

#[test]
fn trail_and_pop_fade_out_after_a_cell_is_reached() {
    let effects = EffectOptions::from_args(&[ArgEffect::Trail, ArgEffect::Pop], 1.0);
    let (mut canvas, light) = along_canvas();
    canvas.set_clock(10.0);
    canvas.apply_recorded(&visiting(&canvas, &[(0, 0)]));
    let plain = canvas.mesh(whole(Pos2::ZERO));
    let soon = Light {
        time: 10.05,
        motion: 10.05,
        ..light
    };
    let lit = canvas.lit(&effects, soon, vec2(600.0, 600.0));
    let drawn = canvas.lit_mesh(whole(Pos2::ZERO), &lit);
    assert!(changed(&canvas, &plain, &drawn).contains(&0), "glowing and growing at first");
    let later = Light {
        time: 12.5,
        motion: 12.5,
        ..light
    };
    let lit = canvas.lit(&effects, later, vec2(600.0, 600.0));
    let drawn = canvas.lit_mesh(whole(Pos2::ZERO), &lit);
    assert!(!changed(&canvas, &plain, &drawn).contains(&0), "full size and its own colour after");
    // A new rank for a cell already visited does not start it again.
    canvas.set_clock(12.0);
    canvas.apply_recorded(&[(canvas.node(0, 0).unwrap(), Mark::Visiting(Rank::MAX - 1))]);
    let lit = canvas.lit(&effects, later, vec2(600.0, 600.0));
    let drawn = canvas.lit_mesh(whole(Pos2::ZERO), &lit);
    let plain = canvas.mesh(whole(Pos2::ZERO));
    assert!(!changed(&canvas, &plain, &drawn).contains(&0));
}

#[test]
fn reveal_and_backtrack_change_only_the_cells_they_name() {
    let (mut canvas, light) = along_canvas();
    canvas.apply(&visiting(&canvas, &[(0, 0), (0, 1)]));
    canvas.apply(&[(canvas.node(0, 2).unwrap(), Mark::Traversed), (canvas.node(0, 3).unwrap(), Mark::Open)]);
    let plain = canvas.mesh(whole(Pos2::ZERO));

    let effects = EffectOptions::from_args(&[ArgEffect::Reveal], 1.0);
    let lit = canvas.lit(&effects, light, vec2(600.0, 600.0));
    let drawn = canvas.lit_mesh(whole(Pos2::ZERO), &lit);
    let dimmed = changed(&canvas, &plain, &drawn);
    assert_eq!(dimmed.len(), 400 - 4, "every cell not reached");
    assert!((0..4).all(|index| !dimmed.contains(&index)));

    let effects = EffectOptions::from_args(&[ArgEffect::Backtrack], 1.0);
    let lit = canvas.lit(&effects, light, vec2(600.0, 600.0));
    let drawn = canvas.lit_mesh(whole(Pos2::ZERO), &lit);
    assert_eq!(changed(&canvas, &plain, &drawn), [2, 3].into(), "only the cells stepped back past");
}

#[test]
fn a_finished_build_keeps_its_trail_and_the_marks_its_effects_read() {
    let (mut canvas, light) = along_canvas();
    canvas.apply(&visiting(&canvas, &[(0, 0), (0, 1)]));
    canvas.apply(&[(canvas.node(0, 2).unwrap(), Mark::Open)]);
    let reached = canvas.run.reached.clone();
    canvas.finish_maze(canvas.maze.clone());
    assert_eq!(canvas.run.reached, reached, "the trail fades in its own time");
    assert!(canvas.is_marked());
    let plain = canvas.mesh(whole(Pos2::ZERO));
    let effects = EffectOptions::from_args(&[ArgEffect::Reveal], 1.0);
    let lit = canvas.lit(&effects, light, vec2(600.0, 600.0));
    let drawn = canvas.lit_mesh(whole(Pos2::ZERO), &lit);
    let dimmed = changed(&canvas, &plain, &drawn);
    assert_eq!(dimmed.len(), 400 - 3, "the cells the build showed stay lit");
    let effects = EffectOptions::from_args(&[ArgEffect::Backtrack], 1.0);
    let lit = canvas.lit(&effects, light, vec2(600.0, 600.0));
    let drawn = canvas.lit_mesh(whole(Pos2::ZERO), &lit);
    assert_eq!(changed(&canvas, &plain, &drawn), [2].into(), "the cell it stepped back past stays muted");

    canvas.reset_colors();
    assert!(!canvas.is_marked(), "a new run starts clean");
}

#[test]
fn a_finished_build_turns_from_its_last_colours_to_the_maze_over_a_second() {
    let (mut canvas, _) = along_canvas();
    canvas.set_clock(5.0);
    canvas.apply(&visiting(&canvas, &[(0, 0), (0, 1)]));
    let before = canvas.colours();
    canvas.finish_maze(canvas.maze.clone());
    let own = canvas.colours();
    assert_ne!(before[0], own[0]);
    canvas.settle_from(before.clone(), None);
    assert!(canvas.is_settling());
    assert_eq!(canvas.colours()[0], before[0], "it starts where the build left off");
    canvas.set_clock(5.0 + FADE_OUT_SECONDS / 2.0);
    let halfway = canvas.colours()[0];
    assert!(halfway != before[0] && halfway != own[0], "{halfway:?}");
    canvas.set_clock(5.0 + FADE_OUT_SECONDS);
    assert!(!canvas.is_settling());
    assert_eq!(canvas.colours(), own, "and ends on the maze's own colours");
}

#[test]
fn the_beacon_lights_two_rings_of_open_cells_around_the_ends_only() {
    let effects = EffectOptions::from_args(&[ArgEffect::Beacon], 1.0);
    let (mut canvas, light) = along_canvas();
    let (start, goal) = (canvas.node(0, 0).unwrap(), canvas.node(10, 10).unwrap());
    canvas.note_ends(&[(start, Pin::Start), (goal, Pin::Goal)], 0.0);
    let plain = canvas.mesh(whole(Pos2::ZERO));
    let lit = canvas.lit(&effects, light, vec2(600.0, 600.0));
    let drawn = canvas.lit_mesh(whole(Pos2::ZERO), &lit);
    let inner = [1, 20, 190, 209, 211, 230];
    let outer = [2, 21, 40, 170, 189, 191, 208, 212, 229, 231, 250];
    let around: std::collections::BTreeSet<usize> = inner.into_iter().chain(outer).collect();
    assert_eq!(changed(&canvas, &plain, &drawn), around, "never the ends themselves");
    let tint = |index: usize| {
        let world = canvas.cache.world().unwrap();
        let start = world.cells[index].0 as usize;
        let (a, b) = (plain.vertices[start].color, drawn.vertices[start].color);
        (a.r().abs_diff(b.r()) as u32) + (a.g().abs_diff(b.g()) as u32) + (a.b().abs_diff(b.b()) as u32)
    };
    assert!(tint(1) > tint(2), "the outer ring is fainter");
}

#[test]
fn flow_floods_a_finished_build_outward_from_the_start() {
    let effects = EffectOptions::from_args(&[ArgEffect::Flow], 1.0);
    let (mut canvas, light) = along_canvas();
    canvas.set_clock(5.0);
    let before = canvas.colours();
    canvas.settle_from(before, canvas.node(0, 0));
    let lit_at = |canvas: &mut Canvas, seconds: f32| {
        canvas.set_clock(seconds);
        let plain = canvas.mesh(whole(Pos2::ZERO));
        let lit = canvas.lit(
            &effects,
            Light {
                time: seconds,
                motion: seconds,
                ..light
            },
            vec2(600.0, 600.0),
        );
        let drawn = canvas.lit_mesh(whole(Pos2::ZERO), &lit);
        changed(canvas, &plain, &drawn)
    };
    let early = lit_at(&mut canvas, 5.0 + FADE_OUT_SECONDS * 0.1);
    assert!(early.contains(&0) && !early.contains(&(19 * 20 + 19)), "{early:?}");
    let late = lit_at(&mut canvas, 5.0 + FADE_OUT_SECONDS * 0.9);
    assert!(late.contains(&(19 * 20 + 19)) && !late.contains(&0), "{late:?}");
    assert!(lit_at(&mut canvas, 5.0 + FADE_OUT_SECONDS).is_empty(), "gone with the settle");
}

#[test]
fn frontier_lights_the_open_doors_a_run_left_behind_not_its_edge() {
    let effects = EffectOptions::from_args(&[ArgEffect::Frontier], 1.0);
    let marked = |cells: &[((usize, usize), Mark)]| {
        let (mut canvas, light) = along_canvas();
        let marks: Vec<(Node, Mark)> = cells
            .iter()
            .map(|&((row, col), mark)| (canvas.node(row, col).unwrap(), mark))
            .collect();
        canvas.apply(&marks);
        let plain = canvas.mesh(whole(Pos2::ZERO));
        let lit = canvas.lit(&effects, light, vec2(600.0, 600.0));
        let drawn = canvas.lit_mesh(whole(Pos2::ZERO), &lit);
        assert!(changed(&canvas, &plain, &drawn).is_empty(), "the cells keep their colour around the doors");
        let doors: std::collections::BTreeSet<usize> = (0..canvas.centres.len())
            .filter(|&index| canvas.run_look(index, &lit).2 > 0.0)
            .collect();
        let added = drawn.vertices.len() - plain.vertices.len();
        assert_eq!(added > 0, !doors.is_empty(), "a door is drawn over each");
        doors
    };
    // Breadth first: a filled block whose edge is still being visited leaves no door open behind it.
    let block: Vec<((usize, usize), Mark)> = (0..3)
        .flat_map(|row| (0..3).map(move |col| (row, col)))
        .map(|(row, col)| {
            let mark = if row == 2 || col == 2 {
                Mark::Visiting(Rank::MAX)
            } else {
                Mark::Traversed
            };
            ((row, col), mark)
        })
        .collect();
    assert!(marked(&block).is_empty(), "the visiting edge is not lit");
    // Depth first: a corridor along the top passes side ways it has not taken.
    let mut corridor: Vec<((usize, usize), Mark)> = (0..5).map(|col| ((0, col), Mark::Traversed)).collect();
    corridor.push(((0, 5), Mark::Visiting(Rank::MAX)));
    assert_eq!(marked(&corridor), (0..5).collect(), "every cell passed with a way down left open");
}

#[test]
fn flow_runs_on_the_route_from_the_start_at_the_runs_pace_for_as_long_as_it_shows() {
    let (mut canvas, light) = along_canvas();
    let route: Vec<Node> = (0..20).map(|col| canvas.node(0, col).unwrap()).collect();
    canvas.set_flow(&route);
    let plain = canvas.mesh(whole(Pos2::ZERO));
    let effects = EffectOptions::from_args(&[ArgEffect::Flow], 1.0);
    let lit_now = |canvas: &mut Canvas| {
        let lit = canvas.lit(&effects, light, vec2(600.0, 600.0));
        let drawn = canvas.lit_mesh(whole(Pos2::ZERO), &lit);
        changed(canvas, &plain, &drawn)
    };
    // At 10 cells a second, 0.25 s brings the band's head 2.5 cells in from the start.
    canvas.advance_flow(0.25, 10.0);
    assert_eq!(lit_now(&mut canvas), [0, 1, 2].into(), "it enters at the start");
    canvas.advance_flow(1.0, 10.0);
    let on = lit_now(&mut canvas);
    assert!(!on.is_empty() && on.iter().all(|&index| (6..13).contains(&index)), "{on:?}");
    // A minute later the band still runs, on the route only.
    let mut lit_any = false;
    for _ in 0..40 {
        canvas.advance_flow(60.0 / 40.0 + 0.01, 10.0);
        let on = lit_now(&mut canvas);
        assert!(on.iter().all(|&index| index < 20), "{on:?}");
        lit_any |= !on.is_empty();
    }
    assert!(lit_any, "no time limit");
    canvas.set_flow(&[]);
    assert!(lit_now(&mut canvas).is_empty(), "no route, no band");
}

#[test]
fn while_paused_the_trail_holds_and_what_moves_finishes() {
    let effects = EffectOptions::from_args(&[ArgEffect::Trail, ArgEffect::Pop, ArgEffect::Ripple], 1.0);
    let (mut canvas, light) = along_canvas();
    canvas.set_clock(1.0);
    canvas.apply(&visiting(&canvas, &[(5, 5)]));
    let index = 5 * 20 + 5;
    let at = |run: f32, motion: f32| Light { time: run, motion, ..light };
    let fresh = canvas.lit(&effects, at(1.05, 1.05), vec2(600.0, 600.0));
    let (tinted, scale, _) = canvas.run_look(index, &fresh);
    assert!(tinted.is_some() && scale < 1.0 && !fresh.pulses.is_empty());
    assert!(canvas.is_moving(&effects, 1.05));
    // Paused for four seconds: the run's clock holds, the motion clock does not.
    let paused = canvas.lit(&effects, at(1.05, 5.05), vec2(600.0, 600.0));
    let (held, scale, _) = canvas.run_look(index, &paused);
    assert_eq!(held, tinted, "the trail holds");
    assert_eq!(scale, 1.0, "the cell has finished growing");
    assert!(paused.pulses.is_empty(), "the ripple has finished");
    assert!(!canvas.is_moving(&effects, 5.05), "nothing left to move");
}

#[test]
fn a_paused_newest_cell_starts_ripples_and_pops_again_slowly() {
    let (mut canvas, _) = along_canvas();
    let cell = canvas.node(5, 5).unwrap();
    let index = 5 * 20 + 5;
    canvas.set_clock(1.0);
    canvas.pulse_at(cell, true, true);
    assert_eq!((canvas.run.pulses.len(), canvas.run.born[index]), (1, 1.0));
    canvas.set_clocks(1.0, 1.1);
    canvas.pulse_at(cell, true, true);
    assert_eq!((canvas.run.pulses.len(), canvas.run.born[index]), (1, 1.0), "not before the gaps are up");
    canvas.set_clocks(1.0, 2.0);
    canvas.pulse_at(cell, true, true);
    assert_eq!((canvas.run.pulses.len(), canvas.run.born[index]), (2, 2.0));
    canvas.set_clocks(1.0, 3.0);
    canvas.pulse_at(cell, false, false);
    assert_eq!((canvas.run.pulses.len(), canvas.run.born[index]), (2, 2.0), "only what is switched on");
}

#[test]
fn ripples_start_at_reached_cells_a_few_at_a_time() {
    let (mut canvas, _) = along_canvas();
    canvas.set_clock(1.0);
    canvas.apply(&visiting(&canvas, &[(0, 0), (0, 1), (0, 2)]));
    assert_eq!(canvas.run.pulses.len(), 1, "one ripple at a time");
    for step in 0..40 {
        canvas.set_clock(2.0 + step as f32 * (PULSE_GAP + 0.001));
        canvas.apply(&visiting(&canvas, &[(1 + step / 20, step % 20)]));
    }
    assert_eq!(canvas.run.pulses.len(), MOST_PULSES);
    canvas.reset_colors();
    assert!(canvas.run.pulses.is_empty());
}

#[test]
fn rings_that_meet_push_no_further_than_one() {
    let effects = EffectOptions::from_args(&[ArgEffect::Ripple], 2.0);
    let (canvas, light) = along_canvas();
    let mut lit = canvas.lit(&effects, light, vec2(600.0, 600.0));
    let (cell, from) = (5 * 20 + 5, 5 * 20 + 3);
    let (centre, at) = (canvas.centres[cell], canvas.centres[from]);
    // Old enough for its ring to have come just to the cell.
    let age = (centre.0 - at.0).hypot(centre.1 - at.1) * lit.scale / lit.sizes.speed;
    lit.pulses = vec![Pulse { at, age }; MOST_PULSES];
    let before = canvas.shapes[cell].clone();
    let mut corners = before.clone();
    lit.deform(centre, &mut corners);
    let moved = (corners[0].0 - before[0].0).hypot(corners[0].1 - before[0].1) * lit.scale;
    assert!(moved > 0.0 && moved <= lit.sizes.push + 1e-3, "{moved} of {}", lit.sizes.push);
}

#[test]
fn the_burst_runs_along_the_route_only() {
    let effects = EffectOptions::from_args(&[ArgEffect::Ripple], 1.0);
    let (mut canvas, light) = along_canvas();
    let plain = canvas.mesh(whole(Pos2::ZERO));
    let route: Vec<Node> = (0..20).map(|col| canvas.node(0, col).unwrap()).collect();
    canvas.set_flow(&route);
    let mut lit_any = std::collections::BTreeSet::new();
    for twentieth in 0..20 {
        let lit = canvas.lit(
            &effects,
            Light {
                // The run was paused for a while, so its clock is behind the one the burst goes by.
                time: 4.0,
                motion: 10.0 + twentieth as f32 * 0.05,
                finale: Some(Finale::Burst(10.0)),
                ..light
            },
            vec2(600.0, 600.0),
        );
        let drawn = canvas.lit_mesh(whole(Pos2::ZERO), &lit);
        lit_any.extend(changed(&canvas, &plain, &drawn));
    }
    assert!(!lit_any.is_empty() && lit_any.iter().all(|&index| index < 20), "{lit_any:?}");
}

#[test]
fn the_effects_of_a_run_come_and_go_with_its_fade() {
    let effects =
        EffectOptions::from_args(&[ArgEffect::Torch, ArgEffect::Trail, ArgEffect::Pop, ArgEffect::Reveal], 1.0);
    let (mut canvas, light) = along_canvas();
    canvas.set_clock(10.0);
    canvas.apply_recorded(&visiting(&canvas, &[(9, 9), (9, 10)]));
    let plain = canvas.mesh(whole(Pos2::ZERO));
    let mut drawn = |fade| {
        let lit = canvas.lit(
            &effects,
            Light {
                time: 10.05,
                motion: 10.05,
                fade,
                ..light
            },
            vec2(600.0, 600.0),
        );
        let mesh = canvas.lit_mesh(whole(Pos2::ZERO), &lit);
        changed(&canvas, &plain, &mesh).len()
    };
    assert_eq!(drawn(0.0), 0, "nothing shows before the run's effects come in");
    let (half, full) = (drawn(0.5), drawn(1.0));
    assert!(half > 0 && full >= half, "{half} {full}");
}

#[test]
fn thin_walls_take_the_light() {
    let mut maze = Maze::new(UnitShape::Square, 20, 20, OPEN);
    (0..20).for_each(|row| maze.data[row][10] = BLOCK);
    let mut canvas = Canvas::new(maze, &ColorScheme::default());
    canvas.view = Viewport::fit(canvas.size, vec2(600.0, 600.0));
    canvas.set_thin(true);
    let (near, far) = (canvas.node(10, 9).unwrap(), canvas.node(0, 0).unwrap());
    let walls = |canvas: &Canvas, effects: &EffectOptions, cell| {
        let light = Light {
            cell,
            time: 1.0,
            motion: 1.0,
            accent: Color32::WHITE,
            trail: None,
            background: Color32::BLACK,
            finale: None,
            fade: 1.0,
            breath: 1.0,
        };
        let lit = canvas.lit(effects, light, vec2(600.0, 600.0));
        let mesh = canvas.build_walls(whole(Pos2::ZERO), 0.1, Some(&lit));
        mesh.vertices.iter().map(|vertex| vertex.color).collect::<Vec<_>>()
    };
    let plain: Vec<Color32> = canvas
        .build_walls(whole(Pos2::ZERO), 0.1, None)
        .vertices
        .iter()
        .map(|vertex| vertex.color)
        .collect();
    assert!(!plain.is_empty());
    let torch = walls(&canvas, &EffectOptions::from_args(&[ArgEffect::Torch], 1.0), far);
    let sum = |colour: &Color32| colour.r() as u16 + colour.g() as u16 + colour.b() as u16;
    let dimmed = torch.iter().zip(&plain).filter(|(lit, plain)| sum(lit) < sum(plain)).count();
    assert!(dimmed > plain.len() / 2, "the torch dims walls out of its reach: {dimmed} of {}", plain.len());
    let near = walls(&canvas, &EffectOptions::from_args(&[ArgEffect::Torch], 1.0), near);
    let brighter = near.iter().zip(&torch).filter(|(near, far)| sum(near) > sum(far)).count();
    assert!(brighter > 0, "walls near the light keep more of their colour");
}

#[test]
fn effects_cover_the_same_share_of_the_canvas_on_every_shape() {
    let effects = EffectOptions::from_args(&[ArgEffect::Torch], 1.0);
    for shape in UnitShape::ALL {
        let shares: Vec<f32> = [20, 50]
            .into_iter()
            .map(|side| {
                let mut canvas = Canvas::new(Maze::new(shape, side, side, OPEN), &ColorScheme::default());
                canvas.view = Viewport::fit(canvas.size, vec2(600.0, 600.0));
                canvas.mesh(whole(Pos2::ZERO));
                let drawn = canvas
                    .cache
                    .world()
                    .unwrap()
                    .cells
                    .iter()
                    .filter(|&&(_, count)| count > 0)
                    .count();
                // The drawn cell nearest the middle of the maze.
                let middle = (canvas.size.x / 2.0, canvas.size.y / 2.0);
                let (index, _) = canvas
                    .centres
                    .iter()
                    .enumerate()
                    .filter(|&(index, _)| canvas.cache.world().unwrap().cells[index].1 > 0)
                    .map(|(index, c)| (index, (c.0 - middle.0).hypot(c.1 - middle.1)))
                    .fold((0, f32::MAX), |best, next| if next.1 < best.1 { next } else { best });
                let cell = canvas.node(index / side, index % side).unwrap();
                let light = Light { cell, ..light_at(&canvas, 0) };
                let lit = canvas.lit(&effects, light, vec2(600.0, 600.0));
                // Cells in reach as a share of the canvas: each covers the maze's area on
                // screen over the cells drawn.
                let on_screen = canvas.size.x * canvas.size.y * canvas.view.scale.powi(2);
                canvas.in_reach(&lit).len() as f32 / drawn as f32 * on_screen / (600.0 * 600.0)
            })
            .collect();
        // The light reaches past the edges of a long, low maze, a little more of it in one than in the other.
        assert!((shares[0] - shares[1]).abs() < 0.13, "{shape:?}: {shares:?}");
    }
}

#[test]
fn a_close_view_draws_only_the_cells_in_sight_and_draws_them_as_a_full_one_does() {
    let mut maze = Maze::new(UnitShape::Hexagon, 40, 40, OPEN);
    for (row, col) in (0..40)
        .flat_map(|row| (0..40).map(move |col| (row, col)))
        .filter(|(r, c)| (r * 3 + c) % 4 == 0)
    {
        maze.data[row][col] = BLOCK;
    }
    let mut canvas = Canvas::new(maze, &ColorScheme::default());
    canvas.set_thin(true);
    let area = Rect::from_min_size(Pos2::new(10.0, 20.0), vec2(200.0, 150.0));
    canvas.view = Viewport::fit(canvas.size, area.size());
    let fitted = canvas.view.scale;
    // Seen whole, every cell is drawn.
    let all = canvas.mesh(area);
    assert!(canvas.cache.shown().unwrap().cells.is_none());
    let all_walls = canvas.walls_shape(area, 0.1, None).unwrap();

    canvas.view.zoom_at(6.0, area.size() * 0.5, fitted);
    let full = canvas.build_mesh(|point| canvas.to_screen(area.min, point));
    let close = canvas.mesh(area);
    assert!(close.vertices.len() * 4 < all.vertices.len(), "{} of {}", close.vertices.len(), all.vertices.len());
    assert!(canvas.walls_shape(area, 0.1, None).unwrap().vertices.len() * 4 < all_walls.vertices.len());
    let shown = canvas.cache.shown().unwrap().cells.clone().unwrap();
    for (index, &(start, count)) in full.cells.iter().enumerate() {
        let vertices = &full.mesh.vertices[start as usize..(start + count) as usize];
        let on_screen = vertices.iter().any(|vertex| area.contains(vertex.pos));
        let (at, drawn) = shown[index];
        assert!(!on_screen || drawn == count, "cell {index} is in sight");
        if drawn > 0 {
            assert_eq!(&close.vertices[at as usize..(at + drawn) as usize], vertices, "cell {index}");
        }
    }
    // Every triangle joins corners of one drawn cell.
    assert_eq!(close.indices.len() % 3, 0);
    assert!(close.indices.iter().all(|&index| (index as usize) < close.vertices.len()));

    // A mark recolours its cell where the close view drew it.
    let middle = canvas.node(20, 20).unwrap();
    canvas.apply(&[(middle, Mark::Path)]);
    let marked = canvas.mesh(area);
    let (at, count) = canvas.cache.shown().unwrap().cells.as_ref().unwrap()[20 * 40 + 20];
    assert!(count > 0);
    let fill = canvas.fill_of(20 * 40 + 20);
    assert!(
        marked.vertices[at as usize..(at + count) as usize]
            .iter()
            .all(|vertex| vertex.color == fill)
    );
}

#[test]
fn walls_only_keeps_interiors_clear_and_matches_export_geometry() {
    let scheme = ColorScheme::default();
    for shape in UnitShape::ALL {
        let mut maze = Maze::new(shape, 14, 14, OPEN);
        for row in &mut maze.data {
            for cell in row.iter_mut().step_by(3) {
                if *cell == OPEN {
                    *cell = BLOCK;
                }
            }
        }
        let original = maze.data.clone();
        let mut canvas = Canvas::new(maze.clone(), &scheme);
        canvas.set_walls_only(true);
        canvas.set_thin(true);
        let surface = canvas.build_mesh(|(x, y)| Pos2::new(x, y));
        for (index, &(start, count)) in surface.cells.iter().enumerate().filter(|(_, span)| span.1 > 0) {
            let expected = canvas.surface_fill(index);
            assert!(
                surface.mesh.vertices[start as usize..(start + count) as usize]
                    .iter()
                    .all(|v| v.color == expected),
                "{shape}"
            );
        }
        assert!(surface.mesh.vertices.iter().any(|v| v.color != color(scheme.color_bg)), "{shape}");
        let thin = canvas.thin.as_ref().unwrap();
        let owned = walls::owned_walls(&maze, &thin.outlines, 1.0);
        assert!(!owned.is_empty(), "{shape}");
        let bars = canvas.build_walls(whole(Pos2::ZERO), 3.0, None);
        assert_eq!(bars.vertices.len(), owned.len() * 4, "{shape}");
        for ((index, _), bar) in owned.iter().zip(bars.vertices.chunks(4)) {
            assert!(bar.iter().all(|v| v.color == canvas.fill_of(*index)), "{shape}");
        }
        let svg = crate::svg::to_svg(
            &maze,
            &scheme,
            crate::svg::Look {
                walls_only: true,
                seam_marks: false,
                ..Default::default()
            },
            &[],
            &vec![],
        );
        assert!(svg.contains("<polygon"), "{shape}");
        let tint = crate::svg::blend(scheme.color_bg, scheme.color_open, crate::svg::WALL_ONLY_TINT);
        assert!(svg.contains(&format!("fill=\"#{tint:06x}\"")), "{shape}");
        assert_eq!(svg.matches("<path").count(), owned.len(), "{shape}");
        canvas.set_walls_only(false);
        canvas.set_thin(false);
        assert_eq!(canvas.maze.data, original, "{shape}");
    }
}

#[test]
fn walls_only_refreshes_colors_and_closed_neighbours() {
    let scheme = ColorScheme::default();
    let mut canvas = Canvas::new(Maze::new(UnitShape::Square, 1, 3, OPEN), &scheme);
    canvas.set_walls_only(true);
    canvas.set_thin(true);
    let area = whole(Pos2::ZERO);
    canvas.mesh(area);
    let before = canvas.walls_shape(area, 3.0, None).unwrap();
    let node = canvas.node(0, 1).unwrap();
    canvas.apply(&[(node, Mark::Path)]);
    let after = canvas.walls_shape(area, 3.0, None).unwrap();
    assert!(!Arc::ptr_eq(&before, &after));
    assert!(after.vertices.iter().any(|v| v.color == color(scheme.color_path)));
    assert!(canvas.mesh(area).vertices.iter().any(|v| v.color == canvas.surface_fill(1)));
    assert_eq!(canvas.thin.as_ref().unwrap().walls[1].len(), 2);
    canvas.set_cell((0, 2), BLOCK);
    assert_eq!(canvas.thin.as_ref().unwrap().walls[1].len(), 3);
    assert!(canvas.thin.as_ref().unwrap().walls[2].is_empty());
    canvas.set_terrain((0, 0), Terrain::Mud);
    assert!(
        canvas
            .walls_shape(area, 3.0, None)
            .unwrap()
            .vertices
            .iter()
            .any(|v| v.color == color(scheme.color_mud))
    );
}

#[test]
fn the_light_and_the_ripples_cross_joined_edges() {
    use crate::maze::Wrap;
    let effects = EffectOptions::from_args(&[ArgEffect::Torch, ArgEffect::Ripple], 1.0);
    let side = 40;
    let reached = |wrap: Wrap, shape: UnitShape, cell: usize| -> std::collections::BTreeSet<usize> {
        let maze = crate::engine::wrapped_blank(shape, side, side, wrap, 1.0).unwrap();
        let mut canvas = Canvas::new(maze, &ColorScheme::default());
        canvas.view = Viewport::fit(canvas.size, vec2(600.0, 600.0));
        let mut light = light_at(&canvas, side);
        light.cell = canvas.node(cell / side, cell % side).unwrap();
        let mut lit = canvas.lit(&effects, light, vec2(600.0, 600.0));
        lit.pulses = vec![Pulse {
            at: canvas.centres[cell],
            age: 0.5,
        }];
        canvas.in_reach(&lit).into_iter().collect()
    };
    for shape in [UnitShape::Square, UnitShape::Hexagon] {
        // In a corner, and in the middle, moved by half the grid both ways.
        let (corner, middle) = (0, side / 2 * side + side / 2);
        let moved: std::collections::BTreeSet<usize> = reached(Wrap::Both, shape, middle)
            .into_iter()
            .map(|cell| (cell / side + side / 2) % side * side + (cell % side + side / 2) % side)
            .collect();
        assert_eq!(reached(Wrap::Both, shape, corner), moved, "{shape}: as far in a corner as in the middle");
        let flat = reached(Wrap::None, shape, corner);
        assert!(flat.len() * 3 < moved.len() && flat.is_subset(&moved), "{shape}: a flat grid ends at its edge");
        let tube = reached(Wrap::Horizontal, shape, corner);
        assert!(tube.contains(&(side - 1)) && !tube.contains(&((side - 1) * side)), "{shape}: a tube joins two edges");
    }
}

#[test]
fn a_ring_over_a_joined_edge_pushes_away_from_where_it_started() {
    let effects = EffectOptions::from_args(&[ArgEffect::Ripple], 1.0);
    let maze = crate::engine::wrapped_blank(UnitShape::Square, 20, 20, crate::maze::Wrap::Both, 1.0).unwrap();
    let mut canvas = Canvas::new(maze, &ColorScheme::default());
    canvas.view = Viewport::fit(canvas.size, vec2(600.0, 600.0));
    let light = light_at(&canvas, 20);
    let mut lit = canvas.lit(&effects, light, vec2(600.0, 600.0));
    let mut pushed = |from: usize, cell: usize| {
        let (at, centre) = (canvas.centres[from], canvas.centres[cell]);
        // Old enough for its ring to have come just to the cell.
        lit.pulses = vec![Pulse {
            at,
            age: lit.seam.distance(at, centre) * lit.scale / lit.sizes.speed,
        }];
        let mut point = [centre];
        lit.deform(centre, &mut point);
        (point[0].0 - centre.0, point[0].1 - centre.1)
    };
    let (over, inside) = (pushed(5 * 20, 5 * 20 + 18), pushed(5 * 20 + 10, 5 * 20 + 8));
    assert!(over.0 < 0.0, "left, over the left edge: {over:?}");
    assert!((over.0 - inside.0).abs() < 1e-3 && (over.1 - inside.1).abs() < 1e-3, "{over:?} {inside:?}");
    let met = pushed(5 * 20, 5 * 20 + 10);
    assert!(met.0.abs() < 1e-3, "halfway round, both sides cancel out: {met:?}");
}

#[test]
fn a_route_over_a_joined_edge_is_as_long_as_its_steps() {
    let maze = crate::engine::wrapped_blank(UnitShape::Square, 20, 20, crate::maze::Wrap::Both, 1.0).unwrap();
    let mut canvas = Canvas::new(maze, &ColorScheme::default());
    let mut length = |cols: [usize; 4]| {
        let route: Vec<Node> = cols.iter().map(|&col| canvas.node(3, col).unwrap()).collect();
        canvas.set_flow(&route);
        canvas.run.flow.last().unwrap().1
    };
    let (over, inside) = (length([18, 19, 0, 1]), length([5, 6, 7, 8]));
    assert!((over - inside).abs() < 1e-2, "{over} {inside}");
}

#[test]
fn a_new_maze_on_the_canvas_brings_its_own_joined_edges() {
    let blank = |wrap| crate::engine::wrapped_blank(UnitShape::Square, 12, 12, wrap, 1.0).unwrap();
    let mut canvas = Canvas::new(blank(crate::maze::Wrap::None), &ColorScheme::default());
    let far = canvas.seam.distance(canvas.centres[0], canvas.centres[11]);
    canvas.set_maze(blank(crate::maze::Wrap::Horizontal));
    assert!(canvas.seam.distance(canvas.centres[0], canvas.centres[11]) < far / 5.0);
}

/// How a canvas draws its walls, for the tests of what it keeps.
const LOOKS: [(&str, bool, bool); 3] = [("plain", false, false), ("thin", true, false), ("walls only", true, true)];

/// A maze with a wall at every third cell, `shift` cells along.
fn spotted(shift: usize) -> Maze {
    let mut maze = Maze::new(UnitShape::Square, 8, 8, OPEN);
    for (index, cell) in maze.data.iter_mut().flatten().enumerate() {
        if (index + shift).is_multiple_of(3) {
            *cell = BLOCK;
        }
    }
    maze
}

fn drawn_as(maze: Maze, (_, thin, walls_only): (&str, bool, bool)) -> Canvas {
    let mut canvas = Canvas::new(maze, &ColorScheme::default());
    canvas.set_walls_only(walls_only);
    canvas.set_thin(thin);
    canvas
}

/// What a canvas draws: the cells and the walls, each with its colours and triangles.
fn frame(canvas: &mut Canvas) -> [(Vec<epaint::Vertex>, Vec<u32>); 2] {
    let area = whole(Pos2::ZERO);
    let walls = canvas.walls_shape(area, 0.1, None).unwrap_or_default();
    let cells = canvas.mesh(area);
    // The walls are drawn from what is kept only once the cells are, so ask again.
    let kept = canvas.walls_shape(area, 0.1, None).unwrap_or_default();
    assert_eq!((&walls.vertices, &walls.indices), (&kept.vertices, &kept.indices));
    [&cells, &kept].map(|mesh| (mesh.vertices.clone(), mesh.indices.clone()))
}

#[test]
fn a_new_maze_with_the_same_walls_loses_the_old_marks_colours() {
    for look in LOOKS {
        let mut canvas = drawn_as(spotted(0), look);
        canvas.apply(&[(canvas.node(0, 1).unwrap(), Mark::Path)]);
        canvas.mesh(whole(Pos2::ZERO));
        frame(&mut canvas);
        canvas.set_maze(spotted(0));
        assert!(frame(&mut canvas) == frame(&mut drawn_as(spotted(0), look)), "{}", look.0);
    }
}

/// A canvas that has drawn nothing yet, in the same state as `canvas`.
fn anew(canvas: &Canvas, look: (&str, bool, bool)) -> Canvas {
    let mut new = drawn_as(canvas.maze.clone(), look);
    new.scheme = canvas.scheme.clone();
    new.dim = canvas.dim;
    new.marks.clone_from(&canvas.marks);
    new.refresh_walls(0..new.polygons.len());
    new.cache = MeshCache::default();
    new
}

#[test]
fn what_is_kept_draws_as_a_new_canvas_would_after_every_kind_of_change() {
    type Step = (&'static str, fn(&mut Canvas));
    let steps: [Step; 14] = [
        ("a mark", |c| c.apply(&visiting(c, &[(0, 1), (0, 3)]))),
        ("marks that open and close cells", |c| {
            let (wall, floor) = (c.node(0, 0).unwrap(), c.node(2, 0).unwrap());
            c.apply(&[(wall, Mark::Open), (floor, Mark::Block)]);
        }),
        ("a step back and forward", |c| {
            let changes = c.apply_recorded(&[(c.node(4, 4).unwrap(), Mark::Path)]);
            c.replay(&changes, true);
            c.replay(&changes, false);
        }),
        ("marks taken off", |c| c.unmark(&[c.node(0, 1).unwrap(), c.node(0, 0).unwrap()])),
        ("a cell closed", |c| c.set_cell((5, 5), BLOCK)),
        ("a cell opened", |c| c.set_cell((5, 5), OPEN)),
        ("a cell gone", |c| c.set_cell((3, 3), VOID)),
        ("a cell come", |c| c.set_cell((3, 3), OPEN)),
        ("terrain", |c| c.set_terrain((1, 0), Terrain::Mud)),
        ("dimming", |c| c.set_dim(0.4)),
        ("a theme", |c| c.set_scheme(&cli::light_example())),
        ("cleared marks", Canvas::reset_colors),
        ("a mark on the cleared maze", |c| c.apply(&visiting(c, &[(7, 7), (6, 1)]))),
        ("another maze", |c| c.set_maze(spotted(1))),
    ];
    for look in LOOKS {
        let mut canvas = drawn_as(spotted(0), look);
        frame(&mut canvas);
        for (name, step) in steps {
            step(&mut canvas);
            let new = frame(&mut anew(&canvas, look));
            assert!(frame(&mut canvas) == new, "{} after {name}", look.0);
        }
        // Drawn as each of the others, and back.
        for other in LOOKS.into_iter().chain([look]) {
            canvas.set_walls_only(other.2);
            canvas.set_thin(other.1);
            assert!(frame(&mut canvas) == frame(&mut anew(&canvas, other)), "{} drawn {}", look.0, other.0);
        }
    }
}

/// Checks the overlays kept against ones made afresh; how many stubs, stair marks and bridge sides there are.
fn assert_overlays_fresh(canvas: &mut Canvas) -> [usize; 3] {
    use crate::geometry::centres::{BRIDGE_INSET, bridge_sides, seam_stubs, stair_marks};
    let (maze, polygons) = (&canvas.maze, &canvas.polygons);
    let stubs = canvas.cache.stubs(maze, polygons).to_vec();
    assert_eq!(stubs, seam_stubs(maze, polygons));
    let stairs = canvas.cache.stairs(maze, polygons).to_vec();
    assert_eq!(stairs, stair_marks(maze, polygons));
    let bridges = canvas.cache.bridges(maze, polygons).to_vec();
    assert_eq!(bridges, bridge_sides(maze, polygons, BRIDGE_INSET));
    [stubs.len(), stairs.len(), bridges.len()]
}

#[test]
fn overlays_follow_the_cells_and_the_maze() {
    use crate::maze::{Wrap, weave::Axis};
    let scheme = ColorScheme::default();
    let torus = |cell| {
        let mut maze = crate::engine::wrapped_blank(UnitShape::Square, 8, 8, Wrap::Both, 1.0).unwrap();
        maze.data.iter_mut().flatten().for_each(|kind| *kind = cell);
        maze
    };
    let mut canvas = Canvas::new(torus(OPEN), &scheme);
    let [all, ..] = assert_overlays_fresh(&mut canvas);
    canvas.set_cell((0, 3), BLOCK);
    let [fewer, ..] = assert_overlays_fresh(&mut canvas);
    assert!(0 < fewer && fewer < all, "{fewer} of {all}");
    canvas.set_maze(torus(BLOCK));
    assert_eq!(assert_overlays_fresh(&mut canvas), [0; 3]);

    let mut woven = Maze::new(UnitShape::Square, 8, 8, OPEN);
    woven.set_crossing(woven.factory().at(4, 4).unwrap(), Some(Axis::Down));
    let mut canvas = Canvas::new(woven, &scheme);
    assert_eq!(assert_overlays_fresh(&mut canvas), [0, 0, 2]);
    canvas.set_cell((4, 4), BLOCK);
    assert_eq!(assert_overlays_fresh(&mut canvas), [0; 3]);

    let mut floors = crate::engine::stacked_blank(UnitShape::Square, 6, 6, Wrap::None, 2, 1.0).unwrap();
    floors
        .data
        .iter_mut()
        .flatten()
        .filter(|cell| **cell == BLOCK)
        .for_each(|cell| *cell = OPEN);
    crate::maze::floors::lay_stairs(&mut floors, &mut crate::maze::Random::new(3), 2, &[]);
    let (stair, _) = floors.live_stairs().next().unwrap();
    let mut canvas = Canvas::new(floors, &scheme);
    let [_, stairs, _] = assert_overlays_fresh(&mut canvas);
    canvas.set_cell((stair.row, stair.col), BLOCK);
    let [_, fewer, _] = assert_overlays_fresh(&mut canvas);
    assert!(fewer < stairs, "{fewer} of {stairs}");
}

/// The shapes painted for one frame, in order.
fn painted(canvas: &mut Canvas, options: &View) -> Vec<Shape> {
    let mut output = egui::Context::default().run_ui(egui::RawInput::default(), |ui| {
        canvas.with_cache(whole(Pos2::ZERO), |scene, cache| draw::paint(scene, cache, ui.painter(), options));
    });
    output.textures_delta.clear();
    output.shapes.into_iter().map(|clipped| clipped.shape).collect()
}

#[test]
fn a_frame_paints_its_layers_in_order_and_the_next_reuses_its_meshes() {
    let mut maze = crate::engine::wrapped_blank(UnitShape::Square, 8, 8, crate::maze::Wrap::Both, 1.0).unwrap();
    maze.data.iter_mut().flatten().for_each(|cell| *cell = OPEN);
    maze.data[4][4] = BLOCK;
    let mut canvas = Canvas::new(maze, &ColorScheme::default());
    canvas.set_thin(true);
    let options = View { perimeter: true, ..view() };
    let meshes = |shapes: &[Shape]| -> Vec<Arc<Mesh>> {
        shapes
            .iter()
            .filter_map(|shape| if let Shape::Mesh(mesh) = shape { Some(mesh.clone()) } else { None })
            .collect()
    };
    let first = painted(&mut canvas, &options);
    assert!(matches!(first[..2], [Shape::Rect(_), Shape::Mesh(_)]), "background, cells");
    assert!(matches!(first[2], Shape::LineSegment { .. }), "then the seam marks, for the snake to cross");
    assert!(matches!(first[first.len() - 2], Shape::Mesh(_)), "the walls");
    assert!(matches!(first.last(), Some(Shape::Rect(_))), "and the perimeter on top");
    let (cells, walls) =
        (canvas.mesh(whole(Pos2::ZERO)), canvas.walls_shape(whole(Pos2::ZERO), view().wall_width, None));
    let second = painted(&mut canvas, &options);
    for drawn in [meshes(&first), meshes(&second)] {
        assert!(Arc::ptr_eq(&drawn[0], &cells) && Arc::ptr_eq(&drawn[1], walls.as_ref().unwrap()));
    }
    let bare = View { seam_marks: false, ..view() };
    assert_eq!(painted(&mut canvas, &bare).len(), 3, "only what is asked for");
}

/// Short ways to ask a canvas's scene, for the tests that change the canvas between frames.
impl Canvas {
    fn at_origin(&self, size: Vec2) -> Scene<'_> {
        self.scene(Rect::from_min_size(Pos2::ZERO, size))
    }

    fn mesh(&mut self, area: Rect) -> Arc<Mesh> {
        self.with_cache(area, |scene, cache| scene.mesh(cache))
    }

    fn lit<'a>(&self, effects: &'a EffectOptions, light: Light, size: Vec2) -> Lit<'a> {
        self.at_origin(size).lit(effects, light, self.cache.world())
    }

    fn lit_mesh(&mut self, area: Rect, lit: &Lit) -> Arc<Mesh> {
        self.refresh_effects(lit.effects);
        self.with_cache(area, |scene, cache| scene.lit_mesh(cache, lit))
    }

    fn walls_shape(&mut self, area: Rect, width: f32, lit: Option<&Lit>) -> Option<Arc<Mesh>> {
        self.with_cache(area, |scene, cache| scene.walls(cache, width, lit))
    }

    fn build_walls(&self, area: Rect, width: f32, lit: Option<&Lit>) -> Mesh {
        self.scene(area).build_walls(width, lit, self.cache.world())
    }

    fn build_mesh(&self, place: impl Fn(Point) -> Pos2) -> Painted {
        self.at_origin(Vec2::ZERO).build_mesh(place)
    }

    fn in_reach(&self, lit: &Lit) -> Vec<usize> {
        self.at_origin(Vec2::ZERO).in_reach(lit, self.cache.world()).collect()
    }

    fn run_look(&self, index: usize, lit: &Lit) -> (Option<Color32>, f32, f32) {
        self.at_origin(Vec2::ZERO).run_look(index, lit)
    }

    fn fill_of(&self, index: usize) -> Color32 {
        self.at_origin(Vec2::ZERO).fill_of(index)
    }

    fn surface_fill(&self, index: usize) -> Color32 {
        self.at_origin(Vec2::ZERO).surface_fill(index)
    }

    fn to_screen(&self, origin: Pos2, point: Point) -> Pos2 {
        on_screen(self.view, origin, point)
    }
}

#[test]
fn cell_transitions_follow_the_motion_clock_and_retarget_without_a_jump() {
    let scheme = ColorScheme::default();
    let mut canvas = Canvas::new(Maze::new(UnitShape::Square, 1, 3, OPEN), &scheme);
    let node = canvas.node(0, 1).unwrap();
    let open = color(scheme.color_open);
    let path = color(scheme.color_path);
    let halfway = mix(open, path, 0.5);
    canvas.set_transitions(Some(effects::transition_seconds(100.0, 1.0)), Along::default(), false);
    canvas.apply(&[(node, Mark::Open)]);
    assert!(!canvas.transitioning(), "same colour");
    canvas.apply(&[(node, Mark::Traversed), (node, Mark::Path)]);
    assert_eq!(canvas.mark_of(node), Some(Mark::Path));
    assert_eq!(canvas.colours()[1], open);
    canvas.set_clocks(0.0, 0.075);
    assert_eq!(canvas.colours()[1], halfway);
    canvas.apply(&[(node, Mark::Traversed)]);
    assert_eq!(canvas.colours()[1], halfway);
    canvas.set_clocks(0.0, 0.23);
    assert_eq!(canvas.colours()[1], color(scheme.color_traversed));
    assert!(!canvas.transitioning());
    canvas.unmark(&[node]);
    assert!(canvas.transitioning());
    canvas.set_transitions(None, Along::default(), false);
    assert_eq!(canvas.colours()[1], open);
    assert!(!canvas.transitioning());
}

#[test]
fn cell_transitions_follow_speed_changes_without_restarting() {
    let duration = |speed| effects::transition_seconds(speed, 1.0);
    assert_eq!(duration(1.0), 0.4);
    assert_eq!(duration(100.0), 0.15);
    assert_eq!(duration(1600.0), 0.075);
    assert_eq!(duration(20_000.0), 0.05);

    let scheme = ColorScheme::default();
    let mut canvas = Canvas::new(Maze::new(UnitShape::Square, 1, 3, OPEN), &scheme);
    let node = canvas.node(0, 1).unwrap();
    canvas.set_transitions(Some(duration(100.0)), Along::default(), false);
    canvas.apply(&[(node, Mark::Path)]);
    canvas.set_clock(0.075);
    let halfway = canvas.colours()[1];
    canvas.set_transitions(Some(duration(1600.0)), Along::default(), false);
    assert_eq!(canvas.colours()[1], halfway);
    canvas.set_clock(0.113);
    assert_eq!(canvas.colours()[1], color(scheme.color_path));
    assert!(!canvas.transitioning());

    canvas.unmark(&[node]);
    canvas.set_clock(0.15);
    let before = canvas.colours()[1];
    canvas.set_transitions(Some(duration(1.0)), Along::default(), false);
    assert_eq!(canvas.colours()[1], before);
    canvas.set_clock(0.25);
    assert!(canvas.transitioning());
    canvas.set_clock(0.36);
    assert_eq!(canvas.colours()[1], color(scheme.color_open));
    assert!(!canvas.transitioning());
}

#[test]
fn cell_transitions_refresh_cached_terrain_and_walls_on_step_and_back() {
    let scheme = ColorScheme::default();
    for (thin, walls, strength) in [(false, false, 1.0), (true, false, 0.5), (true, true, 2.0)] {
        let mut canvas = Canvas::new(Maze::new(UnitShape::Square, 3, 3, OPEN), &scheme);
        canvas.set_terrain((1, 1), Terrain::Mud);
        canvas.set_thin(thin);
        canvas.set_walls_only(walls);
        let node = canvas.node(1, 1).unwrap();
        canvas.mesh(whole(Pos2::ZERO));
        canvas.set_transitions(Some(effects::transition_seconds(100.0, strength)), Along::default(), false);
        let changes = canvas.apply_recorded(&[(node, Mark::Path)]);
        let mud = color(scheme.color_mud);
        let path = canvas.scene(Rect::ZERO).own_fill(4);
        let duration = 0.15 * strength;
        assert_eq!(canvas.colours()[4], mud);
        canvas.set_clock(duration / 2.0);
        assert_eq!(canvas.colours()[4], mix(mud, path, 0.5));
        assert_fresh(&mut canvas, Pos2::ZERO, "mid-transition");
        canvas.set_clock(duration);
        assert_eq!(canvas.colours()[4], path);
        assert!(!canvas.transitioning());
        canvas.replay(&changes, true);
        assert_eq!(canvas.colours()[4], path);
        canvas.set_clock(duration * 2.0);
        assert_eq!(canvas.colours()[4], mud);
        assert_fresh(&mut canvas, Pos2::ZERO, "back");
        canvas.replay(&changes, false);
        assert!(canvas.transitioning());
        canvas.set_scheme(&scheme);
        assert!(!canvas.transitioning());
        assert_eq!(canvas.colours()[4], path);
        canvas.replay(&changes, true);
        canvas.reset_colors();
        assert!(!canvas.transitioning());
        assert_fresh(&mut canvas, Pos2::ZERO, "reset");
    }
}

#[test]
#[ignore = "a measurement, not a check"]
fn cell_transition_frame_cost() {
    for seconds in [None, Some(effects::transition_seconds(20_000.0, 1.0))] {
        let mut canvas = Canvas::new(Maze::new(UnitShape::Square, 200, 200, OPEN), &ColorScheme::default());
        canvas.set_transitions(seconds, Along::default(), false);
        let area = whole(Pos2::ZERO);
        canvas.mesh(area);
        let batches = [Mark::Path, Mark::Traversed].map(|mark| {
            (0..1_000)
                .map(|i| (canvas.node(i / 200, i % 200).unwrap(), mark))
                .collect::<Vec<_>>()
        });
        let mut started = std::time::Instant::now();
        for i in 0..110 {
            if i == 10 {
                started = std::time::Instant::now();
            }
            canvas.set_clock(i as f32 / 60.0);
            canvas.apply(&batches[i % 2]);
            canvas.mesh(area);
        }
        println!("{seconds:?}, 1000 changes in 40000 cells: {:.3} ms/frame", started.elapsed().as_secs_f64() * 10.);
        assert_eq!(canvas.run.changing_cells().count(), if seconds.is_some() { 1000 } else { 0 });
    }
}

#[test]
fn cell_transitions_blend_the_mark_tints_without_a_flash() {
    use ArgEffect::{Backtrack, Beacon, Frontier, Reveal, Torch, Trail};
    for names in [
        &[Reveal][..],
        &[Trail],
        &[Backtrack],
        &[Torch, Reveal, Frontier, Beacon],
        &[Reveal, Trail, Backtrack],
    ] {
        let (mut canvas, light) = along_canvas();
        let effects = EffectOptions::from_args(names, 1.0);
        canvas.set_transitions(Some(0.15), effects.along(), false);
        let node = canvas.node(0, 1).unwrap();
        canvas.note_ends(&[(canvas.node(0, 0).unwrap(), Pin::Start)], 0.0);
        let draw = |canvas: &mut Canvas, time| {
            canvas.set_clock(time);
            let lit = canvas.lit(&effects, Light { time, motion: time, ..light }, vec2(600.0, 600.0));
            let mesh = canvas.lit_mesh(whole(Pos2::ZERO), &lit);
            let vertex = canvas.cache.world().unwrap().cells[1].0;
            mesh.vertices[vertex as usize].color
        };
        let initial = draw(&mut canvas, 0.0);
        canvas.apply(&[(node, Mark::Visiting(Rank::MAX))]);
        assert_eq!(draw(&mut canvas, 0.0), initial, "{names:?} at first visit");
        let halfway = draw(&mut canvas, 0.075);
        assert_ne!(halfway, initial, "{names:?} outside the torch");
        canvas.apply(&[(node, Mark::Traversed)]);
        assert_eq!(draw(&mut canvas, 0.075), halfway, "{names:?} during backtracking");
        let end = draw(&mut canvas, 0.24);
        canvas.set_transitions(None, effects.along(), false);
        assert_eq!(draw(&mut canvas, 0.24), end, "{names:?} at rest");
    }
}

#[test]
fn cell_transitions_preserve_geometry_and_settle_to_the_same_lit_mesh() {
    use ArgEffect::{Backtrack, Beacon, Flow, Frontier, Pop, Reveal, Ripple, Torch, Trail};
    let effects =
        EffectOptions::from_args(&[Torch, Ripple, Trail, Pop, Reveal, Flow, Frontier, Backtrack, Beacon], 1.0);
    let draw = |seconds| {
        let (mut canvas, light) = along_canvas();
        canvas.set_transitions(seconds, effects.along(), false);
        let route: Vec<_> = (0..20).map(|col| canvas.node(0, col).unwrap()).collect();
        canvas.note_ends(&[(route[0], Pin::Start), (route[19], Pin::Goal)], 0.0);
        canvas.set_flow(&route);
        canvas.advance_flow(0.25, 10.0);
        canvas.apply(&[(route[1], Mark::Visiting(Rank::MAX)), (route[2], Mark::Traversed)]);
        [0.075, 0.16].map(|time| {
            canvas.set_clock(time);
            let lit = canvas.lit(&effects, Light { time, motion: time, ..light }, vec2(600.0, 600.0));
            canvas.lit_mesh(whole(Pos2::ZERO), &lit)
        })
    };
    let [middle, end] = draw(Some(0.15));
    let [instant, expected] = draw(None);
    assert_eq!(middle.indices, instant.indices);
    assert!(middle.vertices.iter().zip(&instant.vertices).all(|(a, b)| a.pos == b.pos));
    assert_ne!(middle.vertices, instant.vertices);
    assert_eq!(end.vertices, expected.vertices);
}

/// A maze on rooms, its first link ready to change.
fn living(side: usize) -> (Canvas, Living, crate::maze::Random) {
    let mut maze = Maze::new(UnitShape::Square, side, side, BLOCK);
    let source = maze.factory().at(0, 0).unwrap();
    let mut random = crate::maze::Random::new(3);
    crate::maze::generator::wilson(&mut maze, &mut random, &[source]).run();
    let links = Living::of(&maze, source).unwrap();
    (Canvas::new(maze, &ColorScheme::default()), links, random)
}

#[test]
fn a_changing_copy_is_drawn_as_a_fresh_build_would_be_and_so_is_the_maze_after_it() {
    for thin in [false, true] {
        let (mut canvas, mut links, mut random) = living(11);
        canvas.set_thin(thin);
        let origin = Pos2::new(3.0, 4.0);
        assert_fresh(&mut canvas, origin, "the first build");
        let own = canvas.maze().data.clone();
        for _ in 0..40 {
            let changes: Vec<_> = (0..5).filter_map(|_| links.shift(&mut random, &[])).collect();
            canvas.change_copy(&changes);
            assert_fresh(&mut canvas, origin, "changes");
        }
        assert!(canvas.is_lent() && canvas.shown_maze().data != own);
        assert_eq!(canvas.maze().data, own);
        let change = std::iter::repeat_with(|| links.shift(&mut random, &[]))
            .flatten()
            .next()
            .unwrap();
        let before = canvas.shown_maze().data.clone();
        canvas.change_copy(&[change]);
        canvas.turn_copy(&[change.opened, change.closed].into());
        assert_eq!(canvas.shown_maze().data, before);
        assert_fresh(&mut canvas, origin, "a change undone");
        canvas.change_copy(&[change]);
        canvas.take_back();
        assert!(!canvas.is_lent());
        assert_eq!(canvas.shown_maze().data, own);
        assert_fresh(&mut canvas, origin, "taking it back");

        // A cell drawn by hand goes on the user's maze.
        canvas.change_copy(&links.shift(&mut random, &[]).into_iter().collect::<Vec<_>>());
        canvas.set_cell((0, 0), BLOCK);
        assert!(!canvas.is_lent());
        assert_eq!(canvas.maze().data[0][0], BLOCK);
        assert_eq!(canvas.maze().data[1], own[1]);
        assert_fresh(&mut canvas, origin, "a cell drawn by hand");
    }
}

#[test]
fn beacons_halo_follows_the_cells_that_open_and_close() {
    let (mut canvas, mut links, mut random) = living(11);
    let pins = [(canvas.node(4, 4).unwrap(), Pin::Start), (canvas.node(6, 6).unwrap(), Pin::Goal)];
    // As a frame does, and as if nothing had been worked out before.
    let halo = |canvas: &mut Canvas| {
        canvas.note_ends(&pins, 0.0);
        let shown = canvas.halo.shown.clone();
        canvas.refresh_halo(canvas.halo.ends.clone());
        assert_eq!(shown, canvas.halo.shown);
        shown
    };
    let first = halo(&mut canvas);
    let mut moved = false;
    for _ in 0..500 {
        canvas.change_copy(&links.shift(&mut random, &[]).into_iter().collect::<Vec<_>>());
        moved |= halo(&mut canvas) != first;
    }
    assert!(moved, "passages beside the ends changed");
    canvas.take_back();
    assert_eq!(halo(&mut canvas), first);

    // A wall drawn by hand beside the start.
    let beside = [(3, 4), (5, 4), (4, 3), (4, 5)]
        .into_iter()
        .find(|&(row, col)| canvas.maze().data[row][col] == OPEN);
    canvas.set_cell(beside.unwrap(), BLOCK);
    assert_ne!(halo(&mut canvas), first);
}

/// Run with `cargo test --release changing_frame_cost -- --ignored --nocapture`.
#[test]
#[ignore = "a measurement"]
fn changing_frame_cost() {
    for thin in [false, true] {
        let (mut canvas, mut links, mut random) = living(200);
        canvas.set_thin(thin);
        let area = whole(Pos2::ZERO);
        canvas.mesh(area);
        let started = std::time::Instant::now();
        for _ in 0..100 {
            let change = std::iter::repeat_with(|| links.shift(&mut random, &[])).flatten().next();
            canvas.change_copy(&change.into_iter().collect::<Vec<_>>());
            canvas.mesh(area);
            canvas.walls_shape(area, view().wall_width, None);
        }
        println!("200x200 one change, thin {thin}: {:.2} ms a frame", started.elapsed().as_secs_f64() * 10.0);
    }
}

/// A snake drawn standing or on its way, without a window.
fn snake_parts(body: &[(usize, usize)], before: &[(usize, usize)], detail: Detail) -> snake::Parts {
    let mut canvas = Canvas::new(crate::engine::blank_maze(UnitShape::Square, 9, 9, 1.0), &ColorScheme::default());
    canvas.view = Viewport::fit(canvas.size, Vec2::splat(400.0));
    canvas.detail = Some(detail);
    let nodes = |cells: &[(usize, usize)]| {
        let node = |&(row, col): &(usize, usize)| canvas.node(row, col).unwrap();
        cells.iter().map(node).collect()
    };
    let glide = Glide {
        body: nodes(body),
        before: nodes(before),
        along: 1.0,
        look: None,
    };
    canvas
        .scene(Rect::from_min_size(Pos2::ZERO, Vec2::splat(400.0)))
        .glide_parts(&glide)
}

#[test]
fn a_snake_looks_only_where_it_is_known_to_look() {
    let eyes = |body: &[(usize, usize)], before: &[(usize, usize)]| {
        let parts = snake_parts(body, before, Detail::Full);
        parts.iter().filter(|(part, _)| *part == Part::Eyes).count()
    };
    assert_eq!(eyes(&[(4, 4), (4, 3)], &[(4, 3), (4, 2)]), 2, "moving");
    assert_eq!(eyes(&[(4, 4), (4, 3)], &[]), 2, "standing, away from its neck");
    assert_eq!(eyes(&[(4, 0), (4, 8), (4, 7)], &[(4, 8), (4, 7), (4, 6)]), 2, "as before it crossed the edge");
    assert_eq!(eyes(&[(4, 0), (4, 8)], &[]), 1, "a jump tells no way");
    assert_eq!(eyes(&[(4, 4)], &[]), 1, "a head alone");
    assert_eq!(eyes(&[(4, 4), (4, 4)], &[]), 1, "curled up");
}

#[test]
fn a_snake_leaves_a_gap_where_it_jumps_and_ends_in_the_tail_colour() {
    let triangles = |body: &[(usize, usize)]| {
        let parts = snake_parts(body, &[], Detail::Full);
        let mesh = |shape: &Shape| match shape {
            Shape::Mesh(mesh) => mesh.indices.len() / 3,
            _ => 0,
        };
        parts.iter().map(|(_, shape)| mesh(shape)).max().unwrap()
    };
    assert_eq!((triangles(&[(4, 1), (4, 0), (4, 8)]), triangles(&[(4, 2), (4, 1), (4, 0)])), (6, 12));

    let tail = color(ColorScheme::default().color_snake_tail);
    for body in [&[(4, 4), (4, 3)][..], &[(4, 4), (4, 3), (4, 2), (4, 1)]] {
        let parts = snake_parts(body, &[], Detail::Full);
        let tips = parts.iter().filter_map(|(part, shape)| match shape {
            Shape::Circle(circle) if *part == Part::Body && circle.fill == tail => Some(circle.center),
            _ => None,
        });
        // A body of one part is all tail, from under the head on.
        assert_eq!(tips.count(), if body.len() == 2 { 2 } else { 1 }, "{body:?}");
    }
}

#[test]
fn the_body_fades_in_even_steps_in_every_theme() {
    let hex = crate::gui::look::packed;
    assert_eq!([1.0, 2.0, 3.0].map(|at| body_level(at, 4)), [0, 128, 255]);
    assert_eq!((body_level(1.0, 2), body_level(0.5, 4)), (255, 0));
    for (name, scheme) in crate::gui::themes::all() {
        let shades: Vec<u32> = (0..=16)
            .map(|step| hex(body_shade(scheme, u8::try_from(step * 255 / 16).unwrap())))
            .collect();
        let steps: Vec<f64> = shades.windows(2).map(|pair| apart(pair[0], pair[1])).collect();
        let mean = steps.iter().sum::<f64>() / 16.0;
        // Rounding to the screen's 256 levels is all that may make a step longer.
        assert!(steps.iter().all(|step| *step <= 1.3 * mean + 0.006), "{name}: {steps:?}");
        assert_eq!((shades[0], shades[16]), (scheme.color_snake_body, scheme.color_snake_tail), "{name}");
    }
}
