//! Shared app state, managed by Tauri (`app.state::<AppState>()`).

use std::sync::Mutex;
use std::time::Instant;

use notify_debouncer_mini::Debouncer;
use notify_debouncer_mini::notify::RecommendedWatcher;
use qc_core::Settings;
use tauri::{AppHandle, Manager};

use crate::ui_state::UiState;

pub struct AppState {
    /// Last good settings. `None` until Onboarding has finished on first launch.
    pub settings: Mutex<Option<Settings>>,
    /// The settings.toml content the app itself last wrote or successfully loaded. Watcher
    /// events whose file content equals this are ignored (they're our own saves).
    pub known_file_content: Mutex<Option<String>>,
    /// The Capture Hotkey currently registered (or temporarily paused) by the app.
    pub hotkey: Mutex<HotkeyState>,
    /// An update found by the updater and not installed yet.
    pub pending_update: Mutex<Option<tauri_plugin_updater::Update>>,
    pub last_update_check: Mutex<Option<Instant>>,
    /// Non-setting UI state (Capture Window position), persisted to state.json.
    pub ui: Mutex<UiState>,
    /// Kept alive for as long as the app runs.
    pub watcher: Mutex<Option<Debouncer<RecommendedWatcher>>>,
}

#[derive(Default)]
pub struct HotkeyState {
    /// Accelerator string as stored in the settings, e.g. "Ctrl+Alt+N".
    pub current: Option<String>,
    /// True while Settings records a new hotkey (the old one is unregistered meanwhile).
    pub paused: bool,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            settings: Mutex::new(None),
            known_file_content: Mutex::new(None),
            hotkey: Mutex::new(HotkeyState::default()),
            pending_update: Mutex::new(None),
            last_update_check: Mutex::new(None),
            ui: Mutex::new(UiState::load()),
            watcher: Mutex::new(None),
        }
    }
}

pub fn current_settings(app: &AppHandle) -> Option<Settings> {
    app.state::<AppState>().settings.lock().unwrap().clone()
}
