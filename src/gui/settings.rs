//! What is remembered between runs: the window size, the listed folder and the theme.

use crate::file::write_bytes;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct Settings {
    pub(super) folder: Option<String>,
    pub(super) theme: Option<String>,
    pub(super) window: Option<[f32; 2]>,
    /// Fewest seconds taken on each shared maze, by the key of its code.
    pub(super) best: BTreeMap<String, f64>,
}

impl Settings {
    /// The remembered window size, if it is a usable one.
    pub(super) fn window(&self) -> Option<[f32; 2]> {
        self.window
            .filter(|size| size.iter().all(|&side| (200.0..=20_000.0).contains(&side)))
    }

    /// Records a finishing time. Returns the best one, including this.
    pub(super) fn record(&mut self, key: &str, seconds: f64) -> f64 {
        let best = self.best.entry(key.to_owned()).or_insert(seconds);
        *best = best.min(seconds);
        *best
    }

    pub(super) fn set_window(&mut self, size: [f32; 2]) {
        self.window = Some(size);
    }
}

/// Beside the presets folder; none in a browser or without a home directory.
pub(super) fn path() -> Option<PathBuf> {
    Some(crate::gui::presets::folder()?.parent()?.join("settings.toml"))
}

/// A browser keeps its settings in its own storage.
#[cfg(target_arch = "wasm32")]
pub(super) fn load_stored() -> Settings {
    crate::web::stored()
        .and_then(|text| toml::from_str(&text).ok())
        .unwrap_or_default()
}

#[cfg(target_arch = "wasm32")]
pub(super) fn store(settings: &Settings) -> Result<(), String> {
    crate::web::store(&toml::to_string(settings).map_err(|e| e.to_string())?)
}

/// Missing or damaged settings are simply the defaults.
pub(super) fn load(path: &Path) -> Settings {
    fs::read_to_string(path)
        .ok()
        .and_then(|text| toml::from_str(&text).ok())
        .unwrap_or_default()
}

pub(super) fn save(path: &Path, settings: &Settings) -> Result<(), String> {
    let text = toml::to_string(settings).map_err(|e| e.to_string())?;
    path.parent()
        .map_or(Ok(()), fs::create_dir_all)
        .and_then(|()| write_bytes(path, text.as_bytes()))
        .map_err(|e| format!("could not save '{}': {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_round_trip_and_bad_files_mean_defaults() {
        let folder = std::env::temp_dir().join(format!("amazeing-settings-{}", std::process::id()));
        let file = folder.join("deeper/settings.toml");
        assert_eq!(load(&file), Settings::default());

        let mut settings = Settings {
            folder: Some("mazes".to_owned()),
            theme: Some("parchment".to_owned()),
            window: None,
            ..Default::default()
        };
        assert_eq!(settings.record("a", 9.5), 9.5);
        assert_eq!(settings.record("a", 12.0), 9.5);
        assert_eq!(settings.record("a", 7.0), 7.0);
        settings.set_window([900.0, 700.0]);
        save(&file, &settings).unwrap();
        assert_eq!(load(&file), settings);
        assert_eq!(load(&file).window(), Some([900.0, 700.0]));

        fs::write(&file, "theme = [").unwrap();
        assert_eq!(load(&file), Settings::default());
        for size in [[0.0, 700.0], [900.0, f32::NAN], [1e9, 1e9]] {
            settings.set_window(size);
            assert_eq!(settings.window(), None, "{size:?}");
        }
        fs::remove_dir_all(folder).unwrap();
    }
}
