//! Mangled maze files, maze codes and presets, opened in the app: each is either refused with a
//! message or opens and draws, and none stops the program. Seeded, so a failure repeats.

use super::{App, Launch, Options, Tab, maze_code, presets, settings};
use crate::engine::GeneratorKind;
use crate::file::{maze_text, parse_maze};
use crate::maze::{Random, UnitShape, Wrap};
use clap::ValueEnum;
use eframe::egui;
use std::path::PathBuf;

fn app() -> App {
    let options = Options {
        maze: None,
        scheme: None,
        launch: Launch::Open,
    };
    App::new(options, settings::Settings::default())
}

/// A few quiet frames, so whatever was opened is laid out and drawn.
fn draw(app: &mut App, ctx: &egui::Context) {
    for frame in 0..2 {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 700.0))),
            time: Some(f64::from(frame) * 0.05),
            ..Default::default()
        };
        ctx.run_ui(input, |ui| app.frame(ui)).textures_delta.clear();
    }
}

/// Opens `maze`, picks two open cells and shows the route between them.
fn open_and_solve(maze: crate::maze::Maze, random: &mut Random) {
    let ctx = egui::Context::default();
    let mut app = app();
    app.show(PathBuf::from("fuzz.maze"), maze);
    draw(&mut app, &ctx);
    app.tab = Tab::Solve;
    app.enter_tab();
    let open: Vec<_> = {
        let canvas = &app.session().canvas;
        let (rows, cols) = (canvas.maze().rows(), canvas.maze().cols());
        (0..rows)
            .flat_map(|row| (0..cols).map(move |col| (row, col)))
            .filter(|&(row, col)| canvas.node(row, col).is_some())
            .collect()
    };
    if open.len() >= 2 {
        app.pick_end(open[random.below(open.len())], false);
        app.pick_end(open[random.below(open.len())], true);
        app.show_route();
    }
    draw(&mut app, &ctx);
}

/// A small made maze of every shape, as its file reads.
fn shape_files() -> Vec<String> {
    let wrapped = [UnitShape::Square, UnitShape::Hexagon, UnitShape::Triangle].map(|shape| (shape, Wrap::Both));
    UnitShape::ALL
        .into_iter()
        .chain([UnitShape::Voronoi(9)])
        .map(|shape| (shape, Wrap::None))
        .chain(wrapped)
        .map(|(shape, wrap)| {
            let mut app = app();
            (app.forms.create.shape, app.forms.create.rows, app.forms.create.cols) = (shape, 6, 7);
            app.forms.create.wrap = wrap;
            (app.forms.create.seed, app.forms.create.keep_seed) = (3, true);
            app.new_grid();
            app.generate_maze(false);
            maze_text(app.session().canvas.maze())
        })
        .collect()
}

const TOKENS: [&str; 12] = ["-1", "0", "1", "2", "3", "4", "-2", "x", "", "127", "-128", "1 1"];
const SHAPE_WORDS: [&str; 6] = ["octagon", "voronoi-0", "voronoi-4294967295", "voronoi-", "", "squarex"];

/// One random change to the text of a maze file.
fn mangle_file(text: &str, random: &mut Random) -> String {
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    if lines.is_empty() {
        lines.push(String::new());
    }
    match random.below(7) {
        // Another shape over the same cells.
        0 => {
            let shapes = UnitShape::ALL;
            lines[0] = shapes[random.below(shapes.len())].to_string();
        }
        1 => lines[0] = SHAPE_WORDS[random.below(SHAPE_WORDS.len())].to_owned(),
        2 if lines.len() > 1 => {
            let at = 1 + random.below(lines.len() - 1);
            lines.remove(at);
        }
        3 if lines.len() > 1 => {
            let at = 1 + random.below(lines.len() - 1);
            let mut cells: Vec<&str> = lines[at].split_whitespace().collect();
            if !cells.is_empty() {
                let col = random.below(cells.len());
                cells[col] = TOKENS[random.below(TOKENS.len())];
            }
            lines[at] = cells.join(" ");
        }
        4 => {
            let settings = [
                "seed=x",
                "seed=-1",
                "=",
                "a=",
                "sites=0",
                "rings=99999",
                "wrap=both",
                "wrap=horizontal",
                "wrap=x",
                "floors=2",
                "floors=3 stairs=0,0/1,1/99,99",
                "floors=99",
                "stairs=0,0/x",
            ];
            lines[0] = format!("{} {}", lines[0], settings[random.below(settings.len())]);
        }
        5 => lines.truncate(random.below(lines.len() + 1)),
        _ => {
            // Every cell open: shapes keep some cells void, which a file can still open.
            for line in lines.iter_mut().skip(1) {
                *line = line.split_whitespace().map(|_| "1").collect::<Vec<_>>().join(" ");
            }
        }
    }
    lines.join("\n")
}

