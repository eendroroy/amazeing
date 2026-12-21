use super::*;
use eframe::egui::{pos2, vec2};

fn recorder(lead_in: f32, end_pause: f32) -> Recorder {
    let mut recorder = Recorder::new(VideoSettings {
        fps: 30,
        lead_in,
        end_pause,
        ..VideoSettings::default()
    });
    recorder.on = true;
    recorder
}

/// Steps the recorder through `seconds` in frames of a sixtieth, telling what it asked for.
fn run(recorder: &mut Recorder, seconds: f64, running: bool, paused: bool) -> Vec<Step> {
    (0..(seconds * 60.0).round() as usize)
        .map(|_| recorder.step(1.0 / 60.0, running, paused))
        .collect()
}

#[test]
fn a_recording_holds_the_run_through_the_lead_in_then_follows_it_to_the_end_pause() {
    let mut recorder = recorder(2.0, 1.0);
    assert!(!recorder.starts(false));
    assert!(recorder.starts(true), "a run that starts is recorded");
    assert!(!recorder.starts(true), "only once");
    recorder.phase = Phase::LeadIn(2.0);

    let steps = run(&mut recorder, 1.9, true, true);
    assert!(steps.iter().all(|step| step.hold && !step.release));
    assert!(recorder.is_recording());
    let steps = run(&mut recorder, 0.2, true, true);
    assert_eq!(steps.iter().filter(|step| step.release).count(), 1, "the run is let go once");
    assert_eq!(recorder.phase(), Phase::Recording);

    // Paused by the user: no frames and no time.
    let clock = recorder.clock();
    assert!(run(&mut recorder, 1.0, true, true).iter().all(|step| !step.capture));
    assert_eq!(recorder.clock(), clock);
    // Playing: one capture per video frame, at 30 a second.
    let captures = run(&mut recorder, 1.0, true, false).iter().filter(|step| step.capture).count();
    assert!((29..=31).contains(&captures), "{captures}");

    run(&mut recorder, 1.0 / 60.0, false, false);
    assert!(matches!(recorder.phase(), Phase::Tail(_)), "the end pause follows the run");
    let steps = run(&mut recorder, 0.9, false, false);
    assert!(steps.iter().all(|step| !step.finish), "not before the end pause is over");
    let steps = run(&mut recorder, 0.2, false, false);
    assert!(steps.iter().any(|step| step.finish), "and then it stops by itself");
    recorder.finish();
    assert_eq!(recorder.phase(), Phase::Idle);
}

#[test]
fn pauses_of_nothing_skip_their_part() {
    let mut recorder = recorder(0.0, 0.0);
    recorder.phase = Phase::Recording;
    let step = recorder.step(1.0 / 60.0, false, false);
    assert!(step.finish, "no end pause stops at the run's last frame");
}

#[test]
fn an_off_recorder_records_nothing_and_finishing_in_the_lead_in_saves_nothing() {
    let mut recorder = recorder(2.0, 2.0);
    recorder.on = false;
    assert!(!recorder.starts(true));
    recorder.on = true;
    recorder.phase = Phase::LeadIn(2.0);
    recorder.finish();
    assert_eq!(recorder.phase(), Phase::Idle, "nothing captured, nothing to save");
}

#[test]
fn settings_from_older_defaults_give_way_to_the_current_ones() {
    let old = VideoSettings {
        fps: 30,
        version: 0,
        ..VideoSettings::default()
    };
    assert_eq!(old.checked(), VideoSettings::default());
    let kept = VideoSettings {
        fps: 30,
        ..VideoSettings::default()
    };
    assert_eq!(kept.checked().fps, 30);
}

