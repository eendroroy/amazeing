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

    /// A copy of a bundled scheme, for tests that need a valid file.
    fn read_scheme(&self) -> String {
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/theme/ocean-night.toml")).unwrap()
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
    for label in ["path cells", "shortest", "cells visited", "time", "dead ends", "junctions", "difficulty"] {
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
fn a_maze_of_rooms_goes_to_a_micromouse_map_and_back() {
    let folder = Folder::new("micromouse");
    let generate = ["generate", "--rows", "33", "--cols", "33", "--seed", "3", "--generator"];
    for (generator, file) in [("eller", "rooms.maze"), ("dfs", "plain.maze")] {
        let made = folder.run(&[&generate[..], &[generator, "-o", file]].concat());
        assert!(made.status.success(), "{}", text(&made.stderr));
    }
    let written = folder.run(&["export", "rooms.maze", "-o", "map.txt"]);
    assert!(written.status.success(), "{}", text(&written.stderr));
    assert!(folder.read("map.txt").starts_with("+---+"));
    let again = folder.run(&["export", "map.txt", "-o", "again.txt"]);
    assert!(again.status.success(), "{}", text(&again.stderr));
    assert_eq!(folder.read("map.txt"), folder.read("again.txt"));
    let drawn = folder.run(&["export", "map.txt", "-o", "map.svg"]);
    assert!(drawn.status.success() && folder.read("map.svg").contains("<svg"));

    std::fs::write(folder.0.join("gap.txt"), "+---+\n|    \n+---+\n").unwrap();
    for (args, message) in [
        (&["export", "plain.maze", "-o", "x.txt"][..], "laid out in rooms"),
        (&["export", "map.txt", "-o", "x.txt", "--start", "1,1", "--goal", "1,3"], "--start"),
        (&["export", "map.txt", "-o", "x.txt", "--thin-walls"], "--thin-walls"),
        (&["export", "gap.txt", "-o", "x.svg"], "line 2"),
    ] {
        let output = folder.run(args);
        assert!(!output.status.success() && text(&output.stderr).contains(message), "{args:?}");
    }
    assert!(!folder.0.join("x.txt").exists());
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
fn generate_seeks_a_difficulty_and_its_seed_makes_the_maze_again() {
    let folder = Folder::new("difficulty");
    let run = |output: &str, extra: &[&str]| {
        let mut args = vec!["generate", "--rows", "21", "--cols", "21", "--generator", "prim", "-o", output];
        args.extend(extra);
        folder.run(&args)
    };
    let sought = run("a.maze", &["--seed", "5", "--difficulty", "hard"]);
    assert!(sought.status.success(), "{}", text(&sought.stderr));
    let out = text(&sought.stdout);
    let mut lines = out.lines();
    let seed = lines.next().unwrap().trim_start_matches("seed ").to_owned();
    let rated = lines.next().unwrap();
    assert!(rated.starts_with("difficulty ") && rated.ends_with(')'), "{out}");
    assert!(run("b.maze", &["--seed", &seed]).status.success());
    assert_eq!(folder.read("a.maze"), folder.read("b.maze"));
    assert!(!run("c.maze", &["--difficulty", "impossible"]).status.success());
}

#[test]
fn generate_wraps_a_grid_and_report_solves_it() {
    let folder = Folder::new("wrap");
    let run = |shape: &str, wrap: &str| {
        folder.run(&["generate", "--shape", shape, "--rows", "8", "--cols", "9", "--wrap", wrap, "-o", "a.maze"])
    };
    let made = run("hexagon", "both");
    assert!(made.status.success(), "{}", text(&made.stderr));
    assert!(folder.read("a.maze").lines().next().unwrap().contains("wrap=both"));
    // The generation starts in the middle; the goal is the last open cell of the file.
    let file = folder.read("a.maze");
    let goal = file
        .lines()
        .skip(1)
        .enumerate()
        .flat_map(|(row, line)| {
            line.split_whitespace()
                .enumerate()
                .map(move |(col, cell)| (row, col, cell == "1"))
        })
        .filter(|&(_, _, open)| open)
        .last()
        .map(|(row, col, _)| format!("{row},{col}"))
        .unwrap();
    let reported = folder.run(&["report", "a.maze", "--start", "4,4", "--goal", &goal, "--solver", "a-star"]);
    assert!(reported.status.success(), "{}", text(&reported.stderr));
    assert!(!text(&reported.stderr).contains("overestimate"), "auto is safe on a torus");
    // Exports mark passages over the seam, unless told not to.
    assert!(folder.run(&["export", "a.maze", "-o", "a.svg"]).status.success());
    assert!(folder.read("a.svg").contains("<line "));
    assert!(
        folder
            .run(&["export", "a.maze", "--no-seam-marks", "-o", "b.svg"])
            .status
            .success()
    );
    assert!(!folder.read("b.svg").contains("<line "));
    let refused = run("circular", "both");
    assert!(!refused.status.success() && text(&refused.stderr).contains("--wrap both"));
    let binary = folder.run(&[
        "generate",
        "--rows",
        "9",
        "--cols",
        "9",
        "--wrap",
        "horizontal",
        "--generator",
        "binary-tree",
        "-o",
        "b.maze",
    ]);
    assert!(!binary.status.success() && text(&binary.stderr).contains("flat grid"));
}

#[test]
fn generate_makes_matching_halves_and_says_when_it_cannot() {
    let folder = Folder::new("symmetry");
    let run = |size: (&str, &str), symmetry: &str, more: &[&str]| {
        let mut args = vec!["generate", "--rows", size.0, "--cols", size.1, "--symmetry", symmetry, "--seed", "3"];
        args.extend(["-o", "a.maze"]);
        args.extend(more);
        folder.run(&args)
    };
    let hexagons = &["--shape", "hexagon"][..];
    for (symmetry, size, more) in [
        ("mirrored", ("12", "20"), &[][..]),
        ("half-turn", ("13", "20"), &[]),
        ("half-turn", ("12", "20"), hexagons),
    ] {
        let made = run(size, symmetry, more);
        assert!(made.status.success(), "{}", text(&made.stderr));
        let maze = folder.read("a.maze");
        let rows: Vec<Vec<&str>> = maze.lines().skip(1).map(|line| line.split_whitespace().collect()).collect();
        assert_eq!(rows.len().to_string(), size.0);
        for (index, row) in rows.iter().enumerate() {
            let twin = if symmetry == "mirrored" { index } else { rows.len() - 1 - index };
            assert!(row.iter().eq(rows[twin].iter().rev()), "{symmetry}: row {index}");
        }
        std::fs::remove_file(folder.0.join("a.maze")).unwrap();
    }
    for (symmetry, more, says) in [
        ("half-turn", &[][..], "odd number of rows or columns"),
        ("mirrored", &["--shape", "cairo"][..], "no upright mirror line"),
        ("half-turn", &["--shape", "penrose"][..], "no cell or side to turn"),
        ("mirrored", &["--weave", "20"][..], "flat grid of one floor"),
        ("mirrored", &["--floors", "2"][..], "flat grid of one floor"),
        ("mirrored", &["--generator", "classical"][..], "on half of the grid"),
    ] {
        let refused = run(("20", "20"), symmetry, more);
        let said = text(&refused.stderr);
        assert!(!refused.status.success() && said.contains(says) && said.contains("--symmetry"), "{more:?}: {said}");
        assert!(!folder.0.join("a.maze").exists());
    }
}

#[test]
fn printable_sheets_lay_out_a_set_of_mazes_and_their_solutions() {
    let folder = Folder::new("sheets");
    let pages = |name: &str| {
        let bytes = std::fs::read(folder.0.join(name)).unwrap();
        assert!(bytes.starts_with(b"%PDF-1.4"), "{name}");
        let file = String::from_utf8_lossy(&bytes).into_owned();
        let count = file.split("/Count ").nth(1).unwrap();
        count[..count.find(' ').unwrap()].parse::<usize>().unwrap()
    };
    let args = ["generate", "--rows", "9", "--cols", "9", "--seed", "3", "--count", "5", "--per-page", "2x2"];
    let made = folder.run(&[&args[..], &["--solution", "-o", "set.pdf"]].concat());
    assert!(made.status.success(), "{}", text(&made.stderr));
    assert_eq!(text(&made.stdout).lines().collect::<Vec<_>>(), ["seed 3", "seed 4", "seed 5", "seed 6", "seed 7"]);
    // Five mazes four to a page, then their solutions the same way.
    assert_eq!(pages("set.pdf"), 4);
    assert!(String::from_utf8_lossy(&std::fs::read(folder.0.join("set.pdf")).unwrap()).contains("seed=5;start=4,4"));

    assert!(
        folder
            .run(&["generate", "--rows", "9", "--cols", "9", "-o", "a.maze"])
            .status
            .success()
    );
    let (start, goal) = ends(&folder.read("a.maze"));
    let exported = folder.run(&[
        "export",
        "a.maze",
        "-o",
        "a.pdf",
        "--paper",
        "letter",
        "--start",
        &start,
        "--goal",
        &goal,
        "--solution",
    ]);
    assert!(exported.status.success(), "{}", text(&exported.stderr));
    assert_eq!(pages("a.pdf"), 2);

    // Sheet options need a PDF, and a solution needs its ends.
    for wrong in [
        &["generate", "--rows", "9", "--cols", "9", "--count", "2", "-o", "b.maze"][..],
        &["export", "a.maze", "-o", "b.svg", "--per-page", "2x2"],
        &["export", "a.maze", "-o", "b.pdf", "--solution"],
        &["export", "a.maze", "-o", "b.pdf", "--per-page", "7x1"],
    ] {
        let refused = folder.run(wrong);
        assert!(!refused.status.success(), "{wrong:?}");
        assert!(
            !folder.0.join("b.maze").exists() && !folder.0.join("b.svg").exists() && !folder.0.join("b.pdf").exists()
        );
    }
}

#[test]
fn list_prints_each_kind_as_text_or_json() {
    let folder = Folder::new("list");
    for kind in ["shapes", "generators", "solvers", "themes"] {
        let out = folder.run(&["list", kind]);
        assert!(out.status.success(), "{kind}: {}", text(&out.stderr));
        assert!(text(&out.stdout).lines().count() > 3, "{kind}");
        let json = folder.run(&["list", kind, "--json"]);
        let read: serde_json::Value = serde_json::from_slice(&json.stdout).unwrap();
        assert!(
            read.as_array()
                .is_some_and(|items| items.iter().all(|item| item["name"].is_string())),
            "{kind}"
        );
    }
    assert!(text(&folder.run(&["list", "generators"]).stdout).contains("Long corridors"));
    assert_eq!(folder.run(&["list", "colours"]).status.code(), Some(2));
}

#[test]
fn quiet_leaves_out_the_seed_and_report_json_holds_every_figure() {
    let folder = Folder::new("quiet");
    let made = folder.run(&["-q", "generate", "--rows", "9", "--cols", "9", "--seed", "4", "-o", "m.maze"]);
    assert!(made.status.success(), "{}", text(&made.stderr));
    assert_eq!((text(&made.stdout), text(&made.stderr)), (String::new(), String::new()));
    let (start, goal) = ends(&folder.read("m.maze"));
    let out = folder.run(&["report", "m.maze", "--start", &start, "--goal", &goal, "--json"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let read: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    for key in ["path_cells", "shortest", "cells_visited", "open_cells", "dead_ends", "solution_share"] {
        assert!(read[key].is_number(), "{key} in {read}");
    }
    let missing = folder.run(&["report", "nope.maze", "--start", "0,0", "--goal", "1,1"]);
    assert_eq!(missing.status.code(), Some(2), "a refusal exits with 2");
}

#[test]
fn theme_preview_draws_every_built_in_theme_or_one_file() {
    let folder = Folder::new("theme-preview");
    let all = folder.run(&["theme-preview", "-o", "themes"]);
    assert!(all.status.success());
    let written: Vec<String> = text(&all.stdout).lines().map(str::to_owned).collect();
    assert_eq!(written.len(), 21);
    assert!(written.iter().all(|path| path.starts_with("themes/") && path.ends_with(".svg")));
    assert!(folder.read("themes/twilight_aurora.svg").starts_with("<svg"));

    // A file with a name key is drawn under it; one without, under its file name.
    let scheme = folder.read_scheme();
    std::fs::write(folder.0.join("named.toml"), &scheme).unwrap();
    let named = folder.run(&["theme-preview", "named.toml", "--here"]);
    assert_eq!(text(&named.stdout).trim(), "ocean_night.svg");
    let plain: String = scheme
        .lines()
        .filter(|line| !line.starts_with("name"))
        .map(|line| format!("{line}\n"))
        .collect();
    std::fs::write(folder.0.join("my.toml"), plain).unwrap();
    let default = folder.run(&["theme-preview", "my.toml"]);
    assert_eq!(text(&default.stdout).trim(), "docs/assets/themes/my.svg");
    assert!(folder.read("docs/assets/themes/my.svg").contains(">my</text>"));
    assert!(folder.run(&["theme-preview", "my.toml", "--here"]).status.success());
    assert!(folder.read("my.svg").starts_with("<svg"));
    assert!(folder.run(&["theme-preview", "my.toml", "-o", "a/b.svg"]).status.success());
    assert!(folder.read("a/b.svg").starts_with("<svg"));

    std::fs::write(folder.0.join("broken.toml"), "color_bg = \"x\"\n").unwrap();
    for refused in [
        &["theme-preview", "broken.toml"][..],
        &["theme-preview", "missing.toml"],
        &["theme-preview", "ocean-night"],
        &["theme-preview", "my.toml", "--here", "-o", "x.svg"],
    ] {
        let out = folder.run(refused);
        assert_eq!(out.status.code(), Some(2), "{refused:?}");
        assert!(!out.stderr.is_empty(), "{refused:?}");
    }
}

#[test]
fn shape_preview_draws_every_shape_or_one() {
    let folder = Folder::new("shape-preview");
    let all = folder.run(&["shape-preview", "-o", "shapes"]);
    assert!(all.status.success());
    let written: Vec<String> = text(&all.stdout).lines().map(str::to_owned).collect();
    assert_eq!(written.len(), 25);
    assert!(written.iter().all(|path| path.starts_with("shapes/") && path.ends_with(".svg")));
    assert!(folder.read("shapes/cairo.svg").starts_with("<svg"));

    let one = folder.run(&["shape-preview", "hexagon"]);
    assert_eq!(text(&one.stdout).trim(), "docs/assets/shapes/hexagon.svg");
    assert!(folder.run(&["shape-preview", "penrose", "--here"]).status.success());
    assert!(folder.read("penrose.svg").starts_with("<svg"));
    // The same shape draws the same picture every time.
    assert!(folder.run(&["shape-preview", "hexagon", "-o", "again.svg"]).status.success());
    assert_eq!(folder.read("again.svg"), folder.read("docs/assets/shapes/hexagon.svg"));

    for refused in [&["shape-preview", "blob"][..], &["shape-preview", "--here", "-o", "x.svg"]] {
        let out = folder.run(refused);
        assert_eq!(out.status.code(), Some(2), "{refused:?}");
    }
}

#[test]
fn maze_preview_draws_every_sample_or_one_maze() {
    let folder = Folder::new("maze-preview");
    let all = folder.run(&["maze-preview", "-o", "mazes"]);
    assert!(all.status.success());
    let written: Vec<String> = text(&all.stdout).lines().map(str::to_owned).collect();
    assert!(written.len() > 20);
    assert!(written.iter().all(|path| path.starts_with("mazes/") && path.ends_with(".svg")));
    assert!(folder.read("mazes/demo-square-ring-5x5.svg").starts_with("<svg"));

    // A sample by name, with or without `.maze`, and a file of one's own.
    let one = folder.run(&["maze-preview", "demo-square-spiral-10x10"]);
    assert_eq!(text(&one.stdout).trim(), "docs/assets/mazes/demo-square-spiral-10x10.svg");
    assert!(
        folder
            .run(&["maze-preview", "demo-square-ring-5x5.maze", "--here"])
            .status
            .success()
    );
    let sample = folder.read("demo-square-ring-5x5.svg");
    assert_eq!(sample, folder.read("mazes/demo-square-ring-5x5.svg"));
    std::fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/maze/demo-square-ring-5x5.maze"),
        folder.0.join("mine.maze"),
    )
    .unwrap();
    assert!(folder.run(&["maze-preview", "mine.maze", "-o", "a/b.svg"]).status.success());
    assert!(folder.read("a/b.svg").starts_with("<svg"));

    for refused in [&["maze-preview", "missing"][..], &["maze-preview", "x.maze", "--here", "-o", "x.svg"]] {
        let out = folder.run(refused);
        assert_eq!(out.status.code(), Some(2), "{refused:?}");
    }
}
