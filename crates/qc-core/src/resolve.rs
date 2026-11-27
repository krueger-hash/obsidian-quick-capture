//! Working out where a Capture for a Target would go *right now*, without writing anything.
//! Used both by `send` and by the destination line in the Capture Window.

use std::path::{Path, PathBuf};

use chrono::NaiveDateTime;
use serde::Serialize;

use crate::{CoreError, Settings, Target};

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Destination {
    /// New-note mode: this (absolute) path will be created; collision suffix already applied.
    NewNote { path: PathBuf },
    /// Append mode, Matching Note exists. `matches` holds all matching notes, most recently
    /// modified first, so `matches[0] == path`. `matches.len() > 1` means "several matches".
    Append { path: PathBuf, matches: Vec<PathBuf> },
    /// Append mode, no Matching Note: the note will be created here (with the Template, if
    /// any), then the Capture added.
    AppendToNew { path: PathBuf },
}

impl Destination {
    pub fn path(&self) -> &Path {
        match self {
            Destination::NewNote { path }
            | Destination::Append { path, .. }
            | Destination::AppendToNew { path } => path,
        }
    }
}

/// Errors: `VaultMissing` if the Target's Vault folder doesn't exist.
pub fn resolve(
    settings: &Settings,
    target: &Target,
    now: NaiveDateTime,
) -> Result<Destination, CoreError> {
    let _ = (settings, target, now);
    todo!()
}
