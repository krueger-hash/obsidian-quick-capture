//! The Capture Window: created once at startup (hidden), then only shown and hidden.

use tauri::{
    AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};

use crate::state::{AppState, current_settings};
use crate::ui_state;

pub const LABEL: &str = "capture";
/// Sent to the Capture Window right before it is shown / brought to front.
pub const OPEN_EVENT: &str = "capture-open";

/// Logical size. The panel itself is 520 px wide; the transparent margin around it leaves
/// room for the CSS drop shadow. The height is adjusted by the page to fit its content.
const WIDTH: f64 = 520.0 + 2.0 * MARGIN;
const INITIAL_HEIGHT: f64 = 230.0;
const MARGIN: f64 = 18.0;

pub fn create_window(app: &AppHandle) -> tauri::Result<()> {
    let always_on_top = current_settings(app).is_none_or(|s| s.always_on_top);
    WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("capture.html".into()))
        .title(crate::strings::APP_NAME)
        .inner_size(WIDTH, INITIAL_HEIGHT)
        .decorations(false)
        .transparent(true)
        // The native shadow of an undecorated window outlines the full (transparent)
        // rectangle; the page draws its own rounded shadow instead.
        .shadow(false)
        .resizable(false)
        .maximizable(false)
        .minimizable(false)
        .skip_taskbar(true)
        .always_on_top(always_on_top)
        .visible(false)
        .focused(false)
        .build()?;
    Ok(())
}

#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct OpenPayload {
    /// True if the window was hidden: the page resets to an empty Capture + Default Target.
    was_hidden: bool,
}

/// Capture Hotkey semantics: hidden → show + focus; visible → bring to front + focus.
/// Never toggles closed, never creates a second window.
pub fn show(app: &AppHandle) {
    let Some(window) = app.get_webview_window(LABEL) else {
        return;
    };
    let was_hidden = !window.is_visible().unwrap_or(false);
    let _ = window.emit(OPEN_EVENT, OpenPayload { was_hidden });
    if was_hidden {
        place(app, &window);
        let _ = window.show();
    }
    let _ = window.unminimize();
    let _ = window.set_focus();
}

pub fn hide(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(LABEL) {
        let _ = window.hide();
    }
    ui_state::persist(app);
}

pub fn set_always_on_top(app: &AppHandle, on: bool) {
    if let Some(window) = app.get_webview_window(LABEL) {
        let _ = window.set_always_on_top(on);
    }
}

pub fn remember_position(app: &AppHandle, pos: PhysicalPosition<i32>) {
    // Minimized windows report (-32000, -32000) on Windows.
    if pos.x <= -30000 || pos.y <= -30000 {
        return;
    }
    let Some(window) = app.get_webview_window(LABEL) else {
        return;
    };
    if !window.is_visible().unwrap_or(false) {
        return;
    }
    app.state::<AppState>().ui.lock().unwrap().capture_position = Some((pos.x, pos.y));
}

/// Restores the remembered position if it's still on a connected monitor, else centers the
/// window on the monitor under the mouse cursor.
fn place(app: &AppHandle, window: &WebviewWindow) {
    let size = window
        .outer_size()
        .unwrap_or(PhysicalSize::new(WIDTH as u32, INITIAL_HEIGHT as u32));
    let saved = app.state::<AppState>().ui.lock().unwrap().capture_position;
    if let Some((x, y)) = saved
        && is_on_screen(app, window, x, y, size)
    {
        let _ = window.set_position(PhysicalPosition::new(x, y));
        return;
    }
    center_on_cursor_monitor(app, window, size);
}

fn is_on_screen(
    app: &AppHandle,
    window: &WebviewWindow,
    x: i32,
    y: i32,
    size: PhysicalSize<u32>,
) -> bool {
    let scale = window.scale_factor().unwrap_or(1.0);
    let margin = (MARGIN * scale) as i32;
    // The visible top strip of the panel (where it's dragged) must be on some monitor.
    let (left, right) = (x + margin, x + size.width as i32 - margin);
    let (top, bottom) = (y + margin, y + margin + (24.0 * scale) as i32);
    let Ok(monitors) = app.available_monitors() else {
        return false;
    };
    monitors.iter().any(|m| {
        let area = m.work_area();
        let (ml, mt) = (area.position.x, area.position.y);
        let (mr, mb) = (ml + area.size.width as i32, mt + area.size.height as i32);
        // At least 80 px of the strip horizontally, and the whole strip vertically.
        right.min(mr) - left.max(ml) >= 80 && top >= mt && bottom <= mb
    })
}

fn center_on_cursor_monitor(app: &AppHandle, window: &WebviewWindow, size: PhysicalSize<u32>) {
    let monitor = app
        .cursor_position()
        .ok()
        .and_then(|c| app.monitor_from_point(c.x, c.y).ok().flatten())
        .or_else(|| app.primary_monitor().ok().flatten());
    let Some(monitor) = monitor else {
        let _ = window.center();
        return;
    };
    let area = monitor.work_area();
    let x = area.position.x + (area.size.width as i32 - size.width as i32) / 2;
    let y = area.position.y + (area.size.height as i32 - size.height as i32) / 2;
    let _ = window.set_position(PhysicalPosition::new(x, y));
}
