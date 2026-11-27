//! Update checks (tauri-plugin-updater). Never installs silently: a found update is announced
//! by notification and a banner in Settings; the user clicks "Install & restart".

use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_updater::UpdaterExt;

use crate::state::{AppState, current_settings};
use crate::{strings, windows};

pub const UPDATE_AVAILABLE_EVENT: &str = "update-available";
const CHECK_INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);
const LOOP_TICK: Duration = Duration::from_secs(30 * 60);
const STARTUP_DELAY: Duration = Duration::from_secs(5);

#[derive(Debug, Clone, Serialize)]
pub struct UpdateInfo {
    pub version: String,
    pub notes: Option<String>,
}

pub fn start_background_checks(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(STARTUP_DELAY);
        loop {
            let enabled = current_settings(&app).is_some_and(|s| s.check_updates);
            let due = app
                .state::<AppState>()
                .last_update_check
                .lock()
                .unwrap()
                .is_none_or(|t| t.elapsed() >= CHECK_INTERVAL);
            if enabled
                && due
                && let Err(err) = tauri::async_runtime::block_on(check(&app))
            {
                log::warn!("update check failed: {err}");
            }
            std::thread::sleep(LOOP_TICK);
        }
    });
}

pub fn pending(app: &AppHandle) -> Option<UpdateInfo> {
    app.state::<AppState>()
        .pending_update
        .lock()
        .unwrap()
        .as_ref()
        .map(|u| UpdateInfo {
            version: u.version.clone(),
            notes: u.body.clone(),
        })
}

/// Checks now. A newly found version is announced once (notification + event).
pub async fn check(app: &AppHandle) -> Result<Option<UpdateInfo>, String> {
    let state = app.state::<AppState>();
    *state.last_update_check.lock().unwrap() = Some(Instant::now());
    let update = app
        .updater()
        .map_err(|e| e.to_string())?
        .check()
        .await
        .map_err(|e| e.to_string())?;
    let Some(update) = update else {
        return Ok(None);
    };
    let info = UpdateInfo {
        version: update.version.clone(),
        notes: update.body.clone(),
    };
    let is_new = {
        let mut pending = state.pending_update.lock().unwrap();
        let is_new = pending.as_ref().is_none_or(|p| p.version != update.version);
        *pending = Some(update);
        is_new
    };
    if is_new {
        windows::notify(app, strings::notify_update_available(&info.version));
        let _ = app.emit(UPDATE_AVAILABLE_EVENT, info.clone());
    }
    Ok(Some(info))
}

/// Downloads and installs the pending update, then relaunches. On Windows the installer
/// itself closes and restarts the app; `restart` is the fallback.
pub async fn install(app: &AppHandle) -> Result<(), String> {
    let update = app
        .state::<AppState>()
        .pending_update
        .lock()
        .unwrap()
        .clone();
    let Some(update) = update else {
        return Err(strings::NO_UPDATE.to_string());
    };
    update
        .download_and_install(|_, _| {}, || {})
        .await
        .map_err(|e| e.to_string())?;
    crate::ui_state::persist(app);
    app.restart();
}
