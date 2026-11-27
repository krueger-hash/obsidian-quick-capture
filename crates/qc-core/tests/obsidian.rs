//! Reading Obsidian's own configuration (for Onboarding) and generating the Journal Template.

mod common;

use std::fs;
use std::path::{Path, PathBuf};

use common::*;
use qc_core::obsidian::{
    DEFAULT_TEMPLATES_FOLDER, JOURNAL_TEMPLATE_CONTENT, detect_open_vault_from,
    find_journal_template, generate_journal_template, templates_folder,
};

/// Copies `tests/fixtures/obsidian/<name>` into `root`, pointing its `{ROOT}` placeholder at
/// `root`, and creates the vault folders listed in `existing`.
fn obsidian_json(root: &Path, name: &str, existing: &[&str]) -> PathBuf {
    for folder in existing {
        fs::create_dir_all(root.join(folder)).unwrap();
    }
    let escaped = serde_json::to_string(&root.to_string_lossy()).unwrap();
    let escaped = &escaped[1..escaped.len() - 1];
    let text = fs::read_to_string(fixtures_dir().join("obsidian").join(name)).unwrap();
    let path = root.join("obsidian.json");
    fs::write(&path, text.replace("{ROOT}", escaped)).unwrap();
    path
}

// ---- detect_open_vault_from ------------------------------------------------------------

#[test]
fn prefers_the_open_vault() {
    let dir = tempfile::tempdir().unwrap();
    let json = obsidian_json(
        dir.path(),
        "open-vault.json",
        &["Older Vault", "Open Vault"],
    );
    assert_eq!(
        detect_open_vault_from(&json),
        Some(dir.path().join("Open Vault"))
    );
}

#[test]
fn without_an_open_vault_takes_the_most_recent_one() {
    let dir = tempfile::tempdir().unwrap();
    let json = obsidian_json(
        dir.path(),
        "no-open-vault.json",
        &["Older Vault", "Newest Vault"],
    );
    assert_eq!(
        detect_open_vault_from(&json),
        Some(dir.path().join("Newest Vault"))
    );
}

#[test]
fn ignores_vaults_whose_folder_is_gone() {
    let dir = tempfile::tempdir().unwrap();
    let json = obsidian_json(dir.path(), "open-vault-missing.json", &["Older Vault"]);
    assert_eq!(
        detect_open_vault_from(&json),
        Some(dir.path().join("Older Vault"))
    );

    let json = obsidian_json(dir.path(), "no-open-vault.json", &[]);
    fs::remove_dir(dir.path().join("Older Vault")).unwrap();
    assert_eq!(detect_open_vault_from(&json), None);
}

#[test]
fn malformed_or_missing_obsidian_json_gives_none() {
    let dir = tempfile::tempdir().unwrap();
    let json = obsidian_json(dir.path(), "malformed.json", &[]);
    assert_eq!(detect_open_vault_from(&json), None);
    assert_eq!(detect_open_vault_from(&dir.path().join("nope.json")), None);
    fs::write(&json, r#"{"frame": "hidden"}"#).unwrap();
    assert_eq!(detect_open_vault_from(&json), None);
}

// ---- templates_folder ------------------------------------------------------------------

#[test]
fn reads_the_templates_folder_from_templates_json() {
    let vault = fixture_vault();
    assert_eq!(templates_folder(&vault.root), "Templates");

    vault.write(
        ".obsidian/templates.json",
        r#"{"folder": "/Meta/My Templates/"}"#,
    );
    assert_eq!(templates_folder(&vault.root), "Meta/My Templates");
}

#[test]
fn templates_folder_falls_back_to_the_default() {
    let vault = fixture_vault();
    fs::remove_file(vault.path(".obsidian/templates.json")).unwrap();
    assert_eq!(templates_folder(&vault.root), DEFAULT_TEMPLATES_FOLDER);

    vault.write(".obsidian/templates.json", r#"{"folder": ""}"#);
    assert_eq!(templates_folder(&vault.root), DEFAULT_TEMPLATES_FOLDER);

    vault.write(".obsidian/templates.json", "not json");
    assert_eq!(templates_folder(&vault.root), DEFAULT_TEMPLATES_FOLDER);
}

// ---- find / generate Journal Template --------------------------------------------------

#[test]
fn finds_an_existing_journal_template() {
    let vault = fixture_vault();
    assert_eq!(
        find_journal_template(&vault.root).as_deref(),
        Some("Templates/Journal Template.md")
    );
}

#[test]
fn no_journal_template_in_a_custom_templates_folder() {
    let vault = fixture_vault();
    vault.write(".obsidian/templates.json", r#"{"folder": "Meta"}"#);
    assert_eq!(find_journal_template(&vault.root), None);
}

#[test]
fn generates_the_journal_template_in_the_templates_folder() {
    let vault = fixture_vault();
    vault.write(
        ".obsidian/templates.json",
        r#"{"folder": "Meta/Templates"}"#,
    );
    let rel = generate_journal_template(&vault.root).unwrap();
    assert_eq!(rel, "Meta/Templates/Journal Template.md");
    assert_eq!(vault.read(&rel), JOURNAL_TEMPLATE_CONTENT);
    assert_eq!(
        find_journal_template(&vault.root).as_deref(),
        Some(rel.as_str())
    );
}

#[test]
fn generating_never_overwrites_an_existing_template() {
    let vault = fixture_vault();
    vault.write("Templates/Journal Template.md", "my own template\n");
    let rel = generate_journal_template(&vault.root).unwrap();
    assert_eq!(rel, "Templates/Journal Template.md");
    assert_eq!(vault.read(&rel), "my own template\n");
}

#[test]
fn generated_template_works_for_the_journal_target() {
    let vault = fixture_vault();
    fs::remove_file(vault.path("Templates/Journal Template.md")).unwrap();
    let rel = generate_journal_template(&vault.root).unwrap();
    let settings = qc_core::Settings::new_with_journal(vault.root.clone(), Some(rel));
    let outcome = qc_core::send(&settings, "Journal", "First capture", now()).unwrap();
    assert_eq!(
        fs::read_to_string(outcome.path).unwrap(),
        "---\ncreated: \"2026-11-27\"\ntags:\n  - journal\n---\nFirst capture\n"
    );
}
