//! Working out where a Capture for a Target would go *right now*, without writing anything.
//! Used both by `send` and by the destination line in the Capture Window.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use chrono::NaiveDateTime;
use serde::Serialize;

use crate::frontmatter::{self, Condition};
use crate::paths::vault_join;
use crate::template::render_pattern;
use crate::{CoreError, MatchRule, PropertyCondition, Settings, Target, TargetMode};

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Destination {
    /// New-note mode: this (absolute) path will be created; collision suffix already applied.
    NewNote { path: PathBuf },
    /// Append mode, Matching Note exists. `matches` holds all matching notes, most recently
    /// modified first, so `matches[0] == path`. `matches.len() > 1` means "several matches".
    Append {
        path: PathBuf,
        matches: Vec<PathBuf>,
    },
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
///
/// Rendered file names have characters Windows forbids in file names (`: * ? " < > |`)
/// replaced by `-`, so e.g. `{{time}}` in a filename gives `19-12`.
pub fn resolve(
    settings: &Settings,
    target: &Target,
    now: NaiveDateTime,
) -> Result<Destination, CoreError> {
    let vault = settings.vault_for(target);
    if !vault.is_dir() {
        return Err(CoreError::VaultMissing(vault.to_path_buf()));
    }

    let destination = match &target.mode {
        TargetMode::NewNote { folder, filename } => {
            let folder = vault_join(vault, folder);
            let path = note_path(&folder, &render_pattern(filename, now));
            Destination::NewNote {
                path: free_path(path),
            }
        }
        TargetMode::Append { match_rule, .. } => match match_rule {
            MatchRule::Path { path } => {
                let path = note_path(vault, &render_pattern(path, now));
                if path.is_file() {
                    Destination::Append {
                        matches: vec![path.clone()],
                        path,
                    }
                } else {
                    Destination::AppendToNew { path }
                }
            }
            MatchRule::Property {
                folder,
                include_subfolders,
                conditions,
                create_at,
            } => {
                let matches = find_matching_notes(
                    &vault_join(vault, folder),
                    *include_subfolders,
                    &render_conditions(conditions, now),
                );
                match matches.first() {
                    Some(newest) => Destination::Append {
                        path: newest.clone(),
                        matches,
                    },
                    None => Destination::AppendToNew {
                        path: note_path(vault, &render_pattern(create_at, now)),
                    },
                }
            }
        },
    };
    Ok(destination)
}

/// `<base>/<rendered>` with forbidden file name characters replaced and ".md" appended if
/// missing. `rendered` may contain `/` to go into subfolders.
fn note_path(base: &Path, rendered: &str) -> PathBuf {
    const FORBIDDEN: [char; 7] = [':', '*', '?', '"', '<', '>', '|'];
    let mut relative = rendered.trim().replace(FORBIDDEN, "-");
    if !relative.to_ascii_lowercase().ends_with(".md") {
        relative.push_str(".md");
    }
    vault_join(base, &relative)
}

/// `path` itself if nothing exists there, else the first free `<stem> 2.md`, `<stem> 3.md`, ...
fn free_path(path: PathBuf) -> PathBuf {
    if !exists(&path) {
        return path;
    }
    let stem = path
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    (2u32..)
        .map(|n| path.with_file_name(format!("{stem} {n}.md")))
        .find(|candidate| !exists(candidate))
        .expect("some numbered file name is free")
}

fn exists(path: &Path) -> bool {
    path.symlink_metadata().is_ok()
}

fn render_conditions(conditions: &[PropertyCondition], now: NaiveDateTime) -> Vec<Condition<'_>> {
    conditions
        .iter()
        .map(|c| Condition {
            property: &c.property,
            op: c.op,
            value: render_pattern(&c.value, now),
        })
        .collect()
}

/// All `.md` notes in `folder` (recursively if asked) whose frontmatter meets the
/// conditions, most recently modified first. Hidden folders such as `.obsidian` and `.trash`
/// are skipped; unreadable files and folders are ignored.
fn find_matching_notes(
    folder: &Path,
    include_subfolders: bool,
    conditions: &[Condition],
) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut pending = vec![folder.to_path_buf()];
    while let Some(dir) = pending.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            if file_type.is_dir() {
                if include_subfolders && !is_hidden(&path) {
                    pending.push(path);
                }
            } else if is_markdown(&path) && frontmatter::note_matches(&path, conditions) {
                let modified = std::fs::metadata(&path)
                    .and_then(|m| m.modified())
                    .unwrap_or(SystemTime::UNIX_EPOCH);
                found.push((modified, path));
            }
        }
    }
    // Newest first; ties broken by path so the order is deterministic.
    found.sort_by(|(time_a, path_a), (time_b, path_b)| {
        time_b.cmp(time_a).then_with(|| path_a.cmp(path_b))
    });
    found.into_iter().map(|(_, path)| path).collect()
}

fn is_hidden(path: &Path) -> bool {
    path.file_name()
        .is_some_and(|name| name.to_string_lossy().starts_with('.'))
}

fn is_markdown(path: &Path) -> bool {
    path.extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("md"))
}
