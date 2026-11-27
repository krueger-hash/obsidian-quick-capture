//! Sending a Capture: writing it into the Vault.
//!
//! Rules:
//! - Whitespace-only Capture → `EmptyCapture`, nothing is written.
//! - New note (New-note mode, or Append mode without a Matching Note): fill the Template (if
//!   any) with `{{title}}` = new note stem. If it has `{{capture}}`, the Capture (with Line
//!   Prefix in Append mode) replaces it; otherwise the Capture goes at the end on its own line.
//!   No Template → the note contains just the Capture. Missing folders are created.
//!   The file is created with create-new semantics (never overwrites).
//! - Existing Matching Note: append only (never rewrite the file, so an open note in Obsidian
//!   is not clobbered). Make sure the file ends with a newline first, then write
//!   `<line_prefix><capture>\n`. Only the first line of a multi-line Capture gets the prefix.
//! - Line endings follow the existing file (CRLF if it uses CRLF), else LF.
//! - Template configured but missing → `TemplateMissing`; Vault missing → `VaultMissing`.

use std::path::PathBuf;

use chrono::NaiveDateTime;
use serde::Serialize;

use crate::{CoreError, Settings};

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SendOutcome {
    /// Absolute path of the note the Capture landed in.
    pub path: PathBuf,
    /// True if the note was newly created by this Send.
    pub created: bool,
}

pub fn send(
    settings: &Settings,
    target_name: &str,
    capture: &str,
    now: NaiveDateTime,
) -> Result<SendOutcome, CoreError> {
    let _ = (settings, target_name, capture, now);
    todo!()
}
