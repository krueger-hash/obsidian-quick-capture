//! Sending a Capture: writing it into the Vault.

mod common;

use std::path::{Path, PathBuf};

use common::*;
use qc_core::{CoreError, SendOutcome, Settings, Target, send};

const JOURNAL_TEMPLATE: &str = "Templates/Journal Template.md";
const DAILY_TEMPLATE: &str = "Templates/Daily Note Template.md";

fn settings(vault: &TestVault, targets: Vec<Target>) -> Settings {
    settings_with(&vault.root, targets)
}

/// All files in the vault, relative, sorted, with their contents.
fn snapshot(root: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    fn walk(dir: &Path, root: &Path, out: &mut Vec<(PathBuf, Vec<u8>)>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(&path, root, out);
            } else {
                let content = std::fs::read(&path).unwrap();
                out.push((path.strip_prefix(root).unwrap().to_path_buf(), content));
            }
        }
    }
    let mut out = Vec::new();
    walk(root, root, &mut out);
    out.sort();
    out
}

// ---- Errors: nothing is written --------------------------------------------------------

#[test]
fn whitespace_only_capture_is_rejected_and_nothing_written() {
    let vault = fixture_vault();
    let s = settings(
        &vault,
        vec![new_note_target("Journal", "New", "{{date}}", None)],
    );
    let before = snapshot(&vault.root);
    for capture in ["", "   ", " \n\t\r\n "] {
        assert!(matches!(
            send(&s, "Journal", capture, now()),
            Err(CoreError::EmptyCapture)
        ));
    }
    assert_eq!(snapshot(&vault.root), before);
}

#[test]
fn unknown_target_is_rejected() {
    let vault = fixture_vault();
    let s = settings(
        &vault,
        vec![new_note_target("Journal", "", "{{date}}", None)],
    );
    let err = send(&s, "Nope", "Hello", now()).unwrap_err();
    assert!(matches!(err, CoreError::UnknownTarget(name) if name == "Nope"));
}

#[test]
fn missing_vault_is_rejected() {
    let vault = fixture_vault();
    let missing = vault.dir.path().join("Gone");
    let s = settings_with(
        &missing,
        vec![new_note_target("Journal", "", "{{date}}", None)],
    );
    let err = send(&s, "Journal", "Hello", now()).unwrap_err();
    assert!(matches!(err, CoreError::VaultMissing(p) if p == missing));
    assert!(!missing.exists());
}

#[test]
fn missing_template_is_rejected_and_nothing_written() {
    let vault = fixture_vault();
    let s = settings(
        &vault,
        vec![
            new_note_target(
                "Journal",
                "New Folder",
                "{{date}}",
                Some("Templates/Nope.md"),
            ),
            append_path_target(
                "Daily",
                "Daily/{{date}}.md",
                "- ",
                Some("Templates/Nope.md"),
            ),
        ],
    );
    let before = snapshot(&vault.root);
    let err = send(&s, "Journal", "Hello", now()).unwrap_err();
    assert!(matches!(err, CoreError::TemplateMissing(p) if p == vault.path("Templates/Nope.md")));
    let err = send(&s, "Daily", "Hello", at(2026, 11, 28, 8, 0)).unwrap_err();
    assert!(matches!(err, CoreError::TemplateMissing(_)));
    assert_eq!(snapshot(&vault.root), before);
    assert!(!vault.path("New Folder").exists());
}

#[test]
fn missing_template_does_not_matter_when_appending_to_an_existing_note() {
    let vault = fixture_vault();
    let s = settings(
        &vault,
        vec![append_path_target(
            "Daily",
            "Daily/{{date}}.md",
            "- ",
            Some("Templates/Nope.md"),
        )],
    );
    assert!(send(&s, "Daily", "Hello", now()).is_ok());
}

// ---- New-note mode ---------------------------------------------------------------------

#[test]
fn new_note_from_the_journal_template() {
    let vault = fixture_vault();
    let s = Settings::new_with_journal(vault.root.clone(), Some(JOURNAL_TEMPLATE.to_string()));
    let outcome = send(&s, "Journal", "Had a good idea.", now()).unwrap();
    assert_eq!(
        outcome,
        SendOutcome {
            path: vault.path("2026-11-27 1912.md"),
            created: true
        }
    );
    assert_eq!(
        vault.read("2026-11-27 1912.md"),
        "---\ncreated: \"2026-11-27\"\ntags:\n  - journal\n---\nHad a good idea.\n"
    );
}

#[test]
fn new_note_without_template_is_just_the_capture() {
    let vault = fixture_vault();
    let s = Settings::new_with_journal(vault.root.clone(), None);
    send(&s, "Journal", "Just this", now()).unwrap();
    assert_eq!(vault.read("2026-11-27 1912.md"), "Just this\n");
}

