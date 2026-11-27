//! The Capture Hotkey (tauri-plugin-global-shortcut).

use std::str::FromStr;

use tauri::AppHandle;
use tauri::Manager;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

use crate::state::AppState;
use crate::{strings, windows};

fn parse(hotkey: &str) -> Result<Shortcut, String> {
    Shortcut::from_str(hotkey).map_err(|_| strings::HOTKEY_INVALID.to_string())
}

fn same(a: &str, b: &str) -> bool {
    matches!((parse(a), parse(b)), (Ok(x), Ok(y)) if x == y)
}

fn register_raw(app: &AppHandle, hotkey: &str) -> Result<(), String> {
    let shortcut = parse(hotkey)?;
    app.global_shortcut()
        .on_shortcut(shortcut, |app, _shortcut, event| {
            if event.state == ShortcutState::Pressed {
                windows::open_capture_or_onboarding(app);
            }
        })
        .map_err(|_| strings::HOTKEY_IN_USE.to_string())
}

fn unregister_raw(app: &AppHandle, hotkey: &str) {
    if let Ok(shortcut) = parse(hotkey) {
        let _ = app.global_shortcut().unregister(shortcut);
    }
}

/// Registers the hotkey from the settings; if that fails, tells the user via notification
/// (used at startup and when the settings file is changed by hand).
pub fn register_or_notify(app: &AppHandle, hotkey: &str) {
    if let Err(err) = change(app, hotkey) {
        log::warn!("can't register hotkey {hotkey}: {err}");
        windows::notify(app, strings::notify_hotkey_unavailable(hotkey));
    }
}

/// Registers `new` first; only if that works is the old one released. On failure the old
/// hotkey stays active and the error text is returned.
pub fn change(app: &AppHandle, new: &str) -> Result<(), String> {
    let state = app.state::<AppState>();
    let mut hk = state.hotkey.lock().unwrap();
    if let Some(current) = hk.current.as_deref()
        && same(current, new)
    {
        hk.current = Some(new.to_string());
        return Ok(());
    }
    if hk.paused {
        // While recording, nothing is registered; just remember the new one for `resume`.
        parse(new)?;
        check_free(app, new)?;
        hk.current = Some(new.to_string());
        return Ok(());
    }
    register_raw(app, new)?;
    if let Some(old) = hk.current.replace(new.to_string()) {
        unregister_raw(app, &old);
    }
    Ok(())
}

/// Can `hotkey` be registered? The app's own current hotkey counts as available.
pub fn check(app: &AppHandle, hotkey: &str) -> Result<(), String> {
    parse(hotkey)?;
    let state = app.state::<AppState>();
    let hk = state.hotkey.lock().unwrap();
    if let Some(current) = hk.current.as_deref()
        && same(current, hotkey)
    {
        return Ok(());
    }
    check_free(app, hotkey)
}

fn check_free(app: &AppHandle, hotkey: &str) -> Result<(), String> {
    let shortcut = parse(hotkey)?;
    app.global_shortcut()
        .register(shortcut)
        .map_err(|_| strings::HOTKEY_IN_USE.to_string())?;
    let _ = app.global_shortcut().unregister(shortcut);
    Ok(())
}

/// Temporarily releases the hotkey while Settings records a new one (otherwise pressing the
/// current combination would pop up the Capture Window instead of being recorded).
pub fn pause(app: &AppHandle) {
    let state = app.state::<AppState>();
    let mut hk = state.hotkey.lock().unwrap();
    if hk.paused {
        return;
    }
    if let Some(current) = hk.current.clone() {
        unregister_raw(app, &current);
    }
    hk.paused = true;
}

pub fn resume(app: &AppHandle) {
    let state = app.state::<AppState>();
    let mut hk = state.hotkey.lock().unwrap();
    if !hk.paused {
        return;
    }
    hk.paused = false;
    if let Some(current) = hk.current.clone()
        && register_raw(app, &current).is_err()
    {
        drop(hk);
        windows::notify(app, strings::notify_hotkey_unavailable(&current));
    }
}