#[test]
fn mangled_maze_files_are_refused_or_open_and_solve() {
    let mut random = Random::new(11);
    let files = shape_files();
    for round in 0..240 {
        let mut text = files[round % files.len()].clone();
        for _ in 0..1 + random.below(3) {
            text = mangle_file(&text, &mut random);
        }
        if let Ok(maze) = parse_maze(&text) {
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                open_and_solve(maze, &mut Random::new(round as u32))
            }));
            assert!(result.is_ok(), "round {round} panicked on:\n{text}");
        }
    }
}

#[test]
fn random_maze_codes_are_refused_or_make_a_maze() {
    let mut random = Random::new(5);
    let generators = GeneratorKind::value_variants();
    let shapes: Vec<_> = UnitShape::ALL.into_iter().chain([UnitShape::Voronoi(7)]).collect();
    let settings = [
        "seed=1",
        "seed=4294967295",
        "jumble=20",
        "mix=100",
        "loops=10000",
        "braid=100",
        "routes=10",
        "sparse=100",
        "terrain=50",
        "heuristic=hex",
        "weighting=reverse",
        "start=0,0",
        "goal=0,0",
        "start=0,0/0,0",
        "goal=1,1",
        "start=2,3/5,1",
        "wrap=both",
        "wrap=horizontal",
        "wrap=none",
        "wrap=torus",
        "floors=2",
        "floors=8",
        "floors=9",
        "stairs=3",
        "stairs=0",
        "outline=heart",
        "outline=star",
        "outline=moon",
        "text=Hi",
        "text=",
        "text=ÄÖ✓",
        "symmetry=mirrored",
        "symmetry=half-turn",
        "symmetry=thirds",
    ];
    for round in 0..300u32 {
        let shape = shapes[random.below(shapes.len())];
        let generator = &generators[random.below(generators.len())];
        let name = generator.to_possible_value().unwrap().get_name().to_owned();
        let (rows, cols) = (1 + random.below(9), 1 + random.below(9));
        let mut code = format!("{shape};{rows}x{cols};{name}");
        for _ in 0..random.below(4) {
            code.push(';');
            code.push_str(settings[random.below(settings.len())]);
        }
        let Ok(decoded) = maze_code::decode(&code) else { continue };
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let ctx = egui::Context::default();
            let mut app = app();
            app.make_from_code(&decoded);
            draw(&mut app, &ctx);
        }));
        assert!(result.is_ok(), "round {round} panicked on {code}");
    }
}

#[test]
fn mangled_maze_codes_are_refused_with_a_message() {
    let mut random = Random::new(17);
    let base = "hexagon;9x11;kruskal;seed=4;start=1,1;goal=7,9;braid=30";
    let pieces = ["", ";", "=", "x", "×", "0", "99999999999999999999", "-1", ",", "/", "é", " "];
    for _ in 0..2000 {
        let mut chars: Vec<String> = base.chars().map(String::from).collect();
        for _ in 0..1 + random.below(4) {
            let at = random.below(chars.len());
            chars[at] = pieces[random.below(pieces.len())].to_owned();
        }
        // Refused or read, never a panic.
        let _ = maze_code::decode(&chars.concat());
    }
}

#[test]
fn presets_with_extreme_values_are_refused_or_make_a_maze() {
    let folder = std::env::temp_dir().join(format!("amazeing-fuzz-presets-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let mut first = app();
    (first.forms.create.rows, first.forms.create.cols) = (7, 7);
    let path = folder.join("base.toml");
    presets::save_to(&path, &first.forms.create, &first.forms.solve, &first.look()).unwrap();
    let base = std::fs::read_to_string(&path).unwrap();
    let changes = [
        ("rows = 7", "rows = 0"),
        ("rows = 7", "rows = 18446744073709551615"),
        ("jumble = ", "jumble = 4294967295 #"),
        ("extra_loops = ", "extra_loops = 18446744073709551615 #"),
        ("solver_weight = ", "solver_weight = -1e38 #"),
        ("speed = ", "speed = -1.0 #"),
        ("wall_width = ", "wall_width = 1e30 #"),
        ("max_paths = ", "max_paths = 0 #"),
        ("shape = ", "shape = \"voronoi-0\" #"),
    ];
    // An outline picture that is not hex, or not a picture.
    let outlines = [
        "mask_png = \"zz\"\n",
        "mask_png = \"89504e470d0a1a0a\"\n",
        "mask_png = \"\"\n",
        "difficulty = \"impossible\"\n",
        "difficulty = \"expert\"\n",
        "wrap = \"both\"\n",
        "wrap = \"horizontal\"\n",
        "wrap = \"torus\"\n",
    ];
    let texts = changes
        .iter()
        .map(|&(from, to)| {
            assert!(base.contains(from), "a preset has {from}");
            (to, base.replacen(from, to, 1))
        })
        .chain(outlines.iter().map(|&line| (line, format!("{line}{base}"))));
    for (to, text) in texts {
        let path = folder.join("changed.toml");
        std::fs::write(&path, &text).unwrap();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let read = presets::load_from(&path);
            if read.is_ok() {
                let ctx = egui::Context::default();
                let mut app = app();
                app.apply_preset(read);
                app.new_grid();
                app.generate_maze(false);
                draw(&mut app, &ctx);
            }
        }));
        assert!(result.is_ok(), "preset with {to} panicked");
    }
    let _ = std::fs::remove_dir_all(folder);
}