#[test]
fn template_without_capture_placeholder_gets_the_capture_at_the_end() {
    let vault = fixture_vault();
    let s = settings(
        &vault,
        vec![new_note_target(
            "Notes",
            "Notes",
            "{{date}} note",
            Some(DAILY_TEMPLATE),
        )],
    );
    let outcome = send(&s, "Notes", "First entry", now()).unwrap();
    assert_eq!(outcome.path, vault.path("Notes/2026-11-27 note.md"));
    assert_eq!(
        vault.read("Notes/2026-11-27 note.md"),
        "---\ncreated: \"2026-11-27\"\ntags:\n  - daily\n---\n# 2026-11-27 note\n\nFriday, November 27th 2026\n\n## Log\nFirst entry\n"
    );
}

#[test]
fn template_without_trailing_newline_still_puts_the_capture_on_its_own_line() {
    let vault = fixture_vault();
    vault.write("Templates/Bare.md", "# {{title}}");
    let s = settings(
        &vault,
        vec![new_note_target("N", "", "Idea", Some("Templates/Bare.md"))],
    );
    send(&s, "N", "Text", now()).unwrap();
    assert_eq!(vault.read("Idea.md"), "# Idea\nText\n");
}

#[test]
fn title_is_the_final_stem_after_a_collision() {
    let vault = fixture_vault();
    vault.write("Templates/Titled.md", "# {{title}}\n{{capture}}\n");
    let s = settings(
        &vault,
        vec![new_note_target(
            "N",
            "",
            "Idea",
            Some("Templates/Titled.md"),
        )],
    );
    let first = send(&s, "N", "One", now()).unwrap();
    let second = send(&s, "N", "Two", now()).unwrap();
    assert_eq!(first.path, vault.path("Idea.md"));
    assert_eq!(second.path, vault.path("Idea 2.md"));
    assert_eq!(vault.read("Idea.md"), "# Idea\nOne\n");
    assert_eq!(vault.read("Idea 2.md"), "# Idea 2\nTwo\n");
}

#[test]
fn missing_folders_are_created() {
    let vault = fixture_vault();
    let s = settings(
        &vault,
        vec![new_note_target(
            "N",
            "Journal/2026/November",
            "{{date}}",
            None,
        )],
    );
    send(&s, "N", "Deep", now()).unwrap();
    assert_eq!(vault.read("Journal/2026/November/2026-11-27.md"), "Deep\n");
}

#[test]
fn placeholders_typed_in_the_capture_are_not_expanded() {
    let vault = fixture_vault();
    let s = Settings::new_with_journal(vault.root.clone(), Some(JOURNAL_TEMPLATE.to_string()));
    send(
        &s,
        "Journal",
        "Use {{date}} and {{title}} in templates",
        now(),
    )
    .unwrap();
    assert!(
        vault
            .read("2026-11-27 1912.md")
            .ends_with("---\nUse {{date}} and {{title}} in templates\n")
    );
}

#[test]
fn trailing_newlines_are_trimmed_and_line_endings_normalised() {
    let vault = fixture_vault();
    let s = Settings::new_with_journal(vault.root.clone(), None);
    send(&s, "Journal", "  Line one\r\nLine two  \r\n\r\n", now()).unwrap();
    assert_eq!(vault.read("2026-11-27 1912.md"), "  Line one\nLine two  \n");
}

#[test]
fn new_note_follows_crlf_line_endings_of_the_template() {
    let vault = fixture_vault();
    vault.write(
        "Templates/Windows.md",
        "---\r\ntags: [x]\r\n---\r\n{{capture}}\r\n",
    );
    let s = settings(
        &vault,
        vec![new_note_target("N", "", "W", Some("Templates/Windows.md"))],
    );
    send(&s, "N", "a\nb", now()).unwrap();
    assert_eq!(vault.read("W.md"), "---\r\ntags: [x]\r\n---\r\na\r\nb\r\n");
}

#[test]
fn new_note_mode_adds_no_line_prefix() {
    // Line Prefix is an Append-mode setting; New-note mode has none.
    let vault = fixture_vault();
    let s = settings(&vault, vec![new_note_target("N", "", "P", None)]);
    send(&s, "N", "- already a list item", now()).unwrap();
    assert_eq!(vault.read("P.md"), "- already a list item\n");
}

// ---- Append mode: existing Matching Note -----------------------------------------------

#[test]
fn appends_to_the_existing_daily_note_with_line_prefix() {
    let vault = fixture_vault();
    let before = vault.read("Daily/2026-11-27.md");
    let s = settings(
        &vault,
        vec![append_path_target(
            "Daily",
            "Daily/{{date}}.md",
            "- ",
            Some(DAILY_TEMPLATE),
        )],
    );
    let outcome = send(&s, "Daily", "Call the bank", now()).unwrap();
    assert_eq!(
        outcome,
        SendOutcome {
            path: vault.path("Daily/2026-11-27.md"),
            created: false
        }
    );
    assert_eq!(
        vault.read("Daily/2026-11-27.md"),
        format!("{before}- Call the bank\n")
    );
}

#[test]
fn only_the_first_line_gets_the_prefix() {
    let vault = fixture_vault();
    let before = vault.read("Daily/2026-11-27.md");
    let s = settings(
        &vault,
        vec![append_path_target(
            "Daily",
            "Daily/{{date}}.md",
            "- [ ] ",
            None,
        )],
    );
    send(&s, "Daily", "Buy milk\n  and eggs\n", now()).unwrap();
    assert_eq!(
        vault.read("Daily/2026-11-27.md"),
        format!("{before}- [ ] Buy milk\n  and eggs\n")
    );
}

