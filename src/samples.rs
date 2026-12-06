//! Sample mazes built into the program, so they are there wherever it is started from.

use std::path::Path;

macro_rules! samples {
    ($($name:literal),*) => {
        [$((concat!($name, ".maze"), include_str!(concat!("../assets/maze/", $name, ".maze")))),*]
    };
}

const SAMPLES: [(&str, &str); 5] = samples!(
    "002_031_031_square",
    "011_055_090_square",
    "018_050_070_hexagon",
    "022_081_041_octagon-square",
    "026_115_145_cairo"
);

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
        assert_eq!(text(Path::new("folder/002_031_031_square.maze")), text(Path::new("002_031_031_square.maze")));
        assert_eq!(text(Path::new("nothing.maze")), None);
    }
}
