use super::*;
use crate::engine::{DEFAULT_WEIGHT, GeneratorKind, HeatKind, SolverKind};
use crate::file::load_maze_from_file;
use crate::maze::BLOCK;
use crate::maze::node::WeightDirection;

const SOLVE: SolveOptions = SolveOptions {
    solver: SolverKind::Bfs,
    heuristic: crate::maze::heuristics::Heuristic::Manhattan,
    weight: DEFAULT_WEIGHT,
    all_paths: false,
    max_paths: 10,
    heatmap: None,
    show_landmarks: false,
};

fn generate_options() -> GenerateOptions {
    GenerateOptions {
        generator: GeneratorKind::Dfs,
        heuristic: crate::maze::heuristics::Heuristic::Manhattan,
        jumble_factor: 0,
        weight_direction: WeightDirection::Forward,
        max_extra_cycles: 0,
        braid: 0,
        sparse: 0,
        weave: 0,
        stairs: 1,
        terrain: 0,
        mix: 50,
        seed: 5,
        routes: Default::default(),
    }
}

fn draft() -> Session {
    let mut session = Session::blank(UnitShape::Square, 9, 9, &ColorScheme::default());
    session.pick_for_generation((4, 4), false);
    assert_eq!(session.selection.sources.len(), 1);
    session
}

fn open_cells(maze: &Maze) -> Vec<(usize, usize)> {
    (0..maze.rows())
        .flat_map(|r| (0..maze.cols()).map(move |c| (r, c)))
        .filter(|&(r, c)| maze.data[r][c] == OPEN)
        .collect()
}

/// Runs frames until nothing more will happen.
fn finish(session: &mut Session) {
    while session.is_busy() {
        session.tick(64.0, SOLVE);
        std::thread::yield_now();
    }
}

/// Run with `cargo test --release -- --ignored --nocapture animated_solve_cost`.
#[test]
#[ignore = "a measurement, not a check"]
fn animated_solve_cost() {
    let mut session = Session::blank(UnitShape::Square, 201, 201, &ColorScheme::default());
    session.pick_for_generation((100, 100), false);
    session.generate(generate_options(), None);
    for solver in [SolverKind::Dfs, SolverKind::Bfs] {
        let options = SolveOptions { solver, ..SOLVE };
        session.animate_solve(options);
        let started = Instant::now();
        while session.is_busy() {
            session.tick(1_000_000.0, options);
        }
        let ms = started.elapsed().as_secs_f64() * 1000.0;
        println!("{solver} watched on 201x201: {} steps in {ms:.0} ms", session.view.steps);
    }
}

#[test]
fn loops_the_maze_has_no_room_for_are_reported_both_ways() {
    let options = GenerateOptions {
        max_extra_cycles: 10_000,
        ..generate_options()
    };
    let mut session = draft();
    session.generate(options, None);
    let message = session.message.clone().unwrap_or_default();
    assert!(message.starts_with("Added ") && message.contains("of 10000 extra loops"), "{message}");

    let mut session = draft();
    session.animate_generate(options, None);
    finish(&mut session);
    assert_eq!(session.message.as_deref(), Some(message.as_str()));
}

