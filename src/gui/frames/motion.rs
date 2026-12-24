//! Effects that move: flow, light, pulses and paused runs.

use super::*;

#[test]
fn flow_floods_a_watched_build_from_its_start_while_the_light_is_on() {
    for flow in [true, false] {
        let mut window = Window_::new();
        let mut app = app();
        app.style.effects.along.flow = flow;
        app.style.effects.torch = !flow;
        (app.forms.create.rows, app.forms.create.cols) = (9, 9);
        app.new_grid();
        app.pick_end((0, 0), false);
        app.forms.speed = 100_000.0;
        app.generate_maze(true);
        for _ in 0..200 {
            if !app.session().is_running() {
                break;
            }
            window.settle(&mut app, 1);
        }
        let session = app.session();
        assert!(!session.is_running());
        assert!(session.canvas.is_flooding());
        if flow {
            let (effects, light) = app.lighting();
            assert!(light.is_some() && effects.along().flow, "the light stays on while it floods");
        }
        window.settle(&mut app, 150);
        assert!(!app.session().canvas.is_flooding(), "the flood ends with the settle");
        assert!(app.lighting().1.is_none(), "and the light goes out");
    }
}

#[test]
fn a_watched_generation_ends_without_a_band_and_then_the_light_goes_out() {
    let mut window = Window_::new();
    let mut app = app();
    app.style.effects.ripple = true;
    (app.forms.create.rows, app.forms.create.cols) = (9, 9);
    app.new_grid();
    app.pick_end((0, 0), false);
    app.forms.speed = 100_000.0;
    app.generate_maze(true);
    for _ in 0..200 {
        if !app.session().is_running() {
            break;
        }
        window.settle(&mut app, 1);
    }
    assert!(!app.session().is_running());
    assert_eq!(app.session().view.finale, None, "no band crosses a new maze");
    window.settle(&mut app, 150);
    assert!(app.lighting().1.is_none(), "the light goes out once the effects have faded");
}

#[test]
fn each_race_lane_has_its_own_light_which_holds_its_cell_while_paused_as_motion_goes_on() {
    let mut window = Window_::new();
    let mut app = solved(UnitShape::Square);
    app.style.effects.torch = true;
    app.style.effects.along.trail = true;
    go(&mut app, Tab::Solve);
    app.forms.speed = 20.0;
    app.forms.compare = vec![SolverKind::Bfs.into(), SolverKind::Dfs.into()];
    app.start_race();
    window.settle(&mut app, 8);
    let race = app.race.as_ref().unwrap();
    assert!(race.is_running() && !race.instant);
    assert!(
        race.lanes
            .iter()
            .all(|lane| lane.fade.fading().is_some() && lane.fade.level > 0.0)
    );
    app.race.as_mut().unwrap().paused = true;
    window.settle(&mut app, 1);
    let cells =
        |app: &App| -> Vec<_> { app.race.as_ref().unwrap().lanes.iter().map(|lane| lane.fade.fading()).collect() };
    let (time, motion, before) = (app.run_time, app.motion_time, cells(&app));
    window.settle(&mut app, 4);
    assert_eq!(app.run_time, time, "the run's clock stands still");
    assert!(app.motion_time > motion, "the motion clock goes on");
    assert_eq!(cells(&app), before, "each light stays on its lane's paused cell");
}

#[test]
fn a_paused_solve_keeps_its_newest_cell_pulsing_for_a_while_then_settles() {
    let mut window = Window_::new();
    let mut app = solved(UnitShape::Square);
    go(&mut app, Tab::Solve);
    (app.style.effects.torch, app.style.effects.ripple, app.style.effects.along.pop) = (true, true, true);
    app.forms.speed = 20.0;
    app.watch_solve();
    window.settle(&mut app, 8);
    app.session_mut().toggle_pause();
    window.settle(&mut app, 2);
    let (effects, light) = app.lighting();
    assert!(app.paused_at.is_some() && app.moving(&effects), "the paused head pulses");
    assert!(light.is_some_and(|light| light.breath <= 1.0));
    // Long after pausing, once the last ripple has run, everything settles.
    let ring = crate::gui::effects::PULSE_SECONDS + 0.1;
    app.paused_at = Some(app.motion_time - lighting::PAUSED_PULSE_SECONDS - ring);
    app.motion_time += ring;
    window.settle(&mut app, 1);
    let (effects, light) = app.lighting();
    assert!(!app.moving(&effects), "nothing moves any more");
    assert_eq!(light.map(|light| light.breath), Some(1.0), "the torch is steady");
    app.session_mut().toggle_pause();
    window.settle(&mut app, 1);
    assert!(app.paused_at.is_none(), "playing again forgets the pause");
}

#[test]
fn a_paused_solve_holds_its_trail_and_draws_frames_only_while_something_moves() {
    let mut window = Window_::new();
    let mut app = solved(UnitShape::Square);
    go(&mut app, Tab::Solve);
    app.style.effects.along.trail = true;
    app.forms.speed = 20.0;
    app.watch_solve();
    window.settle(&mut app, 8);
    app.session_mut().toggle_pause();
    window.settle(&mut app, 1);
    let (time, motion) = (app.run_time, app.motion_time);
    window.settle(&mut app, 6);
    assert_eq!(app.run_time, time, "the trail's clock holds");
    assert!(app.motion_time > motion);
    let (effects, _) = app.lighting();
    assert!(!app.moving(&effects), "a trail alone has nothing to move while paused");
    app.style.effects.along.beacon = true;
    let (effects, _) = app.lighting();
    assert!(app.moving(&effects), "the beacon breathes on");
    app.style.effects.calm = true;
    let (effects, _) = app.lighting();
    assert!(!app.moving(&effects), "and holds still under Calm");
}

