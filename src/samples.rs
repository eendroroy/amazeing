//! Sample mazes built into the program, so they are there wherever it is started from: every
//! `.maze` file in `assets/maze/included`, by tier (demo, small, medium, large), then name.

use std::path::Path;

// `SAMPLES`, written by `build.rs`.
include!(concat!(env!("OUT_DIR"), "/samples.rs"));

/// The file names of the samples.
pub(crate) fn names() -> impl Iterator<Item = &'static str> {
    SAMPLES.iter().map(|(name, _)| *name)
}

/// The contents of the sample with the file name of `path`.
pub(crate) fn text(path: &Path) -> Option<&'static str> {
    let wanted = path.file_name()?.to_str()?;
    SAMPLES.iter().find(|(name, _)| *name == wanted).map(|(_, text)| *text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::file::parse_maze;

    #[test]
    fn every_sample_is_a_maze() {
        for name in names() {
            assert!(parse_maze(text(Path::new(name)).unwrap()).is_ok(), "{name}");
        }
        let sample = text(Path::new("demo-square-ring-5x5.maze"));
        assert!(sample.is_some());
        assert_eq!(text(Path::new("folder/demo-square-ring-5x5.maze")), sample);
        assert_eq!(text(Path::new("nothing.maze")), None);
    }

    #[test]
    fn every_maze_in_the_folder_is_a_sample_in_tier_order() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/maze/included");
        let mut files: Vec<String> = std::fs::read_dir(folder)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.is_file() && path.extension().is_some_and(|e| e == "maze"))
            .map(|path| path.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        let mut listed: Vec<&str> = names().collect();
        let tiers: Vec<&str> = listed.iter().map(|name| name.split('-').next().unwrap()).collect();
        let mut sorted = tiers.clone();
        sorted.sort_by_key(|tier| ["demo", "small", "medium", "large"].iter().position(|t| t == tier));
        assert_eq!(tiers, sorted);
        files.sort();
        listed.sort();
        assert_eq!(listed, files);
    }

    /// `assets/maze/README.md` gives each sample's first and last open cells as its start and goal, and
    /// names with these kinds promise more than one route between them; the rest have one.
    #[test]
    fn samples_with_loops_have_several_routes_between_their_ends() {
        use crate::maze::{NodeFactory, OPEN};
        const LOOPED: [&str; 6] = ["braided", "loops", "terrain", "ring", "spiral", "corridors"];
        let mut tiers = std::collections::BTreeSet::new();
        for name in names() {
            let maze = parse_maze(text(Path::new(name)).unwrap()).unwrap();
            let factory = NodeFactory::new(maze.rows(), maze.cols());
            let open: Vec<_> = (0..maze.rows() * maze.cols())
                .filter_map(|i| factory.at(i / maze.cols(), i % maze.cols()))
                .filter(|&node| maze[node] == OPEN)
                .collect();
            let routes = crate::maze::cycles::count_routes(&maze, open[0], open[open.len() - 1], 2);
            let looped = LOOPED.iter().any(|kind| name.contains(&format!("-{kind}-")));
            assert_eq!(routes > 1, looped, "{name}: {routes} routes");
            if looped {
                tiers.insert(name.split('-').next().unwrap());
            }
        }
        assert_eq!(tiers.len(), 4, "every tier has a maze with several routes: {tiers:?}");
    }
}