#[test]
fn generate_then_solve_and_save() {
    let mut session = draft();
    session.pick_for_solving((4, 4), false, SOLVE);
    session.generate(generate_options(), None);
    assert!(!session.draft && session.unsaved);

    let open = open_cells(&session.canvas.maze);
    session.clear_selection();
    session.pick_for_solving(open[0], false, SOLVE);
    assert_eq!(session.path_len(), 0);
    session.pick_for_solving(*open.last().unwrap(), true, SOLVE);
    assert!(session.path_len() > 1);

    session.animate_solve(SOLVE);
    assert!(session.is_running());
    finish(&mut session);
    assert!(session.view.steps > 0);
    assert!(session.message.as_deref().unwrap().starts_with("Path of"));

    let path = std::env::temp_dir().join(format!("amazeing-session-{}.maze", std::process::id()));
    session.save(&path).unwrap();
    assert!(!session.unsaved);
    assert_eq!(load_maze_from_file(&path).unwrap().data, session.canvas.maze.data);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn instant_and_animated_generation_agree_for_a_seed() {
    let mut instant = draft();
    instant.generate(generate_options(), None);
    let mut animated = draft();
    animated.animate_generate(generate_options(), None);
    finish(&mut animated);
    assert_eq!(instant.canvas.maze.data, animated.canvas.maze.data);
}

#[test]
fn a_paused_run_steps_back_and_forward_over_what_it_showed() {
    for solving in [false, true] {
        let mut session = draft();
        if solving {
            session.pick_for_solving((4, 4), false, SOLVE);
            session.generate(generate_options(), None);
            let open = open_cells(&session.canvas.maze);
            session.clear_selection();
            session.pick_for_solving(open[0], false, SOLVE);
            session.pick_for_solving(*open.last().unwrap(), true, SOLVE);
            session.animate_solve(SOLVE);
        } else {
            session.animate_generate(generate_options(), None);
        }
        session.toggle_pause();
        assert!(!session.can_step_back());
        let mut shown = vec![session.canvas.marks().to_vec()];
        for _ in 0..4 {
            session.step();
            settle(&mut session);
            shown.push(session.canvas.marks().to_vec());
        }
        for taken in (0..4).rev() {
            session.step_back();
            assert_eq!(session.view.steps, taken);
            assert_eq!(session.canvas.marks(), shown[taken], "solving {solving} step {taken}");
        }
        assert!(!session.can_step_back());
        // Two of the old steps again, then on past them.
        for (taken, marks) in shown.iter().enumerate().skip(1) {
            session.step();
            settle(&mut session);
            assert_eq!((session.view.steps, session.canvas.marks()), (taken, marks.as_slice()));
        }
        session.step();
        settle(&mut session);
        assert_eq!(session.view.steps, 5);
        session.stop();
        assert!(!session.can_step_back());
    }
}

/// Waits for owed steps to be taken.
fn settle(session: &mut Session) {
    while session.is_busy() {
        session.tick(0.0, SOLVE);
        std::thread::yield_now();
    }
}

#[test]
fn a_paused_run_advances_one_step_at_a_time() {
    let mut session = draft();
    session.step();
    session.animate_generate(generate_options(), None);
    session.toggle_pause();
    assert!(!session.is_busy());
    for expected in 1..=3 {
        session.step();
        settle(&mut session);
        assert_eq!(session.view.steps, expected);
        assert!(session.is_paused());
    }
    while session.is_running() {
        session.step();
        settle(&mut session);
    }
    assert!(!session.draft);
}

#[test]
fn solving_reports_statistics_and_draws_a_heatmap() {
    let maze = Maze::new(UnitShape::Square, 3, 4, OPEN);
    let mut session = Session::open(PathBuf::from("x.maze"), maze, &ColorScheme::default());
    assert_eq!(session.maze_stats().unwrap().open, 12);
    let options = SolveOptions {
        heatmap: Some(HeatKind::Distance),
        ..SOLVE
    };
    session.pick_for_solving((0, 0), false, options);
    session.pick_for_solving((0, 3), true, options);
    let report = session.view.report.as_ref().unwrap();
    assert_eq!((report.path.len(), report.shortest), (4, 4));
    assert_eq!(session.view.heat.len(), 12);

    session.animate_solve(options);
    assert!(session.view.report.is_none() && session.view.heat.is_empty());
    while session.is_busy() {
        session.tick(64.0, options);
        std::thread::yield_now();
    }
    assert!(session.view.report.is_some() && !session.view.heat.is_empty());

    session.paint((2, 2), BLOCK, Terrain::Plain);
    assert!(session.view.report.is_none() && session.view.heat.is_empty());
    assert_eq!(session.maze_stats().unwrap().open, 11);
}

#[test]
fn a_blank_grid_can_be_drawn_by_hand() {
    let mut session = Session::blank(UnitShape::Square, 5, 5, &ColorScheme::default());
    session.paint((2, 2), OPEN, Terrain::Plain);
    assert!(!session.can_undo(), "a draft is not painted");
    session.draw_by_hand();
    session.paint((2, 2), OPEN, Terrain::Plain);
    assert_eq!(session.canvas.maze.data[2][2], OPEN);
    assert!(session.unsaved && session.can_undo());
}

#[test]
fn a_mask_shapes_the_blank_grid() {
    let black = image::RgbaImage::from_pixel(2, 2, image::Rgba([0, 0, 0, 255]));
    let session = Session::masked(UnitShape::Square, 5, 5, &black, &ColorScheme::default()).unwrap();
    assert!(session.draft && session.message.is_none());
    let white = image::RgbaImage::from_pixel(2, 2, image::Rgba([255, 255, 255, 255]));
    assert!(Session::masked(UnitShape::Square, 5, 5, &white, &ColorScheme::default()).is_err());
}

#[test]
fn terrain_is_painted_removed_and_undone() {
    let maze = Maze::new(UnitShape::Square, 1, 3, OPEN);
    let mut session = Session::open(PathBuf::from("x.maze"), maze, &ColorScheme::default());
    session.paint((0, 1), OPEN, Terrain::Mud);
    session.end_stroke();
    assert!(session.unsaved && session.canvas.maze.terrain(0, 1) == Terrain::Mud);
    session.paint((0, 1), BLOCK, Terrain::Water);
    session.end_stroke();
    assert!(!session.canvas.maze.has_terrain());
    session.undo();
    assert_eq!(session.canvas.maze.terrain(0, 1), Terrain::Mud);
    session.undo();
    assert!(!session.canvas.maze.has_terrain());
}

#[test]
fn painting_edits_cells_and_undoes_by_stroke() {
    let mut maze = Maze::new(UnitShape::Square, 2, 3, OPEN);
    maze.data[0][0] = VOID;
    let mut session = Session::open(PathBuf::from("x.maze"), maze.clone(), &ColorScheme::default());
    session.paint((0, 0), OPEN, Terrain::Plain);
    session.paint((0, 1), OPEN, Terrain::Plain);
    assert!(!session.unsaved && !session.can_undo());

    session.paint((0, 1), BLOCK, Terrain::Plain);
    session.paint((0, 2), BLOCK, Terrain::Plain);
    session.end_stroke();
    session.paint((1, 0), BLOCK, Terrain::Plain);
    session.end_stroke();
    assert_eq!(session.canvas.maze.data, [[VOID, BLOCK, BLOCK], [BLOCK, OPEN, OPEN]]);
    assert!(session.unsaved);

    session.undo();
    assert_eq!(session.canvas.maze.data, [[VOID, BLOCK, BLOCK], [OPEN, OPEN, OPEN]]);
    session.undo();
    assert_eq!(session.canvas.maze.data, maze.data);
    assert!(!session.can_undo());
}

#[test]
fn animated_generation_can_pause_stop_and_finish() {
    let mut session = draft();
    let blank = session.canvas.maze.data.clone();
    session.animate_generate(generate_options(), None);
    session.toggle_pause();
    session.tick(1000.0, SOLVE);
    assert!(session.is_paused() && session.view.steps == 0 && !session.is_busy());

    session.stop();
    assert!(!session.is_running() && session.draft);
    assert_eq!(session.canvas.maze.data, blank);

    session.animate_generate(generate_options(), None);
    session.tick(0.5, SOLVE);
    assert_eq!(session.view.steps, 0, "half a step is carried over");
    finish(&mut session);
    assert!(!session.draft && session.unsaved && session.view.steps > 0);
    assert!(session.canvas.maze.data.iter().flatten().any(|&cell| cell == OPEN));
    assert!(session.canvas.maze.data.iter().flatten().any(|&cell| cell == BLOCK));
}
