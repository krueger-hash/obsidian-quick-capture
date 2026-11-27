// Prevents an additional console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod capture;
mod commands;
mod hotkey;
mod settings_store;
mod state;
mod strings;
mod tray;
mod ui_state;
mod updater;
mod windows;

use tauri::{Manager, RunEvent, WindowEvent};

use crate::state::AppState;

fn main() {
    let app = tauri::Builder::default()
        // Must be the first plugin: a second launch just opens the Capture Window.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            windows::open_capture_or_onboarding(app);
        }))
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(
            tauri_plugin_autostart::Builder::new()
                .args(["--autostart"])
                .build(),
        )
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_process::init())
        .invoke_handler(tauri::generate_handler![
            commands::capture_targets,
            commands::resolve_destination,
            commands::send_capture,
            commands::hide_capture,
            commands::get_settings,
            commands::validate_settings,
            commands::save_settings,
            commands::remove_target,
            commands::check_hotkey,
            commands::pause_hotkey,
            commands::resume_hotkey,
            commands::app_version,
            commands::update_status,
            commands::check_for_updates,
            commands::install_update,
            commands::onboarding_defaults,
            commands::journal_template_info,
            commands::journal_settings,
            commands::finish_onboarding,
        ])
        .setup(|app| {
            let handle = app.handle().clone();
            app.manage(AppState::new());

            // The Capture Window is created once, hidden, so it appears instantly later.
            capture::create_window(&handle)?;
            tray::create(&handle)?;

            match settings_store::load_initial(&handle) {
                Some(settings) => windows::apply_runtime_settings(&handle, None, &settings),
                None => windows::open_onboarding(&handle),
            }
            settings_store::start_watching(&handle);
            updater::start_background_checks(&handle);
            Ok(())
        })
        .on_window_event(|window, event| match event {
            WindowEvent::CloseRequested { api, .. } if window.label() == capture::LABEL => {
                // Alt+F4 on the Capture Window acts like Cancel: hide, never destroy.
                api.prevent_close();
                capture::hide(window.app_handle());
            }
            WindowEvent::Moved(pos) if window.label() == capture::LABEL => {
                capture::remember_position(window.app_handle(), *pos);
            }
            WindowEvent::Destroyed if window.label() == windows::SETTINGS_LABEL => {
                // A hotkey recording may have been interrupted by closing the window.
                let app = window.app_handle().clone();
                tauri::async_runtime::spawn_blocking(move || hotkey::resume(&app));
            }
            _ => {}
        })
        .build(tauri::generate_context!())
        .expect("error while building Quick Capture");

    app.run(|app, event| match event {
        // Closing Settings / Onboarding must never quit the tray app; only "Quit" does.
        RunEvent::ExitRequested {
            api, code: None, ..
        } => api.prevent_exit(),
        RunEvent::Exit => ui_state::persist(app),
        _ => {}
    });
}
