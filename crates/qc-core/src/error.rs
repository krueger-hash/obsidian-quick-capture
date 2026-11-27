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
