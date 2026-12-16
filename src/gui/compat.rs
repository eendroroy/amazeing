//! Files, maze codes and presets as released versions wrote them still open, and make the same
//! mazes and pictures. The fixtures live in `tests/fixtures/compat/`; `golden.txt` there holds a
//! hash of what each one makes. Run with `UPDATE_GOLDEN=1` to rewrite it after a change that is
//! meant to alter them, and say so in the changelog.

use super::forms::CreateForm;
use super::{maze_code, presets};
use crate::cli::ColorScheme;
use crate::engine::{generate_maze, middle_cell, stacked_blank};
use crate::file::parse_maze;
use crate::svg::{Look, to_svg};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

fn folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/compat")
}

/// FNV-1a: stable across Rust versions, unlike the standard hasher.
pub(crate) fn fnv(bytes: &[u8]) -> u64 {
    bytes
        .iter()
        .fold(0xcbf2_9ce4_8422_2325, |hash, &byte| (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3))
}

/// Checks `found` against the golden file `name`, or rewrites it under `UPDATE_GOLDEN=1`.
pub(crate) fn check_golden(path: &Path, found: &BTreeMap<String, u64>) {
    let text: String = found.iter().map(|(key, hash)| format!("{key} {hash:016x}\n")).collect();
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        std::fs::write(path, text).unwrap();
        return;
    }
    let saved = std::fs::read_to_string(path).unwrap_or_default();
    let saved: BTreeMap<_, _> = saved
        .lines()
        .filter_map(|line| line.split_once(' '))
        .map(|(key, hash)| (key.to_owned(), hash.to_owned()))
        .collect();
    let mut changed = vec![];
    for (key, hash) in found {
        match saved.get(key) {
            Some(old) if *old == format!("{hash:016x}") => {}
            Some(old) => changed.push(format!("{key}: {old} -> {hash:016x}")),
            None => changed.push(format!("{key}: not in {}", path.display())),
        }
    }
    changed.extend(
        saved
            .keys()
            .filter(|key| !found.contains_key(*key))
            .map(|key| format!("{key}: gone")),
    );
    assert!(
        changed.is_empty(),
        "{} changed; if meant, rerun with UPDATE_GOLDEN=1 and note it in the changelog:\n{}",
        path.display(),
        changed.join("\n")
    );
}

/// The maze a form and its ends make, as the window makes it from a code.
fn made(form: &CreateForm, starts: &[(usize, usize)], goal: Option<(usize, usize)>) -> crate::maze::Maze {
    let mut maze = stacked_blank(form.shape, form.rows, form.cols, form.wrap, form.floors.into(), 1.0).unwrap();
    let factory = maze.factory();
    let mut sources: Vec<_> = starts.iter().filter_map(|&(row, col)| factory.at(row, col)).collect();
    if sources.is_empty() {
        sources.extend(middle_cell(&maze));
    }
    let goal = goal.and_then(|(row, col)| factory.at(row, col));
    generate_maze(&mut maze, &sources, goal, &form.options());
    maze
}

#[test]
fn old_files_codes_and_presets_open_and_make_the_same_mazes() {
    let mut found = BTreeMap::new();
    let mut names: Vec<_> = std::fs::read_dir(folder())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    for name in names.iter().filter(|name| name.ends_with(".maze")) {
        let text = std::fs::read_to_string(folder().join(name)).unwrap();
        let maze = parse_maze(&text).unwrap_or_else(|error| panic!("{name}: {error}"));
        let svg = to_svg(&maze, &ColorScheme::default(), Look::default(), &[], &vec![]);
        found.insert(name.clone(), fnv(svg.as_bytes()));
    }
    let codes = std::fs::read_to_string(folder().join("codes.txt")).unwrap();
    for line in codes
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
    {
        let code = maze_code::decode(line).unwrap_or_else(|error| panic!("{line}: {error}"));
        let mut form = CreateForm::default();
        code.apply(&mut form);
        let maze = made(&form, &code.starts, code.goal);
        let cells: Vec<u8> = maze.data.iter().flatten().map(|&cell| cell as u8).collect();
        found.insert(format!("code:{line}"), fnv(&cells));
    }
    for name in names.iter().filter(|name| name.ends_with(".toml")) {
        let loaded = presets::load_from(&folder().join(name));
        if name.contains("glow") {
            // Removed effects are refused by name, as the changelog for 0.14.4 says.
            let error = loaded.err().unwrap_or_else(|| panic!("{name} should not load"));
            assert!(error.contains("unknown effect 'glow'"), "{name}: {error}");
            continue;
        }
        let (create, _, _) = loaded.unwrap_or_else(|error| panic!("{name}: {error}"));
        let maze = made(&create, &[], None);
        let cells: Vec<u8> = maze.data.iter().flatten().map(|&cell| cell as u8).collect();
        found.insert(name.clone(), fnv(&cells));
    }
    assert!(found.keys().any(|key| key.starts_with("0.7")), "the oldest files are there");
    check_golden(&folder().join("golden.txt"), &found);
}

#[test]
fn the_outline_line_of_old_files_is_read_past_but_a_new_hexagon_is_not() {
    let old = parse_maze("hexagon\nsquare\n 1  1\n 1  0").unwrap();
    assert_eq!((old.unit_shape, old.rows()), (crate::maze::UnitShape::Square, 2));
    let new = parse_maze("hexagon\n 1  1\n 1  0").unwrap();
    assert_eq!((new.unit_shape, new.rows()), (crate::maze::UnitShape::Hexagon, 2));
    let octagon = parse_maze("octagon\n 1  1\n 1  0").unwrap();
    assert_eq!(octagon.unit_shape, crate::maze::UnitShape::Square);
}
