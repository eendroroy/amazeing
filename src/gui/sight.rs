//! What the eye can find of the snake and the mouse: the same moments of play, drawn without a window in any theme
//! and at any size, and how well each part stands out from the ground it is on.
//!
//! `cargo test -q --lib sight_report -- --ignored --nocapture` prints the measures and saves the pictures.

use super::canvas::sight::{Easel, Outline, Seen, Still};
use super::lighting::Effects;
use super::mouse::MouseMsg;
use super::snake::SnakeMsg;
use super::walker::Walk;
use super::*;
use crate::engine::Mark;
use crate::maze::{Node, OPEN, UnitShape};

/// The window around the walker, in cells.
const WINDOW: (f32, f32) = (13.0, 9.0);
/// Frames a second of the runs, which take a step a second: a move is seen at each quarter.
const QUARTERS: usize = 4;

/// One look at a moment.
#[derive(Clone, Copy)]
struct Look<'a> {
    theme: &'a str,
    /// Every effect on, or none.
    busy: bool,
    /// The width of a cell, in pixels.
    cell: f32,
    /// Pixels to a point.
    density: f32,
}

fn app() -> App {
    let options = Options {
        maze: None,
        scheme: None,
        launch: Launch::Open,
    };
    let mut app = App::new(options, settings::Settings::default());
    app.style.effects = busy();
    app
}

fn busy() -> Effects {
    Effects {
        torch: true,
        ripple: true,
        along: lighting::Along::every(true),
        calm: false,
    }
}

/// Lets the app live through one frame at `now`, as it does in its window.
fn live(app: &mut App, clock: &mut Easel, now: f64) {
    clock.run(egui::vec2(100.0, 100.0), now, |ui| {
        app.tick_games(ui);
        app.advance_run(ui);
    });
}

fn look(app: &mut App, now: f64, look: Look) -> Still {
    let scheme = scheme_of(look.theme);
    let effects = std::mem::replace(&mut app.style.effects, if look.busy { busy() } else { Effects::default() });
    app.style.scheme = scheme.clone();
    let (view, glide) = (app.canvas_view(), app.walker_glide(now));
    app.style.effects = effects;
    let (head, _) = app.walker_head().expect("a walker");
    let canvas = &mut app.session_mut().canvas;
    canvas.set_scheme(&scheme);
    canvas.set_glide(glide);
    let cell = look.cell / look.density;
    let size = egui::vec2(WINDOW.0 * cell, WINDOW.1 * cell);
    canvas.look_at(head, cell, size);
    canvas.still(&mut Easel::new(look.density), size, now, &view)
}

