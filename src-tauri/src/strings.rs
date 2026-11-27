//! User-facing strings produced by the Rust side (tray menu, notifications, errors returned to
//! the UI). Window UI copy lives in `src/lib/i18n/en.ts`; keep these two files in sync when
//! adding a language.

pub const APP_NAME: &str = "Quick Capture";

pub const TRAY_TOOLTIP: &str = "Quick Capture";
pub const TRAY_NEW_CAPTURE: &str = "New capture";
pub const TRAY_SETTINGS: &str = "Settings…";
pub const TRAY_QUIT: &str = "Quit";

pub const WINDOW_SETTINGS_TITLE: &str = "Quick Capture – Settings";
pub const WINDOW_ONBOARDING_TITLE: &str = "Welcome to Quick Capture";

pub const HOTKEY_IN_USE: &str = "Already in use by another app";
pub const HOTKEY_INVALID: &str = "This key combination can't be used as a hotkey";

pub const NO_SETTINGS: &str = "Quick Capture isn't set up yet.";
pub const NO_UPDATE: &str = "No update available.";

pub const SETTINGS_HAVE_ERRORS: &str = "Fix the highlighted problems before saving.";

pub fn notify_hotkey_ready(hotkey: &str) -> (String, String) {
    (
        "Quick Capture is ready".to_string(),
        format!("Press {hotkey} anywhere to capture a thought."),
    )
}

pub fn notify_hotkey_unavailable(hotkey: &str) -> (String, String) {
    (
        "Capture Hotkey unavailable".to_string(),
        format!("{hotkey} is already in use by another app. Choose a different one in Settings."),
    )
}

pub fn notify_settings_invalid(error: &str) -> (String, String) {
    (
        "Settings file not applied".to_string(),
        format!("Keeping the previous settings. {error}"),
    )
}

pub fn notify_update_available(version: &str) -> (String, String) {
    (
        format!("Quick Capture {version} is available"),
        "Open Settings to install and restart.".to_string(),
    )
}
