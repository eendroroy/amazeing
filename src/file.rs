use crate::maze::{BLOCK, Maze, MazeData, NodeFactory, OPEN, UnitShape, VOID};
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::str::FromStr;

pub(crate) fn dump_maze_to_file(path: &Path, maze: &Maze) -> io::Result<()> {
    write_atomically(path, |temporary| write_maze(temporary, maze))
}

/// Writes to a temporary file next to `path`, then renames it into place, so a failed write
/// leaves any existing file untouched.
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

fn write_maze(path: &Path, maze: &Maze) -> io::Result<()> {
    let mut file = File::create(path)?;

    writeln!(file, "{}", maze.unit_shape)?;

    let node_factory = NodeFactory::new(maze.rows(), maze.cols());

    for r in 0..maze.rows() {
        for c in 0..maze.cols() {
            if let Some(node) = node_factory.at(r, c) {
                write!(file, "{: >2}", maze[node])?;
                if c < maze.cols() - 1 {
                    write!(file, " ")?;
                }
            }
        }
        if r < maze.rows() - 1 {
            writeln!(file)?;
        }
    }
    file.sync_all()
}

/// Reads a maze file, describing what is wrong with it when it cannot be used.
pub(crate) fn load_maze_from_file(path: &Path) -> Result<Maze, String> {
    let file_data =
        fs::read_to_string(path).map_err(|e| format!("could not read maze file '{}': {e}", path.display()))?;
    parse_maze(&file_data).map_err(|e| format!("invalid maze file '{}': {e}", path.display()))
}

fn parse_maze(file_data: &str) -> Result<Maze, String> {
    let mut lines = file_data.lines().enumerate();
    let (_, shape) = lines.next().ok_or("the file is empty")?;
    let unit_shape = UnitShape::from_str(shape.trim())?;

    let mut data = MazeData::new();
    for (index, line) in lines.filter(|(_, line)| !line.trim().is_empty()) {
        let number = index + 1;
        let row = line
            .split_whitespace()
            .map(|token| match token.parse::<i8>() {
                Ok(value @ (VOID | BLOCK | OPEN)) => Ok(value),
                _ => Err(format!("line {number}: invalid cell value '{token}', expected -1, 0 or 1")),
            })
            .collect::<Result<Vec<_>, _>>()?;
        if let Some(first) = data.first()
            && first.len() != row.len()
        {
            return Err(format!("line {number}: expected {} cells, found {}", first.len(), row.len()));
        }
        data.push(row);
    }

    if data.is_empty() {
        return Err("the file has no maze rows".to_owned());
    }
    Ok(Maze::from(unit_shape, data))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maze::{Maze, NodeFactory, OPEN, UnitShape, VOID};

    fn temp_path(name: &str) -> std::path::PathBuf {
        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("{}_{}.maze", name, ts))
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
        assert!(error.contains("could not read maze file"), "{error}");
    }

    #[test]
    fn parse_rejects_malformed_mazes() {
        for (contents, expected) in [
            ("", "the file is empty"),
            ("circle\n1", "Unrecognized UnitShape"),
            ("square\n\n", "no maze rows"),
            ("square\n1 x", "line 2: invalid cell value 'x'"),
            ("square\n1 2", "line 2: invalid cell value '2'"),
            ("square\n1 0\n\n1", "line 4: expected 2 cells, found 1"),
        ] {
            let error = parse_maze(contents).unwrap_err();
            assert!(error.contains(expected), "{contents:?}: {error}");
        }
    }

    #[test]
    fn every_bundled_maze_loads() {
        let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/maze");
        for entry in fs::read_dir(directory).unwrap() {
            load_maze_from_file(&entry.unwrap().path()).unwrap();
        }
    }
}
