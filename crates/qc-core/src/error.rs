//! All user-facing backend error messages live here (English only for now; keep them in this
//! one file so adding a language later is cheap). `Display` text is shown inline in the
//! Capture Window / Settings, so it must be short and understandable to the user.

use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum CoreError {
    #[error("Nothing to send: the capture is empty.")]
    EmptyCapture,

    #[error("Unknown target \"{0}\".")]
    UnknownTarget(String),

    #[error("Vault folder not found: {0}")]
    VaultMissing(PathBuf),

    #[error("Template not found: {0}")]
    TemplateMissing(PathBuf),

    #[error("Can't delete the last target. At least one target is required.")]
    LastTarget,

    #[error("Invalid settings file: {0}")]
    SettingsParse(String),

    #[error("Couldn't write {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
}

impl CoreError {
    pub fn io(path: impl Into<PathBuf>, source: std::io::Error) -> Self {
        CoreError::Io {
            path: path.into(),
            source,
        }
    }
}

/// User-facing texts of [`crate::ValidationIssue`]s.
pub(crate) mod validation {
    use std::path::Path;

    pub fn no_targets() -> String {
        "Add at least one target.".to_string()
    }

    pub fn empty_name() -> String {
        "Give this target a name.".to_string()
    }

    pub fn duplicate_name(name: &str) -> String {
        format!("There is more than one target named \"{name}\".")
    }

    pub fn unknown_default_target(name: &str) -> String {
        format!("The default target \"{name}\" doesn't exist.")
    }

    pub fn empty_filename() -> String {
        "Enter a file name pattern, e.g. {{date:YYYY-MM-DD HHmm}}.".to_string()
    }

    pub fn empty_match_path() -> String {
        "Enter the note path, e.g. Daily/{{date}}.md.".to_string()
    }

    pub fn empty_create_at() -> String {
        "Enter where a new note is created when nothing matches.".to_string()
    }

    pub fn no_conditions() -> String {
        "Add at least one property condition.".to_string()
    }

    pub fn empty_property_name() -> String {
        "Every condition needs a property name.".to_string()
    }

    pub fn vault_missing(path: &Path) -> String {
        format!("Vault folder not found: {}", path.display())
    }

    pub fn template_missing(path: &Path) -> String {
        format!("Template not found: {}", path.display())
    }
}
