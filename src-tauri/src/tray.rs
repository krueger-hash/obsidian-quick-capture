//! Tray icon: left click opens the Capture Window; right click shows the menu.

use tauri::AppHandle;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};

use crate::{strings, ui_state, windows};

const MENU_NEW_CAPTURE: &str = "new-capture";
const MENU_SETTINGS: &str = "settings";
const MENU_QUIT: &str = "quit";

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let new_capture = MenuItem::with_id(
        app,
        MENU_NEW_CAPTURE,
        strings::TRAY_NEW_CAPTURE,
        true,
        None::<&str>,
    )?;
    let settings = MenuItem::with_id(
        app,
        MENU_SETTINGS,
        strings::TRAY_SETTINGS,
        true,
        None::<&str>,
    )?;
    let quit = MenuItem::with_id(app, MENU_QUIT, strings::TRAY_QUIT, true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let menu = Menu::with_items(app, &[&new_capture, &settings, &separator, &quit])?;

    let mut builder = TrayIconBuilder::with_id("main")
        .tooltip(strings::TRAY_TOOLTIP)
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            MENU_NEW_CAPTURE => windows::open_capture_or_onboarding(app),
            MENU_SETTINGS => windows::open_settings(app),
            MENU_QUIT => {
                ui_state::persist(app);
                app.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                windows::open_capture_or_onboarding(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    Ok(())
}
