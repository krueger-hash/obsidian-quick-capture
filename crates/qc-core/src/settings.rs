//! The settings model, stored as hand-editable TOML in
//! `%APPDATA%\Quick Capture\settings.toml`.
//!
//! Example:
//! ```toml
//! vault = 'C:\Users\me\Obsidian-Notes'
//! hotkey = "Ctrl+Alt+N"
//! autostart = true
//! always_on_top = true
//! check_updates = true
//! default_target = "Journal"
//!
//! [[targets]]
//! name = "Journal"
//! mode = "new_note"
//! folder = ""
//! filename = "{{date:YYYY-MM-DD HHmm}}"
//! template = "Templates/Journal Template.md"
//!
//! [[targets]]
//! name = "Daily"
//! mode = "append"
//! line_prefix = "- "
//! template = "Templates/Daily Note Template.md"
//! [targets.match]
//! kind = "path"
//! path = "Daily/{{date}}.md"
//!
//! [[targets]]
//! name = "Journal today"
//! vault = 'D:\Other-Vault'          # optional per-Target Vault override
//! mode = "append"
//! [targets.match]
//! kind = "property"
//! folder = ""
//! include_subfolders = false
//! create_at = "{{date}} Journal.md"
//! conditions = [
//!   { property = "created", op = "equals", value = "{{date}}" },
//!   { property = "tags", op = "contains", value = "journal" },
//! ]
//! ```

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::CoreError;

pub const DEFAULT_HOTKEY: &str = "Ctrl+Alt+N";
pub const DEFAULT_NEW_NOTE_FILENAME: &str = "{{date:YYYY-MM-DD HHmm}}";
pub const JOURNAL_TARGET_NAME: &str = "Journal";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    /// The default Vault (absolute path). Targets may override it.
    pub vault: PathBuf,
    #[serde(default = "default_hotkey")]
    pub hotkey: String,
    #[serde(default = "yes")]
    pub autostart: bool,
    #[serde(default = "yes")]
    pub always_on_top: bool,
    #[serde(default = "yes")]
    pub check_updates: bool,
    /// Name of the Default Target.
    pub default_target: String,
    /// Order = Tab order in the Capture Window. Must never be empty.
    pub targets: Vec<Target>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Target {
    pub name: String,
    /// Optional per-Target Vault override (absolute path).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vault: Option<PathBuf>,
    /// Optional vault-relative path of the Template used when this Target creates a note.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template: Option<String>,
    #[serde(flatten)]
    pub mode: TargetMode,
}

/// Target Mode.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "mode", rename_all = "snake_case")]
pub enum TargetMode {
    /// New-note mode: every Capture becomes a fresh note `<folder>/<filename>.md`.
    /// `filename` is a pattern with date/time placeholders; ".md" is appended if missing.
    /// On a name collision " 2", " 3", ... is appended to the stem.
    NewNote {
        /// Vault-relative folder; "" = vault root.
        #[serde(default)]
        folder: String,
        filename: String,
    },
    /// Append mode: the Capture is added at the very end of the Matching Note.
    Append {
        /// Line Prefix, put in front of the first line of the Capture. Default: "".
        #[serde(default)]
        line_prefix: String,
        #[serde(rename = "match")]
        match_rule: MatchRule,
    },
}

/// Match Rule of an Append-mode Target.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum MatchRule {
    /// Path Pattern, e.g. `Daily/{{date}}.md`. Also where the note is created when missing.
    Path { path: String },
    /// Property Rule: all conditions must hold (AND). Only frontmatter is read.
    Property {
        /// Vault-relative folder to search; "" = vault root.
        #[serde(default)]
        folder: String,
        #[serde(default)]
        include_subfolders: bool,
        conditions: Vec<PropertyCondition>,
        /// Path Pattern where a new note is created when nothing matches.
        create_at: String,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PropertyCondition {
    pub property: String,
    pub op: ConditionOp,
    /// May contain date/time placeholders, e.g. `{{date}}`.
    pub value: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConditionOp {
    /// Property value (scalar, compared as a string) equals the value.
    Equals,
    /// List property contains the value (a scalar property equal to the value also counts).
    Contains,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ValidationSeverity {
    /// Settings can't be saved/used.
    Error,
    /// Shown as a red hint (e.g. a path that doesn't exist), but saving is allowed.
    Warning,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ValidationIssue {
    pub severity: ValidationSeverity,
    /// Name of the Target the issue belongs to; `None` = general settings.
    pub target: Option<String>,
    /// Field name as in the TOML (e.g. "vault", "template", "filename", "match.path").
    pub field: String,
    pub message: String,
}

fn default_hotkey() -> String {
    DEFAULT_HOTKEY.to_string()
}

fn yes() -> bool {
    true
}

impl Settings {
    /// `%APPDATA%\Quick Capture\settings.toml`.
    pub fn default_path() -> PathBuf {
        todo!()
    }

    /// Fresh settings as produced by Onboarding: one "Journal" Target (New-note mode, vault
    /// root, `DEFAULT_NEW_NOTE_FILENAME`, given optional Template) which is also the Default Target.
    pub fn new_with_journal(vault: PathBuf, journal_template: Option<String>) -> Self {
        let _ = (vault, journal_template);
        todo!()
    }

    pub fn load(path: &Path) -> Result<Self, CoreError> {
        let _ = path;
        todo!()
    }

    /// Writes atomically (temp file + rename) and creates the parent folder if needed.
    pub fn save(&self, path: &Path) -> Result<(), CoreError> {
        let _ = path;
        todo!()
    }

    /// Errors: no targets, empty/duplicate names, default_target not found, empty filename /
    /// path / create_at, Property Rule without conditions or with an empty property name.
    /// Warnings: default Vault or Vault override missing, Template file missing.
    pub fn validate(&self) -> Vec<ValidationIssue> {
        todo!()
    }

    pub fn target(&self, name: &str) -> Option<&Target> {
        self.targets.iter().find(|t| t.name == name)
    }

    /// The Default Target, falling back to the first Target if `default_target` is dangling.
    pub fn default_target(&self) -> &Target {
        todo!()
    }

    /// The Vault a Target writes to (its override, else the default Vault).
    pub fn vault_for<'a>(&'a self, target: &'a Target) -> &'a Path {
        target.vault.as_deref().unwrap_or(&self.vault)
    }

    /// Removes a Target. Refuses to remove the last one (`CoreError::LastTarget`). If the
    /// Default Target is removed, the first remaining Target becomes the Default Target.
    pub fn remove_target(&mut self, name: &str) -> Result<(), CoreError> {
        let _ = name;
        todo!()
    }
}
