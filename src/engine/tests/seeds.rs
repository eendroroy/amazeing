//! The seed stability guard: a seed makes the same maze from one version to the next. Each
//! generator on each shape, and each finishing step, is hashed into
//! `tests/fixtures/seeds/golden.txt`. A change that alters any of them must be named in the
//! changelog's Unreleased section (a `- **Seeds**` entry) before `UPDATE_GOLDEN=1` rewrites it.

use super::*;
use crate::engine::{blank_maze, middle_cell, stacked_blank};
use crate::golden::{check_golden, fnv};
use std::collections::BTreeMap;
use std::path::Path;

const SEEDS: [u32; 2] = [7, 1_234_567];

/// The maze as its file has it: cells, terrain, bridges and stairs.
fn hash_of(maze: &Maze) -> u64 {
    fnv(crate::file::maze_text(maze).as_bytes())
}

/// The maze `options` make on `blank` from its middle, toward the far corner when it needs a goal.
fn made(blank: &Maze, options: &GenerateOptions) -> Option<Maze> {
    let source = middle_cell(blank)?;
    let factory = blank.factory();
    let goal = (0..blank.rows())
        .rev()
        .flat_map(|row| (0..blank.cols()).rev().map(move |col| (row, col)))
        .find(|&(row, col)| blank.data[row][col] == BLOCK && (row, col) != (source.row, source.col))
        .and_then(|(row, col)| factory.at(row, col));
    let mut maze = blank.clone();
    generate_maze(&mut maze, &[source], goal, options);
    Some(maze)
}

#[test]
fn seeds_keep_their_mazes() {
    let mut found = BTreeMap::new();
    for shape in UnitShape::ALL {
        let blank = blank_maze(shape, 13, 13, 1.0);
        for &generator in GeneratorKind::value_variants() {
            if generator.refusal(&blank, 1).is_some() {
                continue;
            }
            for seed in SEEDS {
                let options = GenerateOptions {
                    seed,
                    ..generate_options(generator)
                };
                if let Some(maze) = made(&blank, &options) {
                    found.insert(format!("{shape} {generator} {seed}"), hash_of(&maze));
                }
            }
        }
    }
    // The finishing steps, on a square grid with a carving generator.
    let square = blank_maze(UnitShape::Square, 21, 21, 1.0);
    let base = || GenerateOptions {
        seed: SEEDS[0],
        ..generate_options(GeneratorKind::Dfs)
    };
    let steps: [(&str, Maze, GenerateOptions); 8] = [
        ("jumble", square.clone(), GenerateOptions { jumble_factor: 4, ..base() }),
        ("loops", square.clone(), GenerateOptions { max_extra_cycles: 5, ..base() }),
        ("braid", square.clone(), GenerateOptions { braid: 50, ..base() }),
        ("sparse", square.clone(), GenerateOptions { sparse: 30, ..base() }),
        ("terrain", square.clone(), GenerateOptions { terrain: 20, ..base() }),
        ("weave", square.clone(), GenerateOptions { weave: 40, ..base() }),
        (
            "floors",
            stacked_blank(UnitShape::Square, 9, 9, crate::maze::Wrap::None, 3, 1.0).unwrap(),
            GenerateOptions { stairs: 2, ..base() },
        ),
        ("wrap", stacked_blank(UnitShape::Square, 12, 12, crate::maze::Wrap::Both, 1, 1.0).unwrap(), base()),
    ];
    for (name, blank, options) in steps {
        let maze = made(&blank, &options).unwrap();
        found.insert(format!("step {name}"), hash_of(&maze));
    }
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/seeds/golden.txt");
    // A first file needs no note; a rewrite does.
    if std::env::var_os("UPDATE_GOLDEN").is_some() && path.exists() {
        let changelog = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("CHANGELOG.md")).unwrap();
        let unreleased = changelog.split("\n## ").nth(1).filter(|part| part.starts_with("Unreleased"));
        assert!(
            unreleased.is_some_and(|part| part.lines().any(|line| line.starts_with("- **Seeds**"))),
            "add a `- **Seeds**` entry to CHANGELOG.md under Unreleased naming the mazes that change, then rewrite {}",
            path.display()
        );
    }
    check_golden(&path, &found);
}
