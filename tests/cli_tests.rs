//! Runs the program's commands that need no window.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("amazeing-cli-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_amazeing"))
            .args(args)
            .current_dir(&self.0)
            .output()
            .unwrap()
    }

    fn read(&self, name: &str) -> String {
        std::fs::read_to_string(self.0.join(name)).unwrap()
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// The first and last open cells as `ROW,COL`.
fn ends(maze: &str) -> (String, String) {
    let open: Vec<String> = maze
        .lines()
        .skip(1)
        .enumerate()
        .flat_map(|(r, line)| {
            let cells = line.split_whitespace().enumerate();
            cells.filter(|(_, value)| *value == "1").map(move |(c, _)| format!("{r},{c}"))
        })
        .collect();
    (open[0].clone(), open[open.len() - 1].clone())
}

#[test]
fn generate_repeats_a_seed_and_solve_reports_numbers() {
    let folder = Folder::new("solve");
    let generate = |output: &str, extra: &[&str]| {
        let mut args = vec!["generate", "--shape", "hexagon", "--rows", "15", "--cols", "17", "-o", output];
        args.extend(extra);
        folder.run(&args)
    };

    let first = generate("a.maze", &["--seed", "42"]);
    assert!(first.status.success(), "{}", text(&first.stderr));
    assert_eq!(text(&first.stdout), "seed 42\n");
    assert!(generate("b.maze", &["--seed", "42"]).status.success());
    assert!(generate("c.maze", &["--seed", "43"]).status.success());
    assert_eq!(folder.read("a.maze"), folder.read("b.maze"));
    assert_ne!(folder.read("a.maze"), folder.read("c.maze"));

    // The printed seed of an unseeded run reproduces it.
    let drawn = generate("d.maze", &[]);
    let seed = text(&drawn.stdout).trim().trim_start_matches("seed ").to_owned();
    assert!(generate("e.maze", &["--seed", &seed]).status.success());
    assert_eq!(folder.read("d.maze"), folder.read("e.maze"));

    let (start, end) = ends(&folder.read("a.maze"));
    let solved =
        folder.run(&["solve", "-m", "a.maze", "--start", &start, "--end", &end, "--solver", "bfs", "-o", "s.svg"]);
    assert!(solved.status.success(), "{}", text(&solved.stderr));
    let report = text(&solved.stdout);
    for label in ["path cells", "shortest", "cells visited", "time", "dead ends", "junctions"] {
        assert!(report.contains(label), "{report}");
    }
    assert!(folder.read("s.svg").starts_with("<svg") || folder.read("s.svg").contains("<svg"));

    let exported =
        folder.run(&["export", "-m", "a.maze", "-o", "e.svg", "--start", &start, "--end", &end, "--solver", "a-star"]);
    assert!(exported.status.success(), "{}", text(&exported.stderr));
    assert!(folder.read("e.svg").contains("<svg"));
}

#[test]
fn pictures_are_written_in_the_asked_format() {
    let folder = Folder::new("pictures");
    let made =
        folder.run(&["generate", "--rows", "11", "--cols", "11", "--seed", "3", "-o", "a.maze", "--gif", "g.gif"]);
    assert!(made.status.success(), "{}", text(&made.stderr));
    let (start, end) = ends(&folder.read("a.maze"));
    for (output, magic) in [("p.png", &b"\x89PNG"[..]), ("s.gif", b"GIF89a"), ("v.svg", b"<svg")] {
        let args = ["export", "-m", "a.maze", "-o", output, "--start", &start, "--end", &end, "--frames", "5"];
        let done = folder.run(&args);
        assert!(done.status.success(), "{output}: {}", text(&done.stderr));
        assert!(std::fs::read(folder.0.join(output)).unwrap().starts_with(magic), "{output}");
    }
    assert!(std::fs::read(folder.0.join("g.gif")).unwrap().starts_with(b"GIF89a"));

    let png = std::fs::read(folder.0.join("p.png")).unwrap();
    let again = ["export", "-m", "a.maze", "-o", "q.png", "--start", &start, "--end", &end];
    assert!(folder.run(&again).status.success());
    assert_eq!(png, std::fs::read(folder.0.join("q.png")).unwrap());

    for (args, message) in [
        (&["export", "-m", "a.maze", "-o", "a.gif"][..], "--start"),
        (&["export", "-m", "a.maze", "-o", "a.bmp"], ".bmp"),
        (&["export", "-m", "a.maze", "-o", "a.png", "-Z", "1000"], "too large"),
    ] {
        let output = folder.run(args);
        assert!(!output.status.success() && text(&output.stderr).contains(message), "{args:?}");
    }
}

#[test]
fn a_mask_leaves_cells_outside_the_maze() {
    let folder = Folder::new("mask");
    // A black square on white, in the middle of the picture.
    let mask = image::RgbImage::from_fn(30, 30, |x, y| {
        let inside = (5..25).contains(&x) && (5..25).contains(&y);
        image::Rgb(if inside { [0, 0, 0] } else { [255, 255, 255] })
    });
    mask.save(folder.0.join("m.png")).unwrap();
    let args = ["generate", "--rows", "21", "--cols", "21", "--seed", "2", "--mask", "m.png", "-o", "a.maze"];
    let made = folder.run(&args);
    assert!(made.status.success(), "{}", text(&made.stderr));
    let maze = folder.read("a.maze");
    assert!(maze.contains("-1") && maze.contains(" 1"));
    let missing = folder.run(&["generate", "--rows", "9", "--cols", "9", "--mask", "no.png", "-o", "b.maze"]);
    assert!(!missing.status.success() && text(&missing.stderr).contains("mask"));
}

#[test]
fn mistakes_are_explained_without_writing_files() {
    let folder = Folder::new("errors");
    let fails = |args: &[&str], message: &str| {
        let output = folder.run(args);
        assert!(!output.status.success(), "{args:?}");
        assert!(text(&output.stderr).contains(message), "{args:?}: {}", text(&output.stderr));
    };
    let base = ["generate", "--rows", "9", "--cols", "9", "-o", "a.maze"];
    let with = |extra: &[&'static str]| base.iter().chain(extra).copied().collect::<Vec<_>>();
    fails(&with(&["--generator", "a-star"]), "needs --destination");
    fails(&with(&["--source", "20,0"]), "--source 20,0");
    fails(&with(&["--shape", "circle"]), "circle");
    fails(&["generate", "--rows", "0", "--cols", "9", "-o", "a.maze"], "--rows");
    assert!(!Path::new(&folder.0).join("a.maze").exists());

    std::fs::write(folder.0.join("split.maze"), "square\n 1 0 1\n").unwrap();
    fails(&["solve", "-m", "split.maze", "--start", "0,0", "--end", "0,2"], "no path");
    fails(
        &[
            "generate",
            "--rows",
            "5",
            "--cols",
            "5",
            "--shape",
            "hexagon",
            "--generator",
            "sidewinder",
            "-o",
            "x.maze",
        ],
        "square and octagon grids only",
    );
    fails(&["solve", "-m", "split.maze", "--start", "0,0", "--end", "0,0", "--weight", "0.5"], "from 1 to 10");
    fails(&["solve", "-m", "split.maze", "--start", "0,1", "--end", "0,2"], "not an open cell");
    fails(&["solve", "-m", "split.maze", "--start", "0,0", "--end", "0,0", "-o", "split.maze"], "maze file itself");
}

#[test]
fn compare_prints_a_table_that_repeats() {
    let folder = Folder::new("compare");
    let run = |extra: &[&str]| {
        let mut args = vec!["compare", "--rows", "15", "--cols", "15", "--seeds", "2", "--csv"];
        args.extend(extra);
        let output = folder.run(&args);
        assert!(output.status.success(), "{}", text(&output.stderr));
        text(&output.stdout).to_string()
    };
    let mazes = run(&["--generator", "dfs,prim"]);
    assert!(mazes.starts_with("generator,open,dead ends %"), "{mazes}");
    assert_eq!(mazes.lines().count(), 3);
    assert_eq!(mazes, run(&["--generator", "dfs,prim"]));
    let solvers = run(&["--generator", "dfs", "--solver", "bfs,a-star"]);
    assert_eq!(solvers.lines().count(), 3);
}
