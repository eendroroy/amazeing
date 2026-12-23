//! What each fuzz target in `tools/fuzz/` runs on its bytes: whatever they are, reading them gives a value or an error,
//! never a panic, and what was read holds together. Tests run the same on the seeds in `tools/fuzz/seeds/`.

use crate::cli::ColorScheme;
use crate::engine::{apply_mask, blank_maze, decode_mask};
use crate::file::{maze_text, parse_maze};
use crate::maze::{Topology, UnitShape};

/// The most rows, columns or cells of a grid laid out here, so that one input takes milliseconds.
const MOST_SIDE: usize = 40;
const MOST_CELLS: usize = MOST_SIDE * MOST_SIDE;

/// Reads a maze file; one that opens is written, read back and laid out.
pub fn maze_file(data: &[u8]) {
    let Ok(text) = std::str::from_utf8(data) else { return };
    let maze = match parse_maze(text) {
        Ok(maze) => maze,
        Err(error) => {
            assert!(!error.to_string().is_empty());
            return;
        }
    };
    let written = maze_text(&maze);
    let back = parse_maze(&written).expect("a written maze opens again");
    assert_eq!(maze_text(&back), written, "a maze reads back as it was written");
    if let Some(map) = crate::micromouse::map_text(&maze) {
        let back = parse_maze(&map).expect("a written micromouse map opens again");
        assert_eq!(crate::micromouse::map_text(&back), Some(map), "a map reads back as it was written");
    }
    let cells = maze.rows() * maze.cols();
    if cells > MOST_CELLS {
        return;
    }
    let (_, polygons) = maze.grid().layout(1.0);
    assert_eq!(polygons.len(), cells);
    let factory = maze.factory();
    for node in (0..cells).filter_map(|cell| factory.at(cell / maze.cols(), cell % maze.cols())) {
        for next in node.neighbours_open_iter(&maze, &maze.unit_shape) {
            assert!(next.row < maze.rows() && next.col < maze.cols());
        }
    }
}

/// Reads a maze code. Codes for large grids are left out: they are slow to lay out, and read as small ones do.
pub fn maze_code(data: &[u8]) {
    let Ok(text) = std::str::from_utf8(data) else { return };
    let size = text.split(';').map(str::trim).filter(|word| !word.is_empty()).nth(1);
    let sides = size.unwrap_or_default().split(['x', 'X', '×']);
    if sides.filter_map(|side| side.parse::<usize>().ok()).any(|side| side > MOST_SIDE) {
        return;
    }
    if let Err(words) = crate::gui::maze_code::check(text) {
        assert!(!words.is_empty());
    }
}

/// Reads a theme file, and works out what the pickers show of it.
pub fn theme(data: &[u8]) {
    let Ok(text) = std::str::from_utf8(data) else { return };
    if let Ok(scheme) = ColorScheme::parse(text) {
        let _ = (scheme.name_key(), scheme.category(), crate::gui::accent_hex(&scheme));
    }
}

/// Reads a picture that maps out a maze, and cuts a small grid to it.
pub fn map_picture(data: &[u8]) {
    if let Ok(picture) = decode_mask(data) {
        let mut maze = blank_maze(UnitShape::Square, 12, 12, 1.0);
        let _ = apply_mask(&mut maze, &picture);
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    /// Runs `target` on each file of `folder`, whole, cut short at every place and with every byte changed.
    fn replay(folder: &str, target: fn(&[u8])) {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join(folder);
        let mut count = 0;
        for entry in std::fs::read_dir(&folder).unwrap() {
            let data = std::fs::read(entry.unwrap().path()).unwrap();
            count += 1;
            target(&data);
            for at in 0..data.len() {
                target(&data[..at]);
                let mut changed = data.clone();
                changed[at] ^= 1 << (at % 8);
                target(&changed);
            }
        }
        assert!(count > 0, "no seeds in {}", folder.display());
    }

    #[test]
    fn fuzz_seeds_of_maze_files_are_read_or_refused() {
        replay("tools/fuzz/seeds/maze_file", super::maze_file);
    }

    #[test]
    fn fuzz_seeds_of_maze_codes_are_read_or_refused() {
        replay("tools/fuzz/seeds/maze_code", super::maze_code);
    }

    #[test]
    fn fuzz_seeds_of_themes_are_read_or_refused() {
        replay("tools/fuzz/seeds/theme", super::theme);
    }

    #[test]
    fn fuzz_seeds_of_map_pictures_are_read_or_refused() {
        replay("tools/fuzz/seeds/map_picture", super::map_picture);
    }
}
