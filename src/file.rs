use crate::maze::{BLOCK, Maze, MazeData, OPEN, Terrain, UnitShape, VOID};
use crate::micromouse;
use std::fmt::Write;
#[cfg(not(target_arch = "wasm32"))]
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::str::FromStr;

/// Open cells with terrain, as written in a file.
const MUD: i8 = 2;
const WATER: i8 = 3;

pub(crate) fn dump_maze_to_file(path: &Path, maze: &Maze) -> io::Result<()> {
    write_bytes(path, maze_text(maze).as_bytes())
}

/// Writes a whole file. A browser has no file system, so there it is offered as a download
/// under the path's file name.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn write_bytes(path: &Path, bytes: &[u8]) -> io::Result<()> {
    write_atomically(path, |temporary| {
        let mut file = fs::File::create(temporary)?;
        io::Write::write_all(&mut file, bytes)?;
        file.sync_all()
    })
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn write_bytes(path: &Path, bytes: &[u8]) -> io::Result<()> {
    crate::web::download(path, bytes).map_err(|error| io::Error::other(error.to_string()))
}

/// Writes to a temporary file next to `path`, then renames it into place, so a failed write
/// leaves any existing file untouched.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn write_atomically(path: &Path, write: impl FnOnce(&Path) -> io::Result<()>) -> io::Result<()> {
    let mut temporary = path.as_os_str().to_owned();
    temporary.push(format!(".{}.tmp", std::process::id()));
    let temporary = PathBuf::from(temporary);

    let saved = write(&temporary).and_then(|()| fs::rename(&temporary, path));
    if saved.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    saved
}

/// The contents of a maze file.
pub(crate) fn maze_text(maze: &Maze) -> String {
    let mut text = maze.unit_shape.to_string();
    for (key, value) in &maze.settings {
        let _ = write!(text, " {key}={value}");
    }
    if let Some(crossings) = maze.crossings_text() {
        let _ = write!(text, " {}={crossings}", crate::maze::weave::WEAVE_KEY);
    }
    if let Some(stairs) = maze.stairs_text() {
        let _ = write!(text, " {}={stairs}", crate::maze::floors::STAIRS_KEY);
    }
    text.push('\n');
    let node_factory = maze.factory();

    for r in 0..maze.rows() {
        for c in 0..maze.cols() {
            if let Some(node) = node_factory.at(r, c) {
                let value = match maze.terrain(r, c) {
                    Terrain::Plain => maze[node],
                    Terrain::Mud => MUD,
                    Terrain::Water => WATER,
                };
                let separator = if c < maze.cols() - 1 { " " } else { "" };
                let _ = write!(text, "{value: >2}{separator}");
            }
        }
        if r < maze.rows() - 1 {
            text.push('\n');
        }
    }
    text
}

#[cfg(not(target_arch = "wasm32"))]
fn read_text(path: &Path) -> io::Result<String> {
    fs::read_to_string(path)
}

/// In a browser only the built-in sample mazes can be read by name.
#[cfg(target_arch = "wasm32")]
fn read_text(path: &Path) -> io::Result<String> {
    crate::samples::text(path)
        .map(str::to_owned)
        .ok_or_else(|| io::Error::from(io::ErrorKind::NotFound))
}

/// Reads a maze file, describing what is wrong with it when it cannot be used.
pub(crate) fn load_maze_from_file(path: &Path) -> Result<Maze, FileError> {
    let file_data = read_text(path).map_err(|error| FileError::Read {
        path: path.to_owned(),
        error: error.to_string(),
    })?;
    parse_maze(&file_data).map_err(|error| FileError::Invalid {
        path: path.to_owned(),
        error: Box::new(error),
    })
}

/// What is wrong with a maze file; the window words it in the language shown.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum FileError {
    /// The file could not be read.
    Read { path: PathBuf, error: String },
    /// The file was read but holds no maze.
    Invalid { path: PathBuf, error: Box<FileError> },
    /// Not one line.
    Empty,
    /// The first line names no shape.
    UnknownShape(String),
    /// A word on the first line that is not `name=value`.
    Setting(String),
    /// A cell that is not -1, 0, 1, 2 or 3, on a line counted from 1.
    Cell { line: usize, token: String },
    /// A row unlike the first in length.
    RowLength { line: usize, expected: usize, found: usize },
    /// A shape and no rows.
    NoRows,
    /// A line of a micromouse map that is not as long as its first line should be.
    MapWidth { line: usize, expected: usize, found: usize },
    /// A micromouse map that ends, on this line, before its bottom wall.
    MapCut { line: usize },
    /// A micromouse map whose outer wall is open on this line.
    MapGap { line: usize },
}

