//! Reading Obsidian's own configuration (for Onboarding) and generating the Journal Template.

use std::path::{Path, PathBuf};

use crate::CoreError;

pub const JOURNAL_TEMPLATE_FILENAME: &str = "Journal Template.md";
pub const DEFAULT_TEMPLATES_FOLDER: &str = "Templates";

/// Content of a generated Journal Template.
pub const JOURNAL_TEMPLATE_CONTENT: &str =
    "---\ncreated: \"{{date}}\"\ntags:\n  - journal\n---\n{{capture}}\n";

/// The Vault Obsidian currently has open, from `%APPDATA%\obsidian\obsidian.json`.
pub fn detect_open_vault() -> Option<PathBuf> {
    todo!()
}

/// Same as [`detect_open_vault`] but from a given `obsidian.json`. Prefers the vault with
/// `"open": true`, else the one with the highest `ts`. Only returns existing folders.
pub fn detect_open_vault_from(obsidian_json: &Path) -> Option<PathBuf> {
    let _ = obsidian_json;
    todo!()
}

/// Vault-relative templates folder from `<vault>/.obsidian/templates.json` (`"folder"`),
/// falling back to [`DEFAULT_TEMPLATES_FOLDER`]. Leading/trailing slashes are trimmed.
pub fn templates_folder(vault: &Path) -> String {
    let _ = vault;
    todo!()
}

/// Vault-relative path (forward slashes) of an existing `Journal Template.md` in the
/// templates folder, if there is one.
pub fn find_journal_template(vault: &Path) -> Option<String> {
    let _ = vault;
    todo!()
}

/// Creates `<templates folder>/Journal Template.md` with [`JOURNAL_TEMPLATE_CONTENT`] and
/// returns its vault-relative path. Never overwrites: if the file exists, returns its path.
pub fn generate_journal_template(vault: &Path) -> Result<String, CoreError> {
    let _ = vault;
    todo!()
}
