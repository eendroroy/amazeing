#[cfg(not(target_arch = "wasm32"))]
use std::fs;
use std::path::{Path, PathBuf};

/// Where the file list starts when no maze was named, if it exists: the large mazes not built in.
const EXTRA_MAZES: &str = "contrib/maze";
/// Where the list of micromouse maps starts, if it exists: contest mazes downloaded beside the source.
const EXTRA_MAPS: &str = "contrib/mms";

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

/// The folder whose micromouse maps are listed when none was named: the downloaded ones, else that of the mazes.
pub(super) fn map_folder(mazes: &str) -> String {
    if Path::new(EXTRA_MAPS).is_dir() { EXTRA_MAPS } else { mazes }.to_owned()
}

/// The micromouse maps in `folder` and in the folders in it, sorted by name.
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn map_files(folder: &Path) -> Result<Vec<PathBuf>, super::storage::SaveError> {
    let entries = fs::read_dir(folder).map_err(|e| super::storage::SaveError::List {
        folder: folder.to_owned(),
        error: e.to_string(),
    })?;
    let mut files = vec![];
    for path in entries.filter_map(|entry| Some(entry.ok()?.path())) {
        if path.is_dir() {
            // One that cannot be read has nothing to list.
            let inside = fs::read_dir(&path).into_iter().flatten();
            files.extend(inside.filter_map(|entry| Some(entry.ok()?.path())));
        } else {
            files.push(path);
        }
    }
    files.retain(|path| crate::micromouse::is_map_path(path) && starts_as_map(path));
    files.sort();
    Ok(files)
}

/// Whether the file's first letters are those of a map; other text files are not listed.
#[cfg(not(target_arch = "wasm32"))]
fn starts_as_map(path: &Path) -> bool {
    use std::io::Read;
    let mut start = [0; 2];
    path.is_file()
        && fs::File::open(path).is_ok_and(|mut file| file.read_exact(&mut start).is_ok())
        && std::str::from_utf8(&start).is_ok_and(crate::micromouse::is_map)
}

/// A browser has no folders to list maps of.
#[cfg(target_arch = "wasm32")]
pub(super) fn map_files(_: &Path) -> Result<Vec<PathBuf>, super::storage::SaveError> {
    Ok(vec![])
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

    #[test]
    fn maps_are_listed_from_a_folder_and_those_in_it() {
        let folder = std::env::temp_dir().join(format!("amazeing-gui-maps-{}", std::process::id()));
        fs::create_dir_all(folder.join("classic/deeper")).unwrap();
        for name in ["b.txt", "classic/a.txt", "classic/deeper/c.txt", "d.maze"] {
            fs::write(folder.join(name), "+---+").unwrap();
        }
        fs::write(folder.join("notes.txt"), "a note").unwrap();
        fs::write(folder.join("empty.txt"), "").unwrap();
        assert_eq!(map_files(&folder).unwrap(), [folder.join("b.txt"), folder.join("classic/a.txt")]);
        fs::remove_dir_all(&folder).unwrap();
        assert!(map_files(&folder).is_err());
    }
}