#[test]
fn appending_to_a_crlf_note_uses_crlf() {
    let vault = fixture_vault();
    let s = settings(
        &vault,
        vec![append_path_target("Daily", "Daily/{{date}}.md", "- ", None)],
    );
    send(&s, "Daily", "One\nTwo", at(2026, 11, 26, 22, 0)).unwrap();
    assert_eq!(
        vault.read("Daily/2026-11-26.md"),
        "# 2026-11-26\r\n\r\n## Log\r\n- Wrote the spec\r\n- One\r\nTwo\r\n"
    );
}

#[test]
fn appending_to_a_note_without_trailing_newline_adds_one_first() {
    let vault = fixture_vault();
    let s = settings(
        &vault,
        vec![append_path_target("Daily", "Daily/{{date}}.md", "- ", None)],
    );
    send(&s, "Daily", "Next", at(2026, 11, 25, 22, 0)).unwrap();
    assert_eq!(
        vault.read("Daily/2026-11-25.md"),
        "# 2026-11-25\n\n## Log\n- No trailing newline here\n- Next\n"
    );
}

#[test]
fn appending_to_an_empty_note_adds_no_blank_line() {
    let vault = fixture_vault();
    vault.write("Daily/2026-11-29.md", "");
    let s = settings(
        &vault,
        vec![append_path_target("Daily", "Daily/{{date}}.md", "- ", None)],
    );
    send(&s, "Daily", "First", at(2026, 11, 29, 9, 0)).unwrap();
    assert_eq!(vault.read("Daily/2026-11-29.md"), "- First\n");
}

#[test]
fn appends_to_the_newest_property_match() {
    let vault = fixture_vault();
    vault.set_mtime("Journal/2026-11-27 Morning.md", 1_700_000_000);
    vault.set_mtime("Journal/2026-11-27 Evening.md", 1_800_000_000);
    let morning = vault.read("Journal/2026-11-27 Morning.md");
    let s = settings(&vault, vec![journal_today_target("Journal", false)]);
    let outcome = send(&s, "Journal today", "Evening thought", now()).unwrap();
    assert_eq!(outcome.path, vault.path("Journal/2026-11-27 Evening.md"));
    assert!(!outcome.created);
    assert_eq!(
        vault.read("Journal/2026-11-27 Evening.md"),
        "---\ncreated: 2026-11-27\ntags: [journal, evening]\nmood: 7\n---\nLong day.\n- Evening thought\n"
    );
    assert_eq!(vault.read("Journal/2026-11-27 Morning.md"), morning);
}

// ---- Append mode: no Matching Note -----------------------------------------------------

#[test]
fn missing_daily_note_is_created_from_the_template_then_appended() {
    let vault = fixture_vault();
    let s = settings(
        &vault,
        vec![append_path_target(
            "Daily",
            "Daily/{{date}}.md",
            "- ",
            Some(DAILY_TEMPLATE),
        )],
    );
    let outcome = send(&s, "Daily", "Early bird", at(2026, 11, 28, 6, 45)).unwrap();
    assert_eq!(
        outcome,
        SendOutcome {
            path: vault.path("Daily/2026-11-28.md"),
            created: true
        }
    );
    assert_eq!(
        vault.read("Daily/2026-11-28.md"),
        "---\ncreated: \"2026-11-28\"\ntags:\n  - daily\n---\n# 2026-11-28\n\nSaturday, November 28th 2026\n\n## Log\n- Early bird\n"
    );
}

#[test]
fn no_property_match_creates_the_note_with_capture_placeholder_and_prefix() {
    let vault = fixture_vault();
    let s = settings(&vault, vec![journal_today_target("Journal", false)]);
    let outcome = send(&s, "Journal today", "Fresh start", at(2026, 11, 28, 7, 0)).unwrap();
    assert!(outcome.created);
    assert_eq!(outcome.path, vault.path("Journal/2026-11-28 Journal.md"));
    assert_eq!(
        vault.read("Journal/2026-11-28 Journal.md"),
        "---\ncreated: \"2026-11-28\"\ntags:\n  - journal\n---\n- Fresh start\n"
    );

    // The note just created now matches the Property Rule, so the next Capture is appended.
    let next = send(&s, "Journal today", "Second", at(2026, 11, 28, 8, 0)).unwrap();
    assert_eq!(next.path, outcome.path);
    assert!(!next.created);
    assert!(
        vault
            .read("Journal/2026-11-28 Journal.md")
            .ends_with("- Fresh start\n- Second\n")
    );
}

#[test]
fn append_to_new_without_template_is_prefix_and_capture() {
    let vault = fixture_vault();
    let s = settings(
        &vault,
        vec![append_path_target(
            "Log",
            "Logs/{{date:YYYY-MM}}.md",
            "* ",
            None,
        )],
    );
    send(&s, "Log", "Entry", now()).unwrap();
    assert_eq!(vault.read("Logs/2026-11.md"), "* Entry\n");
}
