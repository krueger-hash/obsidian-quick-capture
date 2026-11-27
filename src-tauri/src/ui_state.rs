//! Non-setting UI state (Capture Window position) in `state.json` next to settings.toml, so
//! moving the window never rewrites settings.toml.

use std::path::PathBuf;

use qc_core::Settings;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

use crate::state::AppState;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct UiState {
    /// Last outer position of the Capture Window, in physical pixels.
    #[serde(default)]
    pub capture_position: Option<(i32, i32)>,
}

fn path() -> PathBuf {
    let settings_path = Settings::default_path();
    settings_path
        .parent()
        .map(|dir| dir.join("state.json"))
        .unwrap_or_else(|| PathBuf::from("state.json"))
}

impl UiState {
    pub fn load() -> Self {
        std::fs::read_to_string(path())
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    fn save(&self) {
        let path = path();
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        match serde_json::to_string_pretty(self) {
            Ok(json) => {
                if let Err(err) = std::fs::write(&path, json) {
                    log::warn!("couldn't write {}: {err}", path.display());
                }
            }
            Err(err) => log::warn!("couldn't serialize UI state: {err}"),
        }
    }
}

/// Writes state.json if anything changed since it was last written.
pub fn persist(app: &AppHandle) {
    let ui = app.state::<AppState>().ui.lock().unwrap().clone();
    if ui != UiState::load() {
        ui.save();
    }
}
