#[cfg(not(target_arch = "wasm32"))]
use std::fs;
use std::path::{Path, PathBuf};

/// Where the file list starts when no maze was named, if it exists: the large mazes not built in.
const EXTRA_MAZES: &str = "contrib/maze";

/// The `.maze` files directly inside `folder`, sorted by name.
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn maze_files(folder: &Path) -> Result<Vec<PathBuf>, super::storage::SaveError> {
    let entries = fs::read_dir(folder).map_err(|e| super::storage::SaveError::List {
        folder: folder.to_owned(),
        error: e.to_string(),
    })?;
    let mut files: Vec<PathBuf> = entries
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter(|path| path.extension().is_some_and(|e| e == "maze") && path.is_file())
        .collect();
    files.sort();
    Ok(files)
}

pub(super) fn starting_folder(maze: Option<&Path>) -> PathBuf {
    match maze.and_then(Path::parent) {
        Some(parent) if !parent.as_os_str().is_empty() => parent.to_owned(),
        Some(_) => PathBuf::from("."),
        None if Path::new(EXTRA_MAZES).is_dir() => PathBuf::from(EXTRA_MAZES),
        None => PathBuf::from("."),
    }
}

/// A browser has no folders: the built-in samples are listed whatever the folder.
#[cfg(target_arch = "wasm32")]
pub(super) fn maze_files(_: &std::path::Path) -> Result<Vec<std::path::PathBuf>, super::storage::SaveError> {
    Ok(crate::samples::names().map(Into::into).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_maze_files_are_listed_in_order() {
        let folder = std::env::temp_dir().join(format!("amazeing-gui-list-{}", std::process::id()));
        fs::create_dir_all(folder.join("c.maze")).unwrap();
        for name in ["b.maze", "a.maze", "notes.txt"] {
            fs::write(folder.join(name), "square\n1").unwrap();
        }
        assert_eq!(maze_files(&folder).unwrap(), [folder.join("a.maze"), folder.join("b.maze")]);
        fs::remove_dir_all(&folder).unwrap();
        assert!(matches!(maze_files(&folder), Err(super::super::storage::SaveError::List { .. })));
        assert_eq!(starting_folder(Some(Path::new("a.maze"))), Path::new("."));
        assert_eq!(starting_folder(Some(Path::new("x/a.maze"))), Path::new("x"));
    }
}
