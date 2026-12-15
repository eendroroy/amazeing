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
fn generate_repeats_a_seed_and_report_prints_numbers() {
    let folder = Folder::new("report");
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
    let reported = folder.run(&["report", "a.maze", "--start", &start, "--goal", &end, "--solver", "bfs"]);
    assert!(reported.status.success(), "{}", text(&reported.stderr));
    let report = text(&reported.stdout);
    for label in ["path cells", "shortest", "cells visited", "time", "dead ends", "junctions"] {
        assert!(report.contains(label), "{report}");
    }
    assert!(!report.contains("heuristic"), "bfs uses none: {report}");

    // A guided solver names its heuristic and how long making it took, and warns where it may overestimate.
    let guided = |heuristic: &str| {
        let ran = folder.run(&[
            "report",
            "a.maze",
            "--start",
            &start,
            "--goal",
            &end,
            "--solver",
            "a-star",
            "--heuristic",
            heuristic,
        ]);
        assert!(ran.status.success(), "{}", text(&ran.stderr));
        (text(&ran.stdout), text(&ran.stderr))
    };
    let (out, err) = guided("landmarks");
    assert!(out.contains("heuristic      landmarks") && out.contains("preparing"), "{out}");
    assert!(err.is_empty(), "{err}");
    let (_, err) = guided("manhattan");
    assert!(err.contains("may overestimate on hexagon"), "{err}");

    let exported = folder.run(&["export", "a.maze", "-o", "e.svg", "--start", &start, "--goal", &end]);
    assert!(exported.status.success(), "{}", text(&exported.stderr));
    assert!(folder.read("e.svg").contains("<svg"));
}

#[test]
fn pictures_are_written_in_the_asked_format() {
    let folder = Folder::new("pictures");
    let made = folder.run(&["generate", "--rows", "11", "--cols", "11", "--seed", "3", "-o", "a.maze"]);
    assert!(made.status.success(), "{}", text(&made.stderr));
    let (start, end) = ends(&folder.read("a.maze"));
    for (output, magic) in [("p.png", &b"\x89PNG"[..]), ("s.gif", b"GIF89a"), ("v.svg", b"<svg")] {
        let done = folder.run(&["export", "a.maze", "-o", output, "--start", &start, "--goal", &end]);
        assert!(done.status.success(), "{output}: {}", text(&done.stderr));
        assert!(std::fs::read(folder.0.join(output)).unwrap().starts_with(magic), "{output}");
    }

    let png = std::fs::read(folder.0.join("p.png")).unwrap();
    let again = ["export", "a.maze", "-o", "q.png", "--start", &start, "--goal", &end];
    assert!(folder.run(&again).status.success());
    assert_eq!(png, std::fs::read(folder.0.join("q.png")).unwrap());

    // Thin walls draw passages without the wall cells, and the walls as lines.
    for output in ["t.png", "t.gif", "t.svg"] {
        let thin = folder.run(&["export", "a.maze", "-o", output, "--start", &start, "--goal", &end, "--thin-walls"]);
        assert!(thin.status.success(), "{output}: {}", text(&thin.stderr));
    }
    assert_ne!(png, std::fs::read(folder.0.join("t.png")).unwrap());
    let wide = ["export", "a.maze", "-o", "w.svg", "--thin-walls", "--wall-width", "7.5"];
    assert!(folder.run(&wide).status.success());
    assert!(folder.read("w.svg").contains("stroke-width=\"7.50\""));
    let (plain, thin) = (folder.read("v.svg"), folder.read("t.svg"));
    assert!(!plain.contains("<path") && thin.contains("<path"));
    assert!(thin.matches("<polygon").count() < plain.matches("<polygon").count());

    for (args, message) in [
        (&["export", "a.maze", "-o", "a.gif"][..], "--start"),
        (&["export", "a.maze", "-o", "a.bmp"], ".bmp"),
        (&["export", "a.maze", "-o", "a.svg", "--start", "0,0"], "--goal"),
        (&["export", "a.maze", "-o", "a.svg", "--thin-walls", "--wall-width", "11"], "from 0.5 to 10"),
        (&["export", "a.maze", "-o", "a.svg", "--wall-width", "2"], "--thin-walls"),
    ] {
        let output = folder.run(args);
        assert!(!output.status.success() && text(&output.stderr).contains(message), "{args:?}");
    }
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
    fails(&with(&["--generator", "a-star"]), "needs a goal");
    fails(&with(&["--shape", "circle"]), "circle");
    fails(&["generate", "--rows", "0", "--cols", "9", "-o", "a.maze"], "--rows");
    assert!(!Path::new(&folder.0).join("a.maze").exists());

    std::fs::write(folder.0.join("split.maze"), "square\n 1 0 1\n").unwrap();
    fails(&["report", "split.maze", "--start", "0,0", "--goal", "0,2"], "no path");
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
        "square grids only",
    );
    fails(&["report", "split.maze", "--start", "0,1", "--goal", "0,2"], "not an open cell");
    fails(&["report", "split.maze", "--start", "0,0", "--goal", "0,9"], "outside");
    fails(&["solve", "split.maze", "--start", "0,0", "--goal", "0,0"], "must differ");
    fails(&["solve", "split.maze", "--start", "0,0", "--goal", "0,2", "--solver", "bfs,bfs"], "twice");
    fails(&["solve", "missing.maze"], "missing.maze");
    fails(&["play"], "play");
    fails(&["build", "--rows", "5", "--cols", "5", "--start", "0,0", "--goal", "5,5"], "outside");
    fails(&["compare"], "compare");
    fails(&["export", "split.maze", "-o", "split.maze"], "maze file itself");
}