#[test]
fn play_takes_any_messages_in_any_order() {
    use super::PlayMsg;
    use crate::engine::Move;
    for seed in 0..40 {
        let random = &mut Random::new(seed);
        let ctx = egui::Context::default();
        let mut app = app();
        (app.forms.create.shape, app.forms.create.rows, app.forms.create.cols) =
            (UnitShape::Square, 1 + random.below(12), 1 + random.below(12));
        app.forms.create.generator =
            [GeneratorKind::Wilson, GeneratorKind::OriginShift, GeneratorKind::Dfs][random.below(3)];
        app.new_grid();
        app.generate_maze(false);
        app.tab = Tab::Solve;
        app.enter_tab();
        let mut now = 0.0;
        for _ in 0..300 {
            app.play_update(match random.below(12) {
                0 => PlayMsg::Start(now),
                1 if random.below(5) == 0 => PlayMsg::Stop,
                2 => PlayMsg::Hint,
                3 => PlayMsg::Fog,
                4 | 5 => PlayMsg::KeepChanging(random.coin()),
                6 => PlayMsg::Rate([f64::MIN, 0.0, 1.0, 30.0, f64::MAX][random.below(5)]),
                7 => PlayMsg::StepAt(random.below(14), random.below(14)),
                _ => PlayMsg::Step(Move::Toward(random.below(7) as f32)),
            });
            now += [0.0, 0.016, 0.5, 60.0][random.below(4)];
            app.tick_play(now);
        }
        draw(&mut app, &ctx);
    }
}

#[test]
fn a_snake_takes_any_messages_in_any_order_while_the_maze_changes() {
    use super::snake::SnakeMsg;
    for seed in 0..40 {
        let random = &mut Random::new(seed);
        let ctx = egui::Context::default();
        let mut app = app();
        (app.forms.create.shape, app.forms.create.rows, app.forms.create.cols) =
            (UnitShape::Square, 1 + random.below(12), 1 + random.below(12));
        app.forms.create.generator =
            [GeneratorKind::Wilson, GeneratorKind::OriginShift, GeneratorKind::Dfs][random.below(3)];
        app.new_grid();
        app.generate_maze(false);
        app.tab = Tab::Snake;
        app.enter_tab();
        let mut now = 0.0;
        for _ in 0..300 {
            app.snake_update(match random.below(16) {
                0 | 1 => SnakeMsg::Start,
                2 if random.below(5) == 0 => SnakeMsg::Stop,
                3 => SnakeMsg::Pause,
                4 | 5 => SnakeMsg::Step,
                6 | 7 => SnakeMsg::Back,
                8 if random.below(9) == 0 => SnakeMsg::Reset,
                9 => SnakeMsg::KeepChanging(random.below(4) > 0),
                10 => SnakeMsg::Rate([f64::MIN, 0.0, 1.0, 30.0, f64::MAX][random.below(5)]),
                11 => SnakeMsg::DropAt(random.below(14), random.below(14)),
                12 => SnakeMsg::Speed([1e-9, 1.0, 20.0, 1_000.0][random.below(4)]),
                13 => SnakeMsg::Length(3 + random.below(198) as u16),
                14 => SnakeMsg::ClearFood,
                _ => SnakeMsg::DropRandom,
            });
            now += [0.0, 0.016, 0.5, 60.0][random.below(4)];
            app.tick_snake(&ctx, now);
            if random.below(40) == 0 {
                app.tab = [Tab::Solve, Tab::Mouse, Tab::Snake][random.below(3)];
                app.enter_tab();
                app.tab = Tab::Snake;
                app.enter_tab();
            }
        }
        draw(&mut app, &ctx);
    }
}
