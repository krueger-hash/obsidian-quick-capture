//! Loading, saving and watching settings.toml.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

use notify_debouncer_mini::{DebounceEventResult, new_debouncer, notify::RecursiveMode};
use qc_core::{Settings, ValidationSeverity};
use tauri::{AppHandle, Emitter, Manager};

use crate::state::AppState;
use crate::{strings, windows};

pub const SETTINGS_CHANGED_EVENT: &str = "settings-changed";

pub fn path() -> PathBuf {
    Settings::default_path()
}

/// Loads settings and treats validation *errors* as invalid too (a settings file without
/// usable Targets can't drive the Capture Window). Returns the file content alongside.
fn load_valid(path: &Path) -> Result<(Settings, String), String> {
    let content = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let settings = Settings::load(path).map_err(|e| e.to_string())?;
    if let Some(issue) = settings
        .validate()
        .into_iter()
        .find(|i| i.severity == ValidationSeverity::Error)
    {
        return Err(match issue.target {
            Some(target) => format!("Target \"{target}\": {}", issue.message),
            None => issue.message,
        });
    }
    Ok((settings, content))
}

/// Startup: `None` means "no usable settings" (Onboarding if the file doesn't exist,
/// otherwise a notification about the broken file).
pub fn load_initial(app: &AppHandle) -> Option<Settings> {
    let path = path();
    if !path.exists() {
        return None;
    }
    match load_valid(&path) {
        Ok((settings, content)) => {
            let state = app.state::<AppState>();
            *state.settings.lock().unwrap() = Some(settings.clone());
            *state.known_file_content.lock().unwrap() = Some(content);
            Some(settings)
        }
        Err(err) => {
            windows::notify(app, strings::notify_settings_invalid(&err));
            None
        }
    }
}

/// Explains why there are no settings when the user asks for a window that needs them.
pub fn report_unusable_settings(app: &AppHandle) {
    let path = path();
    if let Err(err) = load_valid(&path) {
        windows::notify(app, strings::notify_settings_invalid(&err));
    }
}

/// Saves via `Settings::save` and records the written content so the watcher ignores it.
pub fn save(app: &AppHandle, settings: &Settings) -> Result<(), String> {
    let path = path();
    settings.save(&path).map_err(|e| e.to_string())?;
    let state = app.state::<AppState>();
    *state.known_file_content.lock().unwrap() = std::fs::read_to_string(&path).ok();
    *state.settings.lock().unwrap() = Some(settings.clone());
    Ok(())
}

pub fn start_watching(app: &AppHandle) {
    let path = path();
    let Some(dir) = path.parent().map(Path::to_path_buf) else {
        return;
    };
    if let Err(err) = std::fs::create_dir_all(&dir) {
        log::warn!("can't create {}: {err}", dir.display());
        return;
    }
    let handle = app.clone();
    let file_name = path.file_name().map(|n| n.to_os_string());
    // Content we already notified about, so one broken save doesn't notify repeatedly.
    let last_reported = Mutex::new(None::<String>);
    let debouncer = new_debouncer(
        Duration::from_millis(400),
        move |result: DebounceEventResult| {
            let Ok(events) = result else { return };
            let relevant = events
                .iter()
                .any(|e| e.path.file_name().map(|n| n.to_os_string()) == file_name);
            if relevant {
                on_file_changed(&handle, &last_reported);
            }
        },
    );
    match debouncer {
        Ok(mut debouncer) => {
            if let Err(err) = debouncer.watcher().watch(&dir, RecursiveMode::NonRecursive) {
                log::warn!("can't watch {}: {err}", dir.display());
                return;
            }
            *app.state::<AppState>().watcher.lock().unwrap() = Some(debouncer);
        }
        Err(err) => log::warn!("can't create settings watcher: {err}"),
    }
}

fn on_file_changed(app: &AppHandle, last_reported: &Mutex<Option<String>>) {
    let path = path();
    // Deleted or mid-write: nothing to do; the next event brings the new content.
    let Ok(content) = std::fs::read_to_string(&path) else {
        return;
    };
    let state = app.state::<AppState>();
    if state.known_file_content.lock().unwrap().as_deref() == Some(content.as_str()) {
        return; // our own save (or no real change)
    }
    match load_valid(&path) {
        Ok((settings, content)) => {
            *last_reported.lock().unwrap() = None;
            *state.known_file_content.lock().unwrap() = Some(content);
            let old = state.settings.lock().unwrap().replace(settings.clone());
            windows::apply_runtime_settings(app, old.as_ref(), &settings);
            let _ = app.emit(SETTINGS_CHANGED_EVENT, ());
        }
        Err(err) => {
            let mut last = last_reported.lock().unwrap();
            if last.as_deref() != Some(content.as_str()) {
                *last = Some(content);
                windows::notify(app, strings::notify_settings_invalid(&err));
            }
        }
    }
}
