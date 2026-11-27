//! Reading Obsidian's own configuration (for Onboarding) and generating the Journal Template.

use std::cmp::Ordering;
use std::collections::HashMap;
use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::CoreError;
use crate::paths::vault_join;

pub const JOURNAL_TEMPLATE_FILENAME: &str = "Journal Template.md";
pub const DEFAULT_TEMPLATES_FOLDER: &str = "Templates";

/// Content of a generated Journal Template.
pub const JOURNAL_TEMPLATE_CONTENT: &str =
    "---\ncreated: \"{{date}}\"\ntags:\n  - journal\n---\n{{capture}}\n";

/// The Vault Obsidian currently has open, from `%APPDATA%\obsidian\obsidian.json`.
pub fn detect_open_vault() -> Option<PathBuf> {
    let appdata = PathBuf::from(std::env::var_os("APPDATA")?);
    detect_open_vault_from(&appdata.join("obsidian").join("obsidian.json"))
}

/// Same as [`detect_open_vault`] but from a given `obsidian.json`. Prefers the vault with
/// `"open": true`, else the one with the highest `ts`. Only returns existing folders.
pub fn detect_open_vault_from(obsidian_json: &Path) -> Option<PathBuf> {
    #[derive(Deserialize)]
    struct ObsidianJson {
        #[serde(default)]
        vaults: HashMap<String, VaultEntry>,
    }
    #[derive(Deserialize)]
    struct VaultEntry {
        path: PathBuf,
        #[serde(default)]
        ts: f64,
        #[serde(default)]
        open: bool,
    }

    let text = fs::read_to_string(obsidian_json).ok()?;
    let config: ObsidianJson = serde_json::from_str(&text).ok()?;
    config
        .vaults
        .into_values()
        .filter(|v| v.path.is_dir())
        .max_by(|a, b| {
            (a.open, a.ts)
                .partial_cmp(&(b.open, b.ts))
                .unwrap_or(Ordering::Equal)
        })
        .map(|v| v.path)
}

/// Vault-relative templates folder from `<vault>/.obsidian/templates.json` (`"folder"`),
/// falling back to [`DEFAULT_TEMPLATES_FOLDER`]. Leading/trailing slashes are trimmed.
pub fn templates_folder(vault: &Path) -> String {
    #[derive(Deserialize)]
    struct TemplatesJson {
        folder: Option<String>,
    }

    fs::read_to_string(vault.join(".obsidian").join("templates.json"))
        .ok()
        .and_then(|text| serde_json::from_str::<TemplatesJson>(&text).ok())
        .and_then(|config| config.folder)
        .map(|folder| {
            folder
                .replace('\\', "/")
                .trim_matches(|c: char| c == '/' || c.is_whitespace())
                .to_string()
        })
        .filter(|folder| !folder.is_empty())
        .unwrap_or_else(|| DEFAULT_TEMPLATES_FOLDER.to_string())
}

/// Vault-relative path (forward slashes) of an existing `Journal Template.md` in the
/// templates folder, if there is one.
pub fn find_journal_template(vault: &Path) -> Option<String> {
    let relative = journal_template_path(vault);
    vault_join(vault, &relative).is_file().then_some(relative)
}

/// Creates `<templates folder>/Journal Template.md` with [`JOURNAL_TEMPLATE_CONTENT`] and
/// returns its vault-relative path. Never overwrites: if the file exists, returns its path.
pub fn generate_journal_template(vault: &Path) -> Result<String, CoreError> {
    let relative = journal_template_path(vault);
    let path = vault_join(vault, &relative);
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder).map_err(|e| CoreError::io(folder, e))?;
    }
    let created = OpenOptions::new().write(true).create_new(true).open(&path);
    match created {
        Ok(mut file) => file
            .write_all(JOURNAL_TEMPLATE_CONTENT.as_bytes())
            .map_err(|e| CoreError::io(&path, e))?,
        Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
        Err(e) => return Err(CoreError::io(&path, e)),
    }
    Ok(relative)
}

fn journal_template_path(vault: &Path) -> String {
    format!("{}/{JOURNAL_TEMPLATE_FILENAME}", templates_folder(vault))
}
