//! Shared helpers for the integration tests. Every test works on a fresh copy of the fixture
//! Vault (`tests/fixtures/vault` at the repo root) so the fixtures themselves never change.
#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};

use chrono::{NaiveDate, NaiveDateTime};
use qc_core::{MatchRule, PropertyCondition, Settings, Target, TargetMode};
use tempfile::TempDir;

/// `<repo root>/tests/fixtures`.
pub fn fixtures_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures")
}

/// A fresh copy of the fixture Vault. Keep the `TempDir` alive for the duration of the test.
pub struct TestVault {
    pub dir: TempDir,
    pub root: PathBuf,
}

impl TestVault {
    pub fn path(&self, relative: &str) -> PathBuf {
        let mut p = self.root.clone();
        for part in relative.split('/') {
            p.push(part);
        }
        p
    }

    pub fn read(&self, relative: &str) -> String {
        fs::read_to_string(self.path(relative)).unwrap()
    }

    pub fn write(&self, relative: &str, content: impl AsRef<[u8]>) {
        let p = self.path(relative);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, content).unwrap();
    }

    /// Sets the modified time of a note to `secs` after the Unix epoch.
    pub fn set_mtime(&self, relative: &str, secs: i64) {
        let modified = std::time::UNIX_EPOCH + std::time::Duration::from_secs(secs as u64);
        std::fs::File::options()
            .write(true)
            .open(self.path(relative))
            .unwrap()
            .set_times(std::fs::FileTimes::new().set_modified(modified))
            .unwrap();
    }
}

pub fn fixture_vault() -> TestVault {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("vault");
    copy_dir(&fixtures_dir().join("vault"), &root);
    TestVault { dir, root }
}

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let dest = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &dest);
        } else {
            fs::copy(entry.path(), dest).unwrap();
        }
    }
}

pub fn at(y: i32, m: u32, d: u32, h: u32, min: u32) -> NaiveDateTime {
    NaiveDate::from_ymd_opt(y, m, d)
        .unwrap()
        .and_hms_opt(h, min, 0)
        .unwrap()
}

/// The fixed "now" used throughout the tests: 2026-11-27 19:12 (a Friday).
pub fn now() -> NaiveDateTime {
    at(2026, 11, 27, 19, 12)
}

// ---- Target builders -------------------------------------------------------------------

pub fn new_note_target(name: &str, folder: &str, filename: &str, template: Option<&str>) -> Target {
    Target {
        name: name.to_string(),
        vault: None,
        template: template.map(str::to_string),
        mode: TargetMode::NewNote {
            folder: folder.to_string(),
            filename: filename.to_string(),
        },
    }
}

pub fn append_path_target(
    name: &str,
    path: &str,
    line_prefix: &str,
    template: Option<&str>,
) -> Target {
    Target {
        name: name.to_string(),
        vault: None,
        template: template.map(str::to_string),
        mode: TargetMode::Append {
            line_prefix: line_prefix.to_string(),
            match_rule: MatchRule::Path {
                path: path.to_string(),
            },
        },
    }
}

pub fn equals(property: &str, value: &str) -> PropertyCondition {
    PropertyCondition {
        property: property.to_string(),
        op: qc_core::ConditionOp::Equals,
        value: value.to_string(),
    }
}

pub fn contains(property: &str, value: &str) -> PropertyCondition {
    PropertyCondition {
        property: property.to_string(),
        op: qc_core::ConditionOp::Contains,
        value: value.to_string(),
    }
}

pub fn append_property_target(
    name: &str,
    folder: &str,
    include_subfolders: bool,
    conditions: Vec<PropertyCondition>,
    create_at: &str,
    template: Option<&str>,
) -> Target {
    Target {
        name: name.to_string(),
        vault: None,
        template: template.map(str::to_string),
        mode: TargetMode::Append {
            line_prefix: "- ".to_string(),
            match_rule: MatchRule::Property {
                folder: folder.to_string(),
                include_subfolders,
                conditions,
                create_at: create_at.to_string(),
            },
        },
    }
}

/// The Property Rule from the settings doc example: created today AND tagged journal.
pub fn journal_today_target(folder: &str, include_subfolders: bool) -> Target {
    append_property_target(
        "Journal today",
        folder,
        include_subfolders,
        vec![equals("created", "{{date}}"), contains("tags", "journal")],
        "Journal/{{date}} Journal.md",
        Some("Templates/Journal Template.md"),
    )
}

/// Settings for `vault` containing exactly the given Targets; the first is the Default Target.
pub fn settings_with(vault: &Path, targets: Vec<Target>) -> Settings {
    let default_target = targets[0].name.clone();
    Settings {
        vault: vault.to_path_buf(),
        hotkey: "Ctrl+Alt+N".to_string(),
        autostart: true,
        always_on_top: true,
        check_updates: true,
        default_target,
        targets,
    }
}
