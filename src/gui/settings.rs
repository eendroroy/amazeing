//! What is remembered between runs: the window size, the listed folder, the theme, the language, and whether the
//! view panel and its Theme section are open.

use super::storage::SaveError;
use crate::file::write_bytes;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct Settings {
    pub(super) folder: Option<String>,
    pub(super) theme: Option<String>,
    pub(super) window: Option<[f32; 2]>,
    /// What the settings panel beside the maze showed; the tab's settings when never set.
    pub(super) panel: Option<Panel>,
    /// Whether the view settings were open in a panel of their own, in a window with room for two; closed when never set.
    pub(super) view_panel: Option<bool>,
    /// Whether the view panel's Theme section was open; open when never set.
    pub(super) themes_open: Option<bool>,
    /// Whether the app's icon follows the theme and the maze; it does when never set.
    pub(super) icon_follows: Option<bool>,
    /// How videos are recorded.
    pub(super) video: super::recorder::VideoSettings,
    /// The language shown, by its file's name in `assets/language`; English when never set or not there.
    pub(super) language: Option<String>,
    /// The best walk of each maze played, by its maze code.
    pub(super) best: std::collections::BTreeMap<String, super::play::Best>,
    /// How long the snake may grow, in cells; the default when never set.
    pub(super) snake_length: Option<u16>,
    /// The folder whose micromouse maps Mouse lists; one picked by the app when never set.
    pub(super) map_folder: Option<String>,
    /// Whether Mouse shows the map's text rather than the maze; it does not when never set.
    pub(super) mouse_text: Option<bool>,
    /// Whether the sides of rooms light up on Mouse as it first sees them; they do not when never set.
    pub(super) mouse_reveal: Option<bool>,
}

/// What the settings panel beside the maze showed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum Panel {
    Closed,
    /// The open tab's settings.
    Tab,
    View,
}

impl Settings {
    /// The remembered window size, if it is a usable one.
    pub(super) fn window(&self) -> Option<[f32; 2]> {
        self.window
            .filter(|size| size.iter().all(|&side| (200.0..=20_000.0).contains(&side)))
    }

    pub(super) fn icon_follows(&self) -> bool {
        self.icon_follows.unwrap_or(true)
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
pub(super) fn store(settings: &Settings) -> Result<(), SaveError> {
    let text = toml::to_string(settings).map_err(|e| SaveError::Encode(e.to_string()))?;
    crate::web::store(&text).map_err(SaveError::Browser)
}

/// Missing or damaged settings are simply the defaults.
pub(super) fn load(path: &Path) -> Settings {
    fs::read_to_string(path)
        .ok()
        .and_then(|text| toml::from_str(&text).ok())
        .unwrap_or_default()
}

pub(super) fn save(path: &Path, settings: &Settings) -> Result<(), SaveError> {
    let text = toml::to_string(settings).map_err(|e| SaveError::Encode(e.to_string()))?;
    path.parent()
        .map_or(Ok(()), fs::create_dir_all)
        .and_then(|()| write_bytes(path, text.as_bytes()))
        .map_err(|e| SaveError::save(path, &e))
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
            theme: Some("parchment-night".to_owned()),
            window: None,
            panel: Some(Panel::View),
            view_panel: Some(false),
            themes_open: Some(false),
            icon_follows: Some(false),
            video: Default::default(),
            language: Some("Bangla".to_owned()),
            best: [("hexagon;9x11;kruskal;seed=4".to_owned(), super::super::play::Best { seconds: 12.5, score: 0.75 })]
                .into(),
            snake_length: Some(42),
            map_folder: Some("maps".to_owned()),
            mouse_text: Some(true),
            mouse_reveal: Some(true),
        };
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