#[test]
fn cell_transitions_finish_while_paused_and_in_each_race_lane() {
    let mut window = Window_::new();
    let mut app = solved(UnitShape::Square);
    go(&mut app, Tab::Solve);
    app.style.effects.along.transitions = true;
    app.forms.speed = 20.0;
    app.watch_solve();
    window.settle(&mut app, 8);
    app.session_mut().toggle_pause();
    assert!(app.session().canvas.transitioning());
    let steps = app.session().view.steps;
    window.settle(&mut app, 12);
    assert_eq!(app.session().view.steps, steps);
    assert!(!app.session().canvas.transitioning());
    assert!(!app.moving(&app.lighting().0));
    app.session_mut().step_back();
    assert!(app.session().canvas.transitioning());
    app.set_effect_mode(EffectMode::None);
    window.settle(&mut app, 1);
    assert!(!app.session().canvas.transitioning());
    app.session_mut().stop();
    app.style.effects.along.transitions = true;
    app.forms.compare = vec![SolverKind::Bfs.into(), SolverKind::Dfs.into()];
    app.start_race();
    window.settle(&mut app, 8);
    assert!(app.race.as_ref().unwrap().lanes.iter().all(|lane| lane.canvas.transitioning()));
    app.race.as_mut().unwrap().paused = true;
    window.settle(&mut app, 12);
    assert!(app.race.as_ref().unwrap().lanes.iter().all(|lane| !lane.canvas.transitioning()));
}

#[test]
fn cell_transitions_preserve_the_hexagon_build_and_solution() {
    let run = |enabled| {
        let mut app = app();
        let mut window = Window_::new();
        app.set_theme("high-contrast");
        app.style.effects.torch = true;
        app.style.effects.along.transitions = enabled;
        app.style.effects.along.reveal = true;
        app.style.effects.along.beacon = true;
        app.style.effects.along.frontier = true;
        let form = &mut app.forms.create;
        (form.shape, form.rows, form.cols) = (UnitShape::Hexagon, 17, 95);
        (form.generator, form.seed, form.keep_seed) = (GeneratorKind::Dfs, 87, true);
        app.forms.speed = 2000.0;
        app.new_grid();
        app.pick_end((8, 47), false);
        app.generate_maze(true);
        let mut finish = |app: &mut App| {
            let mut fading = false;
            for _ in 0..250 {
                window.settle(app, 1);
                fading |= app.session().canvas.transitioning();
                if !app.session().is_running() {
                    break;
                }
            }
            assert!(!app.session().is_running());
            assert_eq!(fading, enabled);
            window.settle(app, 24);
            assert!(!app.session().canvas.transitioning());
        };
        finish(&mut app);
        go(&mut app, Tab::Solve);
        app.pick_end((8, 0), false);
        app.pick_end((8, 94), true);
        app.forms.solve.solver = SolverKind::AStar;
        app.forms.solve.heuristic = crate::cli::ArgHeuristic::Manhattan;
        app.watch_solve();
        finish(&mut app);
        let session = app.session();
        let path = session.view.report.as_ref().unwrap().path.clone();
        assert_eq!(path.len(), 254);
        (session.canvas.maze().data.clone(), path, session.canvas.colours())
    };
    assert_eq!(run(true), run(false));
}

/// Runs the watched solve of `app` to its end.
fn solve_through(window: &mut Window_, app: &mut App) {
    app.forms.speed = 100_000.0;
    app.watch_solve();
    for _ in 0..200 {
        if !app.session().is_running() {
            break;
        }
        window.settle(app, 1);
    }
    assert!(!app.session().is_running());
    app.forms.speed = 20.0;
}

#[test]
fn the_band_along_the_route_sets_off_once_the_burst_has_reached_the_start() {
    let bursting = |app: &App| app.session().view.finale.is_some_and(|finale| finale.running(app.motion_time));
    for ripple in [true, false] {
        let mut window = Window_::new();
        let mut app = solved(UnitShape::Square);
        go(&mut app, Tab::Solve);
        (app.style.effects.ripple, app.style.effects.along.flow) = (ripple, true);
        solve_through(&mut window, &mut app);
        window.settle(&mut app, 5);
        assert!(bursting(&app), "the burst is still crossing");
        assert_eq!(app.session().canvas.flow_gone() == 0.0, ripple, "with ripple {ripple}");
        for _ in 0..200 {
            if !bursting(&app) {
                break;
            }
            window.settle(&mut app, 1);
        }
        window.settle(&mut app, 3);
        let gone = app.session().canvas.flow_gone();
        assert!(gone > 0.0, "the band follows");
        // The same route found again is told in the same order.
        solve_through(&mut window, &mut app);
        window.settle(&mut app, 1);
        let again = app.session().canvas.flow_gone();
        assert!(bursting(&app));
        assert_eq!(again == 0.0, ripple, "{again} after {gone}");
    }
}

#[test]
fn a_solve_without_a_route_shows_neither_the_burst_nor_the_band() {
    let mut window = Window_::new();
    let mut app = solved(UnitShape::Square);
    go(&mut app, Tab::Solve);
    (app.style.effects.ripple, app.style.effects.along.flow) = (true, true);
    let goal = app.session().selection().endpoints().unwrap().1;
    let cells = [(goal.row, goal.col - 1), (goal.row - 1, goal.col)];
    cells
        .into_iter()
        .for_each(|cell| app.session_mut().canvas.set_cell(cell, BLOCK));
    solve_through(&mut window, &mut app);
    window.settle(&mut app, 150);
    assert_eq!(app.session().view.finale, None);
    assert!(app.session().flow_route().is_empty() && app.lighting().1.is_none());
}
