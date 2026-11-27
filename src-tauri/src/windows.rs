//! Opening the app's windows, applying settings to the running app, notifications.

use qc_core::Settings;
use tauri::{AppHandle, Manager, Theme, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_autostart::ManagerExt as _;
use tauri_plugin_notification::NotificationExt;

use crate::state::current_settings;
use crate::{capture, hotkey, settings_store, strings};

pub const SETTINGS_LABEL: &str = "settings";
pub const ONBOARDING_LABEL: &str = "onboarding";

pub fn notify(app: &AppHandle, (title, body): (String, String)) {
    if let Err(err) = app.notification().builder().title(title).body(body).show() {
        log::warn!("couldn't show notification: {err}");
    }
}

/// Capture Hotkey / tray click / second launch.
pub fn open_capture_or_onboarding(app: &AppHandle) {
    if current_settings(app).is_some() {
        capture::show(app);
    } else if settings_store::path().exists() {
        settings_store::report_unusable_settings(app);
    } else {
        open_onboarding(app);
    }
}

fn focus_existing(app: &AppHandle, label: &str) -> bool {
    if let Some(window) = app.get_webview_window(label) {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
        return true;
    }
    false
}

pub fn open_settings(app: &AppHandle) {
    if current_settings(app).is_none() {
        open_capture_or_onboarding(app);
        return;
    }
    if focus_existing(app, SETTINGS_LABEL) {
        return;
    }
    let result =
        WebviewWindowBuilder::new(app, SETTINGS_LABEL, WebviewUrl::App("settings.html".into()))
            .title(strings::WINDOW_SETTINGS_TITLE)
            .inner_size(820.0, 640.0)
            .min_inner_size(680.0, 480.0)
            .theme(Some(Theme::Dark))
            .background_color(tauri::window::Color(24, 24, 27, 255))
            .center()
            .focused(true)
            .build();
    if let Err(err) = result {
        log::error!("couldn't open Settings: {err}");
    }
}

pub fn open_onboarding(app: &AppHandle) {
    if focus_existing(app, ONBOARDING_LABEL) {
        return;
    }
    let result = WebviewWindowBuilder::new(
        app,
        ONBOARDING_LABEL,
        WebviewUrl::App("onboarding.html".into()),
    )
    .title(strings::WINDOW_ONBOARDING_TITLE)
    .inner_size(600.0, 660.0)
    .min_inner_size(520.0, 560.0)
    .theme(Some(Theme::Dark))
    .background_color(tauri::window::Color(24, 24, 27, 255))
    .center()
    .focused(true)
    .build();
    if let Err(err) = result {
        log::error!("couldn't open Onboarding: {err}");
    }
}

/// Applies the parts of the settings that live outside the settings file: Capture Hotkey,
/// autostart and the Capture Window's always-on-top flag. `old == None` means startup.
pub fn apply_runtime_settings(app: &AppHandle, old: Option<&Settings>, new: &Settings) {
    if old.is_none_or(|o| o.hotkey != new.hotkey) {
        hotkey::register_or_notify(app, &new.hotkey);
    }
    if old.is_none_or(|o| o.autostart != new.autostart) {
        apply_autostart(app, new.autostart);
    }
    capture::set_always_on_top(app, new.always_on_top);
}

pub fn apply_autostart(app: &AppHandle, enabled: bool) {
    if cfg!(debug_assertions) {
        // Don't register development builds to start with Windows.
        log::info!("autostart = {enabled} (not applied in debug builds)");
        return;
    }
    let autostart = app.autolaunch();
    let result = if enabled {
        autostart.enable()
    } else if autostart.is_enabled().unwrap_or(false) {
        autostart.disable()
    } else {
        Ok(())
    };
    if let Err(err) = result {
        log::warn!("couldn't update autostart: {err}");
    }
}