#[test]
fn frames_have_the_shape_and_lines_asked_for() {
    let mut settings = VideoSettings {
        shape: Shape::Landscape,
        ..VideoSettings::default()
    };
    let area = vec2(1000.0, 1000.0);
    assert_eq!(settings.frame_size(area), (1920, 1080));
    settings.shape = Shape::Portrait;
    assert_eq!(settings.frame_size(area), (1080, 1920));
    settings.resolution = Resolution::P2160;
    settings.shape = Shape::Landscape;
    assert_eq!(settings.frame_size(area), (3840, 2160));
    assert!(settings.enlargement(area) > SOFT_ENLARGEMENT, "4K from 1000 pixels is soft");
    settings.shape = Shape::Area;
    settings.resolution = Resolution::P1080;
    assert_eq!(settings.frame_size(vec2(301.0, 151.0)), (1920, 964));
    settings.resolution = Resolution::Canvas;
    assert_eq!(settings.frame_size(vec2(301.0, 151.0)), (302, 152), "even sides");
}

#[test]
fn the_maze_area_has_a_margin_and_the_picture_keeps_what_is_off_the_canvas_as_background() {
    let mut settings = VideoSettings {
        margin: 0.0,
        ..VideoSettings::default()
    };
    let canvas = Rect::from_min_max(pos2(0.0, 0.0), pos2(100.0, 50.0));
    let maze = Rect::from_min_max(pos2(10.0, 10.0), pos2(110.0, 40.0));
    assert_eq!(area(&settings, canvas, Some(maze)), maze, "no margin is the maze itself");
    settings.margin = 0.1;
    let area = area(&settings, canvas, Some(maze));
    assert_eq!(area, maze.expand(3.0), "a tenth of the shorter side");
    let mut canvas_only = settings;
    canvas_only.area = Area::Canvas;
    assert_eq!(super::area(&canvas_only, canvas, Some(maze)), canvas);

    let shot = vec![Color32::RED; 100 * 50];
    let picture = picture(&shot, [100, 50], area, canvas, 1.0).unwrap();
    assert_eq!((picture.width, picture.height), (93, 36), "cut at the canvas's right edge");
    assert_eq!(picture.offset, (0.0, 0.0));
    assert_eq!(picture.area, (106.0, 36.0));
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn the_encoder_thread_turns_pictures_into_a_video_and_aborting_leaves_nothing() {
    let mut recorder = recorder(0.0, 0.0);
    let format = recorder.format(vec2(64.0, 36.0), 0x203040);
    recorder.begin(sink::Sink::start(format, "test-video").unwrap());
    for n in 0..10 {
        let picture = Picture {
            pixels: [n * 20, 100, 200, 255].repeat(32 * 18),
            width: 32,
            height: 18,
            offset: (0.0, 0.0),
            area: (32.0, 18.0),
        };
        recorder.send(picture, f64::from(n) / 10.0);
    }
    recorder.step(1.0, true, false);
    recorder.finish();
    assert_eq!(recorder.phase(), Phase::Finishing);
    let start = std::time::Instant::now();
    let done = loop {
        if let Some(done) = recorder.finished() {
            break done;
        }
        assert!(start.elapsed().as_secs() < 30, "the video was never finished");
        std::thread::sleep(std::time::Duration::from_millis(10));
    };
    let file = done.unwrap();
    assert!(file.file_name().unwrap().to_string_lossy().starts_with("test-video"));
    let bytes = std::fs::read(&file).unwrap();
    assert_eq!(&bytes[4..8], b"ftyp");
    let target = file.with_extension("kept.mp4");
    sink::keep(&file, &target).unwrap();
    assert!(!file.exists() && target.exists());
    std::fs::remove_file(target).unwrap();
    assert_eq!(recorder.phase(), Phase::Idle);

    recorder.begin(sink::Sink::start(format, "aborted").unwrap());
    recorder.abort();
    assert_eq!(recorder.phase(), Phase::Idle);
    assert!(recorder.finished().is_none());
}

#[test]
fn names_are_plain_words() {
    assert_eq!(file_name("Solve A* (Manhattan) Square 21x21"), "solve-astar-manhattan-square-21x21");
    assert_eq!(file_name(" — "), "amazeing");
}

#[test]
fn every_theme_gets_a_border_that_stands_out() {
    for (name, scheme) in crate::gui::themes::all() {
        let panel = if scheme.is_light() {
            Color32::from_gray(248)
        } else {
            Color32::from_gray(27)
        };
        let colour = border_colour(scheme, panel);
        assert!(contrast(colour, panel) >= 3.0, "{name}");
    }
}