#[test]
fn generate_reads_a_map_or_a_mask() {
    let folder = Folder::new("map");
    let town = image::RgbaImage::from_fn(120, 100, |x, y| {
        if x % 20 < 5 || y % 20 < 5 {
            image::Rgba([254, 240, 180, 255])
        } else {
            image::Rgba([240, 235, 225, 255])
        }
    });
    town.save(folder.0.join("town.png")).unwrap();
    let base = ["generate", "--rows", "25", "--cols", "30", "--map", "town.png"];
    let run = |extra: &[&str]| folder.run(&[&base[..], extra].concat());

    let streets = run(&["-o", "streets.maze"]);
    assert!(streets.status.success(), "{}", text(&streets.stderr));
    assert!(text(&streets.stdout).starts_with("start "), "{}", text(&streets.stdout));
    let carved = run(&["--map-kind", "in-streets", "--seed", "3", "-o", "in.maze"]);
    assert!(carved.status.success(), "{}", text(&carved.stderr));
    assert_eq!(text(&carved.stdout), "seed 3\n");
    assert!(folder.read("in.maze").contains("-1"), "cells off the streets leave the maze");
    let picked = run(&["--map-kind", "in-land", "--road-color", "#fef0b4", "-o", "land.maze"]);
    assert!(picked.status.success(), "{}", text(&picked.stderr));

    assert!(!run(&["--road-color", "white", "-o", "x.maze"]).status.success());
    let none = run(&["--road-style", "dark", "-o", "x.maze"]);
    assert!(!none.status.success() && text(&none.stderr).contains("no streets"), "{}", text(&none.stderr));
    image::RgbaImage::from_pixel(4, 4, image::Rgba([0, 0, 0, 255]))
        .save(folder.0.join("dark.png"))
        .unwrap();
    let mask = folder.run(&["generate", "--rows", "9", "--cols", "9", "--mask", "dark.png", "-o", "m.maze"]);
    assert!(mask.status.success(), "{}", text(&mask.stderr));
    let both = folder.run(&["generate", "--rows", "9", "--cols", "9", "--mask", "a", "--map", "b", "-o", "m.maze"]);
    assert!(!both.status.success());
    // OpenStreetMap areas are checked before anything is fetched, and take one source only.
    let osm = |extra: &[&str]| {
        let mut args = vec!["generate", "--rows", "9", "--cols", "9", "-o", "o.maze"];
        args.extend_from_slice(extra);
        folder.run(&args)
    };
    let big = osm(&["--osm-bbox", "0,0,1,1"]);
    assert!(!big.status.success() && text(&big.stderr).contains("too big"), "{}", text(&big.stderr));
    assert!(!osm(&["--osm-bbox", "0,0,0.01,0.01", "--map", "b"]).status.success());
    assert!(!osm(&["--osm-place", "x", "--mask", "dark.png"]).status.success());
    assert!(!osm(&["--map-kind", "in-land"]).status.success(), "a kind needs a source");
}
