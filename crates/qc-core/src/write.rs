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
//! - Trailing newlines of the Capture are trimmed; its line endings are normalised to the
//!   note's (for a new note: the Template's).
//! - Template configured but missing → `TemplateMissing`; Vault missing → `VaultMissing`.

use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use chrono::NaiveDateTime;
use serde::Serialize;

use crate::paths::template_path;
use crate::resolve::{Destination, resolve};
use crate::template::{RenderContext, has_capture_placeholder, render};
use crate::{CoreError, Settings, Target, TargetMode};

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
    if capture.trim().is_empty() {
        return Err(CoreError::EmptyCapture);
    }
    let target = settings
        .target(target_name)
        .ok_or_else(|| CoreError::UnknownTarget(target_name.to_string()))?;

    // The Capture with LF line endings, trailing newlines trimmed, Line Prefix in front.
    let line_prefix = match &target.mode {
        TargetMode::Append { line_prefix, .. } => line_prefix.as_str(),
        TargetMode::NewNote { .. } => "",
    };
    let text = format!("{line_prefix}{}", normalize_capture(capture));

    match resolve(settings, target, now)? {
        Destination::Append { path, .. } => {
            append_to_note(&path, &text)?;
            Ok(SendOutcome {
                path,
                created: false,
            })
        }
        Destination::NewNote { path } | Destination::AppendToNew { path } => {
            create_note(settings.vault_for(target), target, &path, &text, now)?;
            Ok(SendOutcome {
                path,
                created: true,
            })
        }
    }
}

const LF: &str = "\n";
const CRLF: &str = "\r\n";

/// LF line endings, trailing newlines removed.
fn normalize_capture(capture: &str) -> String {
    capture
        .replace(CRLF, LF)
        .replace('\r', LF)
        .trim_end_matches('\n')
        .to_string()
}

/// `text` (LF line endings) converted to `newline`.
fn with_line_endings(text: &str, newline: &str) -> String {
    if newline == LF {
        text.to_string()
    } else {
        text.replace(LF, newline)
    }
}

/// CRLF if the first line break in `head` is CRLF, else LF.
fn detect_line_ending(head: &[u8]) -> &'static str {
    match head.iter().position(|&b| b == b'\n') {
        Some(i) if i > 0 && head[i - 1] == b'\r' => CRLF,
        _ => LF,
    }
}

/// Creates a new note (never overwriting) from the Target's Template, if any, plus `text`.
fn create_note(
    vault: &Path,
    target: &Target,
    path: &Path,
    text: &str,
    now: NaiveDateTime,
) -> Result<(), CoreError> {
    let template = match template_path(vault, target.template.as_deref()) {
        Some(template_path) => Some(fs::read_to_string(&template_path).map_err(|e| {
            if e.kind() == ErrorKind::NotFound {
                CoreError::TemplateMissing(template_path.clone())
            } else {
                CoreError::io(&template_path, e)
            }
        })?),
        None => None,
    };

    let content = match template {
        None => format!("{text}{LF}"),
        Some(template) => {
            let newline = detect_line_ending(template.as_bytes());
            let text = with_line_endings(text, newline);
            let title = path.file_stem().unwrap_or_default().to_string_lossy();
            let mut ctx = RenderContext {
                now,
                title: &title,
                capture: None,
            };
            if has_capture_placeholder(&template) {
                ctx.capture = Some(&text);
                render(&template, &ctx)
            } else {
                let mut content = render(&template, &ctx);
                if !content.is_empty() && !content.ends_with('\n') {
                    content.push_str(newline);
                }
                content.push_str(&text);
                content.push_str(newline);
                content
            }
        }
    };

    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder).map_err(|e| CoreError::io(folder, e))?;
    }
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|e| CoreError::io(path, e))?;
    file.write_all(content.as_bytes())
        .map_err(|e| CoreError::io(path, e))
}

/// Appends `text` (LF line endings) as new line(s) at the end of an existing note, using the
/// note's line endings. The file is opened append-only and never rewritten.
fn append_to_note(path: &Path, text: &str) -> Result<(), CoreError> {
    let io = |e| CoreError::io(path, e);
    let mut file = OpenOptions::new()
        .read(true)
        .append(true)
        .open(path)
        .map_err(io)?;

    let len = file.metadata().map_err(io)?.len();
    let mut head = Vec::new();
    (&mut file)
        .take(8 * 1024)
        .read_to_end(&mut head)
        .map_err(io)?;
    let newline = detect_line_ending(&head);

    let mut ends_with_newline = true;
    if len > 0 {
        let mut last = [0u8; 1];
        file.seek(SeekFrom::End(-1)).map_err(io)?;
        file.read_exact(&mut last).map_err(io)?;
        ends_with_newline = last[0] == b'\n';
    }

    let mut addition = String::new();
    if !ends_with_newline {
        addition.push_str(newline);
    }
    addition.push_str(&with_line_endings(text, newline));
    addition.push_str(newline);
    // One write call; in append mode it always lands at the current end of the file.
    file.write_all(addition.as_bytes()).map_err(io)
}