/// The mouse on a made contest maze, at each moment that asks something of its picture.
fn mouse_moments(see: &mut dyn FnMut(&'static str, &mut App, f64)) {
    let (mut app, mut clock) = (app(), Easel::new(1.0));
    app.new_grid();
    app.tab = Tab::Mouse;
    app.enter_tab();
    app.show_contest_maze(16, 4);
    app.mouse_update(MouseMsg::Walk(Walk::Speed(1.0)));
    live(&mut app, &mut clock, 0.0);
    see("mouse waiting", &mut app, 0.0);
    app.mouse_update(MouseMsg::Start);
    let goals = [(15, 15), (15, 17), (17, 15), (17, 17)];
    let mut wanted = vec!["mouse turning", "mouse by the unknown", "mouse on its route", "mouse at the goal"];
    let mut step = 0;
    let mut routes: Vec<Option<Mark>> = vec![];
    while !wanted.is_empty() {
        assert!(step < 3000, "still to see: {wanted:?}");
        step += 1;
        let now = step as f64;
        live(&mut app, &mut clock, now);
        let glide = app.walker_glide(now).expect("a mouse");
        let at = app.mouse_node().expect("a mouse");
        let cols = app.session().canvas.maze().cols();
        let moved = !glide.before.is_empty();
        let was_route = |node: Node| routes.get(node.row * cols + node.col) == Some(&Some(Mark::Path));
        let name = match () {
            () if step > 3 && !moved => "mouse turning",
            () if goals.contains(&(at.row, at.col)) && moved => "mouse at the goal",
            () if moved && was_route(at) => "mouse on its route",
            () if moved => "mouse by the unknown",
            () => continue,
        };
        routes = app.session().canvas.marks().to_vec();
        if let Some(index) = wanted.iter().position(|&want| want == name) {
            wanted.remove(index);
            for quarter in 0..=QUARTERS {
                see(name, &mut app, now + quarter as f64 / QUARTERS as f64);
            }
        }
    }
    let now = f64::from(step);
    app.mouse_update(MouseMsg::Walk(Walk::Pause));
    live(&mut app, &mut clock, now + 0.5);
    see("mouse paused", &mut app, now + 0.5);
    app.mouse_update(MouseMsg::Walk(Walk::Step));
    live(&mut app, &mut clock, now + 0.6);
    see("mouse stepped", &mut app, now + 0.6);
    app.mouse_update(MouseMsg::Walk(Walk::Back));
    live(&mut app, &mut clock, now + 0.7);
    see("mouse back", &mut app, now + 0.7);
    app.mouse_update(MouseMsg::Text(true));
    live(&mut app, &mut clock, now + 0.8);
    see("mouse on text", &mut app, now + 0.8);
}

/// A snake on a made maze of 13 by 13, the edges joined when `wrapped`.
fn snake_app(wrapped: bool) -> App {
    let mut app = app();
    (app.forms.create.shape, app.forms.create.rows, app.forms.create.cols) = (UnitShape::Square, 13, 13);
    (app.forms.create.seed, app.forms.create.keep_seed) = (4, true);
    if wrapped {
        app.forms.create.wrap = crate::maze::Wrap::Both;
    }
    app.new_grid();
    app.pick_end((0, 0), false);
    app.generate_maze(false);
    app.tab = Tab::Snake;
    app.enter_tab();
    app.snake_update(SnakeMsg::Speed(1.0));
    app.snake_update(SnakeMsg::Length(60));
    app.snake_update(SnakeMsg::Paths { next: true, all: true });
    app.snake_update(SnakeMsg::Start);
    app
}

/// Food on open cells picked by a fixed rule, until there are `count`.
fn feed(app: &mut App, count: usize, salt: usize) {
    let maze = app.session().canvas.shown_maze();
    let open: Vec<(usize, usize)> = (0..maze.rows())
        .flat_map(|row| (0..maze.cols()).map(move |col| (row, col)))
        .filter(|&(row, col)| maze.data[row][col] == OPEN)
        .collect();
    for turn in 0..count {
        let (row, col) = open[(salt * 31 + turn * 47) % open.len()];
        app.snake_update(SnakeMsg::DropAt(row, col));
    }
}

fn foods(app: &App) -> Vec<Node> {
    let canvas = &app.session().canvas;
    let cols = canvas.maze().cols();
    (canvas.marks().iter().enumerate())
        .filter(|(_, mark)| matches!(mark, Some(Mark::Food(_))))
        .filter_map(|(index, _)| canvas.node(index / cols, index % cols))
        .collect()
}

/// The snake on a made maze, at each moment that asks something of its picture.
fn snake_moments(see: &mut dyn FnMut(&'static str, &mut App, f64)) {
    let (mut app, mut clock) = (snake_app(false), Easel::new(1.0));
    live(&mut app, &mut clock, 0.0);
    see("snake curled up", &mut app, 0.0);
    let steps = |a: Node, b: Node| a.row.abs_diff(b.row) + a.col.abs_diff(b.col);
    let mut wanted =
        vec!["snake at a bend", "snake eating", "snake by its food", "snake by its own tail", "snake in a coil"];
    let mut length = 3;
    let mut step = 0;
    while !wanted.is_empty() {
        assert!(step < 3000, "still to see: {wanted:?}");
        if step % 40 == 0 {
            feed(&mut app, 6, step);
        }
        step += 1;
        let now = step as f64;
        live(&mut app, &mut clock, now);
        let body = app.walker_glide(now).expect("a snake").body;
        let near = foods(&app).iter().any(|&food| steps(food, body[0]) == 1);
        let bent = body.len() > 2 && body[0].row != body[2].row && body[0].col != body[2].col;
        let beside = body.iter().skip(6).any(|&part| steps(part, body[0]) == 2);
        let grown = std::mem::replace(&mut length, body.len()) < body.len();
        for (name, here) in [
            ("snake at a bend", bent && step > 4),
            ("snake eating", grown),
            ("snake by its food", near),
            ("snake by its own tail", beside),
            ("snake in a coil", body.len() >= 20),
        ] {
            if here && let Some(index) = wanted.iter().position(|&want| want == name) {
                wanted.remove(index);
                for quarter in 0..=QUARTERS {
                    see(name, &mut app, now + quarter as f64 / QUARTERS as f64);
                }
            }
        }
    }
    let now = f64::from(step as u32);
    app.snake_update(SnakeMsg::Pause);
    live(&mut app, &mut clock, now + 0.5);
    see("snake paused", &mut app, now + 0.5);
    app.snake_update(SnakeMsg::Step);
    live(&mut app, &mut clock, now + 0.6);
    see("snake stepped", &mut app, now + 0.6);
    app.snake_update(SnakeMsg::Back);
    live(&mut app, &mut clock, now + 0.7);
    see("snake back", &mut app, now + 0.7);

    let (mut app, mut clock) = (snake_app(true), Easel::new(1.0));
    for step in 0..3000 {
        if step % 40 == 0 {
            feed(&mut app, 6, step);
        }
        let now = step as f64;
        live(&mut app, &mut clock, now);
        let body = app.walker_glide(now).expect("a snake").body;
        if body.len() > 5 && steps(body[2], body[3]) > 1 {
            for quarter in 0..=QUARTERS {
                see("snake over the edge", &mut app, now + quarter as f64 / QUARTERS as f64);
            }
            return;
        }
    }
    panic!("the snake never crossed the edge");
}

/// The themes that stand for the rest: each asks something else of the walkers.
const PILOTS: [&str; 6] = ["twilight-aurora", "ember-night", "high-contrast", "paper-day", "safe-night", "grayscale"];

/// One part in one look.
struct Measured {
    theme: &'static str,
    moment: String,
    look: String,
    outline: Outline,
    /// How many pixels show the eyes in the same look, and their contrast on the face.
    eyes: (usize, f64),
}

/// Every part at every moment in each of `themes`, plain and with every effect, with cells `cells` pixels wide. The
/// pilots' pictures go to `folder`, if any, at the widest.
fn measure(themes: &[&'static str], cells: &[f32], density: f32, folder: Option<&std::path::Path>) -> Vec<Measured> {
    let one = |theme: &'static str| {
        let mut all = vec![];
        let mut see = |name: &'static str, app: &mut App, now: f64| {
            let quarter = (now.fract() * 100.0).round();
            for busy in [false, true] {
                for &cell in cells {
                    let still = look(app, now, Look { theme, busy, cell, density });
                    let widest = cells.iter().all(|&other| other <= cell);
                    let pictured = widest && PILOTS.contains(&theme) && (quarter == 50.0 || !name.contains(" the "));
                    if let Some(folder) = folder.filter(|_| pictured) {
                        let effects = if busy { "busy" } else { "plain" };
                        still
                            .frame
                            .save(&folder.join(format!("{theme} {name} {quarter} {effects}.png")));
                    }
                    let look = format!("{} {cell} px", if busy { "busy" } else { "plain" });
                    let eyes = still.eyes();
                    all.extend(still.outlines(rim(cell)).into_iter().map(|outline| Measured {
                        theme,
                        moment: format!("{name} {quarter}%"),
                        look: look.clone(),
                        outline,
                        eyes,
                    }));
                }
            }
        };
        mouse_moments(&mut see);
        snake_moments(&mut see);
        all
    };
    let left = std::sync::Mutex::new(themes.to_vec());
    let threads = std::thread::available_parallelism().map_or(4, usize::from).min(themes.len());
    std::thread::scope(|scope| {
        let run = || {
            let mut all = vec![];
            while let Some(theme) = { left.lock().unwrap().pop() } {
                all.extend(one(theme));
            }
            all
        };
        #[expect(clippy::needless_collect, reason = "every thread starts before the first is waited for")]
        let handles: Vec<_> = (0..threads).map(|_| scope.spawn(run)).collect();
        handles.into_iter().flat_map(|handle| handle.join().unwrap()).collect()
    })
}

/// Fewer pixels than this show too little of a part to judge its outline by.
const SLIVER: usize = 6;
/// How far into a part its outline may stand out, in pixels: as far as two lines around it reach at this cell width.
fn rim(cell: f32) -> usize {
    if cell >= 12.0 { 4 } else { 3 }
}

/// The theme's colours as built in, or from a file of its name in `SIGHT_SCHEMES`, to look at them before they are.
fn scheme_of(theme: &str) -> ColorScheme {
    match std::env::var("SIGHT_SCHEMES") {
        Ok(folder) => {
            let text = std::fs::read_to_string(std::path::Path::new(&folder).join(format!("{theme}.toml"))).unwrap();
            toml::from_str(&text).unwrap()
        }
        Err(_) => themes::bundled(theme).unwrap(),
    }
}

/// The project's bar for cells of 12 pixels and more: nine tenths of every outline in every frame stands out, and no
/// stretch longer than a tenth is lost. The few pixels in between are corners that no line fills whole.
#[test]
fn the_snake_the_mouse_and_the_food_stand_out_on_any_ground() {
    let mut short = vec![];
    for Measured {
        theme,
        moment,
        look,
        outline,
        eyes,
    } in measure(&PILOTS, &[16.0], 1.0, None)
    {
        let Outline { part, length, clear, gap, .. } = outline;
        if length >= SLIVER && (clear < 0.9 || gap > 0.1) {
            short.push(format!("{theme}, {moment}, {look}: {part:?} {clear:.2} clear, {gap:.2} lost"));
        }
        if eyes.0 == 0 || eyes.1 < 4.5 {
            short.push(format!("{theme}, {moment}, {look}: eyes {eyes:?}"));
        }
    }
    assert!(short.is_empty(), "{}", short.join("\n"));
}

/// Prints how each theme's own colours stand to each other, before anything is drawn.
#[test]
#[ignore = "a measurement, not a check"]
fn palette_report() {
    type Of = fn(&ColorScheme) -> u32;
    let pairs: [(&str, Of, Of, f64); 7] = [
        ("head on passage", |s| s.color_snake_head, |s| s.color_open, 3.0),
        ("head on route", |s| s.color_snake_head, |s| s.color_path, 3.0),
        ("head on traversed", |s| s.color_snake_head, |s| s.color_traversed, 3.0),
        ("eyes on head", |s| s.color_bg, |s| s.color_snake_head, 4.5),
        ("body on passage", |s| s.color_snake_body, |s| s.color_open, 3.0),
        ("tail on passage", |s| s.color_snake_tail, |s| s.color_open, 3.0),
        ("food on passage", |s| s.color_food, |s| s.color_open, 3.0),
    ];
    for (name, a, b, least) in pairs {
        let mut found: Vec<(f64, &str)> = themes::names()
            .map(|theme| {
                let scheme = scheme_of(theme);
                (crate::cli::contrast(a(&scheme), b(&scheme)), theme)
            })
            .collect();
        found.sort_by(|a, b| a.0.total_cmp(&b.0));
        let below = found.iter().filter(|(contrast, _)| *contrast < least).count();
        println!("{name:18} {below:2}/{} below {least}:1, lowest {:.2} {}", found.len(), found[0].0, found[0].1);
    }
}

/// Prints the worst look at each part by theme, saves every measure as `sight.csv` and the pilots' pictures, in
/// `SIGHT_DIR` or `target/sight`. `SIGHT_THEMES` names other themes than all, `SIGHT_CELLS` other cell widths than 16,
/// `SIGHT_DENSITY` the pixels in a point,
/// `SIGHT_SCHEMES` a folder of theme files to measure in place of the built-in ones.
#[test]
#[ignore = "a measurement, not a check"]
fn sight_report() {
    let folder = std::env::var("SIGHT_DIR").map_or_else(|_| "target/sight".into(), std::path::PathBuf::from);
    std::fs::create_dir_all(&folder).unwrap();
    let asked = std::env::var("SIGHT_THEMES").unwrap_or_default();
    let themes: Vec<&str> = themes::names()
        .filter(|name| asked.is_empty() || asked.split(',').any(|theme| theme == *name))
        .collect();
    let cells = std::env::var("SIGHT_CELLS").unwrap_or_else(|_| "16".into());
    let cells: Vec<f32> = cells.split(',').map(|cell| cell.parse().unwrap()).collect();
    let density = std::env::var("SIGHT_DENSITY").map_or(1.0, |density| density.parse().unwrap());
    let all = measure(&themes, &cells, density, Some(&folder));

    let mut lines = vec!["theme,moment,look,part,length,clear,gap,contrast,eye pixels,eye contrast".to_string()];
    for Measured {
        theme,
        moment,
        look,
        outline,
        eyes,
    } in &all
    {
        let Outline {
            part,
            length,
            clear,
            gap,
            contrast,
        } = outline;
        lines.push(format!(
            "{theme},{moment},{look},{part:?},{length},{clear:.3},{gap:.3},{contrast:.2},{},{:.2}",
            eyes.0, eyes.1
        ));
    }
    lines[1..].sort();
    std::fs::write(folder.join("sight.csv"), lines.join("\n")).unwrap();

    println!("The least of each outline that stands out, and its longest stretch that does not, in per cent;");
    println!("the fewest pixels that show the eyes, and their least contrast on the face");
    print!("{:17}", "");
    Seen::ALL.iter().for_each(|part| print!("{:>10}", format!("{part:?}")));
    println!("{:>10}", "Eyes");
    for theme in themes {
        print!("{theme:17}");
        for part in Seen::ALL {
            let own = || {
                all.iter()
                    .filter(|m| m.theme == theme && m.outline.part == part && m.outline.length >= SLIVER)
                    .map(|m| m.outline)
            };
            let clear = own().map(|outline| outline.clear).fold(1.0, f32::min);
            let gap = own().map(|outline| outline.gap).fold(0.0, f32::max);
            print!("{:>10}", format!("{:.0}/{:.0}", clear * 100.0, gap * 100.0));
        }
        let eyes = || all.iter().filter(|m| m.theme == theme).map(|m| m.eyes);
        let fewest = eyes().map(|(pixels, _)| pixels).min().unwrap_or(0);
        let least = eyes().map(|(_, contrast)| contrast).fold(f64::MAX, f64::min);
        println!("{:>10}", format!("{fewest}/{least:.1}"));
    }
}
