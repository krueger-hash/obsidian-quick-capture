//! Tauri commands called from the three pages (capture, settings, onboarding).

use std::path::{Path, PathBuf};

use qc_core::{Destination, Settings, ValidationIssue, ValidationSeverity, obsidian};
use serde::Serialize;
use tauri::{AppHandle, Emitter, WebviewWindow};

use crate::settings_store::SETTINGS_CHANGED_EVENT;
use crate::state::current_settings;
use crate::updater::UpdateInfo;
use crate::{capture, hotkey, settings_store, strings, updater, windows};

fn now() -> chrono::NaiveDateTime {
    chrono::Local::now().naive_local()
}

fn no_settings() -> String {
    strings::NO_SETTINGS.to_string()
}

// ---------------------------------------------------------------------------------------------
// Capture Window

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CaptureTargets {
    /// Target names in Tab order.
    targets: Vec<String>,
    /// Index of the Default Target.
    default_index: usize,
}

#[tauri::command]
pub fn capture_targets(app: AppHandle) -> Result<CaptureTargets, String> {
    let settings = current_settings(&app).ok_or_else(no_settings)?;
    let default_name = settings.default_target().name.clone();
    let targets: Vec<String> = settings.targets.iter().map(|t| t.name.clone()).collect();
    let default_index = targets.iter().position(|n| *n == default_name).unwrap_or(0);
    Ok(CaptureTargets {
        targets,
        default_index,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DestinationView {
    /// "new_note" | "append" | "append_to_new"
    kind: &'static str,
    /// Vault-relative path with forward slashes.
    path: String,
    /// All Matching Notes (vault-relative), newest first. Only for "append".
    matches: Vec<String>,
}

/// Vault-relative display path (forward slashes); falls back to the full path.
fn display_path(vault: &Path, path: &Path) -> String {
    match path.strip_prefix(vault) {
        Ok(rel) => rel
            .components()
            .map(|c| c.as_os_str().to_string_lossy())
            .collect::<Vec<_>>()
            .join("/"),
        Err(_) => path.display().to_string(),
    }
}

#[tauri::command]
pub async fn resolve_destination(
    app: AppHandle,
    target: String,
) -> Result<DestinationView, String> {
    let settings = current_settings(&app).ok_or_else(no_settings)?;
    let t = settings
        .target(&target)
        .ok_or_else(|| qc_core::CoreError::UnknownTarget(target.clone()).to_string())?;
    let vault = settings.vault_for(t).to_path_buf();
    let dest = qc_core::resolve(&settings, t, now()).map_err(|e| e.to_string())?;
    let view = match &dest {
        Destination::NewNote { path } => DestinationView {
            kind: "new_note",
            path: display_path(&vault, path),
            matches: vec![],
        },
        Destination::Append { path, matches } => DestinationView {
            kind: "append",
            path: display_path(&vault, path),
            matches: matches.iter().map(|m| display_path(&vault, m)).collect(),
        },
        Destination::AppendToNew { path } => DestinationView {
            kind: "append_to_new",
            path: display_path(&vault, path),
            matches: vec![],
        },
    };
    Ok(view)
}

#[tauri::command]
pub async fn send_capture(app: AppHandle, target: String, capture: String) -> Result<(), String> {
    let settings = current_settings(&app).ok_or_else(no_settings)?;
    qc_core::send(&settings, &target, &capture, now())
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// Hides the Capture Window (after Cancel or a successful Send; the page clears itself first).
#[tauri::command]
pub fn hide_capture(app: AppHandle) {
    capture::hide(&app);
}

// ---------------------------------------------------------------------------------------------
// Settings

#[derive(Debug, Serialize)]
pub struct SaveError {
    /// "hotkey" if the Capture Hotkey couldn't be registered; otherwise `None`.
    field: Option<String>,
    message: String,
}

impl SaveError {
    fn general(message: impl Into<String>) -> Self {
        Self {
            field: None,
            message: message.into(),
        }
    }
}

#[tauri::command]
pub fn get_settings(app: AppHandle) -> Option<Settings> {
    current_settings(&app)
}

#[tauri::command]
pub async fn validate_settings(settings: Settings) -> Vec<ValidationIssue> {
    settings.validate()
}

fn has_errors(settings: &Settings) -> bool {
    settings
        .validate()
        .iter()
        .any(|i| i.severity == ValidationSeverity::Error)
}

/// Registers the new hotkey (keeping the old one on failure), saves, applies live.
fn save_and_apply(app: &AppHandle, settings: &Settings) -> Result<(), SaveError> {
    if has_errors(settings) {
        return Err(SaveError::general(strings::SETTINGS_HAVE_ERRORS));
    }
    let old = current_settings(app);
    hotkey::change(app, &settings.hotkey).map_err(|message| SaveError {
        field: Some("hotkey".into()),
        message,
    })?;
    if let Err(err) = settings_store::save(app, settings) {
        if let Some(old) = &old {
            let _ = hotkey::change(app, &old.hotkey);
        }
        return Err(SaveError::general(err));
    }
    windows::apply_runtime_settings(app, old.as_ref(), settings);
    let _ = app.emit(SETTINGS_CHANGED_EVENT, ());
    Ok(())
}

#[tauri::command]
pub async fn save_settings(app: AppHandle, settings: Settings) -> Result<(), SaveError> {
    save_and_apply(&app, &settings)
}

/// `Settings::remove_target` on the edited (unsaved) settings.
#[tauri::command]
pub fn remove_target(mut settings: Settings, name: String) -> Result<Settings, String> {
    settings.remove_target(&name).map_err(|e| e.to_string())?;
    Ok(settings)
}

#[tauri::command]
pub async fn check_hotkey(app: AppHandle, hotkey: String) -> Result<(), String> {
    hotkey::check(&app, &hotkey)
}

#[tauri::command]
pub async fn pause_hotkey(app: AppHandle) {
    hotkey::pause(&app);
}

#[tauri::command]
pub async fn resume_hotkey(app: AppHandle) {
    hotkey::resume(&app);
}

#[tauri::command]
pub fn app_version(app: AppHandle) -> String {
    app.package_info().version.to_string()
}

#[tauri::command]
pub fn update_status(app: AppHandle) -> Option<UpdateInfo> {
    updater::pending(&app)
}

#[tauri::command]
pub async fn check_for_updates(app: AppHandle) -> Result<Option<UpdateInfo>, String> {
    updater::check(&app).await
}

#[tauri::command]
pub async fn install_update(app: AppHandle) -> Result<(), String> {
    updater::install(&app).await
}

// ---------------------------------------------------------------------------------------------
// Onboarding

#[derive(Serialize)]
pub struct OnboardingDefaults {
    vault: Option<PathBuf>,
    hotkey: &'static str,
}

#[tauri::command]
pub async fn onboarding_defaults() -> OnboardingDefaults {
    OnboardingDefaults {
        vault: obsidian::detect_open_vault(),
        hotkey: qc_core::settings::DEFAULT_HOTKEY,
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JournalTemplateInfo {
    /// Vault-relative path of an existing Journal Template.
    existing: Option<String>,
    /// Vault-relative templates folder (where a generated one would go).
    templates_folder: String,
}

#[tauri::command]
pub async fn journal_template_info(vault: PathBuf) -> JournalTemplateInfo {
    if vault.as_os_str().is_empty() || !vault.is_dir() {
        return JournalTemplateInfo {
            existing: None,
            templates_folder: obsidian::DEFAULT_TEMPLATES_FOLDER.to_string(),
        };
    }
    JournalTemplateInfo {
        existing: obsidian::find_journal_template(&vault),
        templates_folder: obsidian::templates_folder(&vault),
    }
}

/// Fresh settings with the "Journal" Target, as Onboarding starts them.
#[tauri::command]
pub fn journal_settings(vault: PathBuf, template: Option<String>) -> Settings {
    Settings::new_with_journal(vault, template)
}

/// `generate_template_for`: name of the Target that gets a generated Journal Template
/// ("Generate Journal Template" ticked and no existing template found).
#[tauri::command]
pub async fn finish_onboarding(
    app: AppHandle,
    window: WebviewWindow,
    mut settings: Settings,
    generate_template_for: Option<String>,
) -> Result<(), SaveError> {
    if has_errors(&settings) {
        return Err(SaveError::general(strings::SETTINGS_HAVE_ERRORS));
    }
    hotkey::check(&app, &settings.hotkey).map_err(|message| SaveError {
        field: Some("hotkey".into()),
        message,
    })?;
    if let Some(name) = generate_template_for
        && let Some(index) = settings.targets.iter().position(|t| t.name == name)
    {
        let vault = settings.vault_for(&settings.targets[index]).to_path_buf();
        let template = obsidian::generate_journal_template(&vault)
            .map_err(|e| SaveError::general(e.to_string()))?;
        settings.targets[index].template = Some(template);
    }
    save_and_apply(&app, &settings)?;
    let _ = window.close();
    windows::notify(&app, strings::notify_hotkey_ready(&settings.hotkey));
    Ok(())
}