/// The outlines a first line named in files from 0.7 and before.
const OLD_OUTLINES: [&str; 4] = ["triangle", "rectangle", "hexagon", "circle"];

/// Reads a maze file, or a micromouse map, told apart by the first line.
pub(crate) fn parse_maze(file_data: &str) -> Result<Maze, FileError> {
    if micromouse::is_map(file_data) {
        return micromouse::parse_map(file_data);
    }
    let mut lines = file_data.lines().enumerate().peekable();
    let (_, mut header) = lines.next().ok_or(FileError::Empty)?;
    // Files from 0.7 and before name the maze's outline on a line of its own before the shape;
    // the cells already hold it.
    if OLD_OUTLINES.contains(&header.trim())
        && let Some(&(_, shape)) = lines.peek()
        && UnitShape::from_str(shape.trim()).is_ok()
    {
        header = shape;
        lines.next();
    }
    // The shape, then any settings of it.
    let mut words = header.split_whitespace();
    let shape = words.next().unwrap_or_default();
    let unit_shape = UnitShape::from_str(shape).map_err(|_| FileError::UnknownShape(shape.to_owned()))?;
    let settings = words
        .map(|word| match word.split_once('=') {
            Some((key, value)) if !key.is_empty() => Ok((key.to_owned(), value.to_owned())),
            _ => Err(FileError::Setting(word.to_owned())),
        })
        .collect::<Result<_, _>>()?;

    let mut data = MazeData::new();
    let mut terrain = vec![];
    for (index, line) in lines.filter(|(_, line)| !line.trim().is_empty()) {
        let number = index + 1;
        let row = line
            .split_whitespace()
            .enumerate()
            .map(|(col, token)| match token.parse::<i8>() {
                Ok(value @ (VOID | BLOCK | OPEN)) => Ok(value),
                Ok(value @ (MUD | WATER)) => {
                    let kind = if value == MUD { Terrain::Mud } else { Terrain::Water };
                    terrain.push((data.len(), col, kind));
                    Ok(OPEN)
                }
                _ => Err(FileError::Cell {
                    line: number,
                    token: token.to_owned(),
                }),
            })
            .collect::<Result<Vec<_>, _>>()?;
        if let Some(first) = data.first()
            && first.len() != row.len()
        {
            return Err(FileError::RowLength {
                line: number,
                expected: first.len(),
                found: row.len(),
            });
        }
        data.push(row);
    }

    if data.is_empty() {
        return Err(FileError::NoRows);
    }
    let mut maze = Maze::from(unit_shape, data);
    maze.settings = settings;
    // Bridges live beside the cells, as terrain does; the setting is only how the file keeps them.
    if let Some(crossings) = maze.settings.remove(crate::maze::weave::WEAVE_KEY) {
        maze.read_crossings(&crossings);
    }
    if let Some(stairs) = maze.settings.remove(crate::maze::floors::STAIRS_KEY) {
        maze.read_stairs(&stairs);
    }
    for (row, col, kind) in terrain {
        maze.set_terrain(row, col, kind);
    }
    Ok(maze)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maze::{Maze, NodeFactory, OPEN, Terrain, UnitShape, VOID};

    fn temp_path(name: &str) -> std::path::PathBuf {
        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("{name}_{ts}.maze"))
    }

    #[test]
    fn dump_and_load_roundtrip_preserves_maze() {
        let mut maze = Maze::new(UnitShape::Square, 2, 3, VOID);
        let f = NodeFactory::new(2, 3);
        maze[f.at(0, 0).unwrap()] = OPEN;
        maze[f.at(1, 2).unwrap()] = OPEN;

        let path = temp_path("amazeing_roundtrip");
        dump_maze_to_file(&path, &maze).unwrap();
        let loaded = load_maze_from_file(&path).unwrap();

        assert_eq!(loaded.unit_shape, maze.unit_shape);
        assert_eq!(loaded.data, maze.data);

        let _ = fs::remove_file(path);
    }

    #[test]
    fn terrain_is_written_as_2_and_3_and_read_back() {
        let maze = parse_maze("square\n 1  2  3\n 0 -1  1\n").unwrap();
        assert_eq!(maze.data, [[1, 1, 1], [0, -1, 1]]);
        assert_eq!(
            [maze.terrain(0, 0), maze.terrain(0, 1), maze.terrain(0, 2)],
            [Terrain::Plain, Terrain::Mud, Terrain::Water]
        );
        let path = temp_path("amazeing_terrain");
        dump_maze_to_file(&path, &maze).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "square\n 1  2  3\n 0 -1  1");
        let _ = fs::remove_file(path);
        assert!(parse_maze("square\n 4\n").is_err());
    }

    #[test]
    fn settings_beside_the_shape_are_kept() {
        let text = "square seed=7 source=middle\n 1  0";
        let maze = parse_maze(text).unwrap();
        assert_eq!(maze.settings.get("seed").map(String::as_str), Some("7"));
        assert_eq!(maze_text(&maze), text);
        assert!(parse_maze("square\n 1").unwrap().settings.is_empty());
        for bad in ["square seed\n 1", "square =7\n 1"] {
            assert!(matches!(parse_maze(bad), Err(FileError::Setting(_))), "{bad}");
        }
    }

    #[test]
    fn failed_save_reports_error_and_keeps_the_target() {
        let target = temp_path("amazeing_unsavable");
        fs::create_dir(&target).unwrap();
        fs::write(target.join("keep"), "data").unwrap();

        assert!(dump_maze_to_file(&target, &Maze::new(UnitShape::Square, 1, 1, OPEN)).is_err());
        assert_eq!(fs::read_to_string(target.join("keep")).unwrap(), "data");
        let mut temporary = target.clone().into_os_string();
        temporary.push(format!(".{}.tmp", std::process::id()));
        assert!(!Path::new(&temporary).exists());

        fs::remove_dir_all(target).unwrap();
    }

    #[test]
    fn load_reports_missing_file() {
        let path = temp_path("amazeing_missing");
        let error = load_maze_from_file(&path).unwrap_err();
        assert!(matches!(error, FileError::Read { .. }), "{error:?}");
    }

    #[test]
    fn parse_rejects_malformed_mazes() {
        let cell = |line, token: &str| FileError::Cell { line, token: token.to_owned() };
        for (contents, expected) in [
            ("", FileError::Empty),
            ("circle\n1", FileError::UnknownShape("circle".to_owned())),
            ("square x\n1", FileError::Setting("x".to_owned())),
            ("square\n\n", FileError::NoRows),
            ("square\n1 x", cell(2, "x")),
            ("square\n1 4", cell(2, "4")),
            ("square\n1 0\n\n1", FileError::RowLength { line: 4, expected: 2, found: 1 }),
        ] {
            assert_eq!(parse_maze(contents).unwrap_err(), expected, "{contents:?}");
        }
    }

    /// Files are named `tier-shape-kind-ROWSxCOLS.maze` in `assets/maze/`, and `shape-kind-ROWSxCOLS.maze` in
    /// `contrib/maze/`.
    #[test]
    fn every_bundled_maze_loads_and_is_named_for_its_shape_and_size() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut seen = 0;
        for (directory, tiered) in [(root.join("assets/maze"), true), (root.join("contrib/maze"), false)] {
            for entry in fs::read_dir(directory).unwrap() {
                let path = entry.unwrap().path();
                // The folder may also hold files such as `.DS_Store`.
                if path.extension().is_none_or(|extension| extension != "maze") {
                    continue;
                }
                let maze = load_maze_from_file(&path).unwrap();
                let name = path.file_stem().unwrap().to_str().unwrap();
                let size = format!("-{}x{}", maze.rows(), maze.cols());
                assert!(name.ends_with(&size), "{name}: the grid is {size}");
                let shape = maze.unit_shape.to_string();
                let rest = if tiered {
                    let (tier, rest) = name.split_once('-').unwrap();
                    assert!(["demo", "small", "medium", "large"].contains(&tier), "{name}: unknown tier");
                    rest
                } else {
                    name
                };
                assert!(rest.starts_with(&format!("{shape}-")), "{name}: the shape is {shape}");
                seen += 1;
            }
        }
        assert!(seen > 20, "{seen}");
    }
}
