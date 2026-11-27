//! Working out where a Capture for a Target would go, without writing anything.

mod common;

use std::path::PathBuf;

use common::*;
use qc_core::{CoreError, Destination, resolve};

fn resolve_one(
    vault: &TestVault,
    target: qc_core::Target,
    now: chrono::NaiveDateTime,
) -> Destination {
    let settings = settings_with(&vault.root, vec![target]);
    resolve(&settings, &settings.targets[0], now).unwrap()
}

// ---- New-note mode ---------------------------------------------------------------------

#[test]
fn new_note_goes_to_the_vault_root_with_the_rendered_filename() {
    let vault = fixture_vault();
    let dest = resolve_one(
        &vault,
        new_note_target("Journal", "", "{{date:YYYY-MM-DD HHmm}}", None),
        now(),
    );
    assert_eq!(
        dest,
        Destination::NewNote {
            path: vault.path("2026-11-27 1912.md")
        }
    );
}

#[test]
fn new_note_in_a_folder_that_does_not_exist_yet() {
    let vault = fixture_vault();
    let dest = resolve_one(
        &vault,
        new_note_target("J", "/Journal/Entries/", "{{date}}", None),
        now(),
    );
    assert_eq!(dest.path(), vault.path("Journal/Entries/2026-11-27.md"));
    assert!(
        !vault.path("Journal/Entries").exists(),
        "resolve must not create anything"
    );
}

#[test]
fn md_extension_is_not_doubled() {
    let vault = fixture_vault();
    let dest = resolve_one(
        &vault,
        new_note_target("J", "Inbox", "{{date}} idea.md", None),
        now(),
    );
    assert_eq!(dest.path(), vault.path("Inbox/2026-11-27 idea.md"));
}

#[test]
fn collisions_get_a_number_suffix() {
    let vault = fixture_vault();
    let target = || new_note_target("J", "", "{{date:YYYY-MM-DD HHmm}}", None);
    vault.write("2026-11-27 1912.md", "taken");
    assert_eq!(
        resolve_one(&vault, target(), now()).path(),
        vault.path("2026-11-27 1912 2.md")
    );
    vault.write("2026-11-27 1912 2.md", "taken too");
    assert_eq!(
        resolve_one(&vault, target(), now()).path(),
        vault.path("2026-11-27 1912 3.md")
    );
}

#[test]
fn characters_windows_forbids_in_file_names_are_replaced() {
    let vault = fixture_vault();
    let dest = resolve_one(
        &vault,
        new_note_target("J", "", "{{date}} {{time}}", None),
        now(),
    );
    assert_eq!(dest.path(), vault.path("2026-11-27 19-12.md"));
}

#[test]
fn target_vault_override_is_used() {
    let vault = fixture_vault();
    let other = vault.dir.path().join("Other Vault");
    std::fs::create_dir(&other).unwrap();
    let mut target = new_note_target("J", "", "{{date}}", None);
    target.vault = Some(other.clone());
    assert_eq!(
        resolve_one(&vault, target, now()).path(),
        other.join("2026-11-27.md")
    );
}

#[test]
fn missing_vault_is_an_error() {
    let vault = fixture_vault();
    let missing = vault.dir.path().join("Missing Vault");
    let settings = settings_with(&missing, vec![new_note_target("J", "", "{{date}}", None)]);
    let err = resolve(&settings, &settings.targets[0], now()).unwrap_err();
    assert!(matches!(err, CoreError::VaultMissing(p) if p == missing));
}

// ---- Append mode, Path Pattern ---------------------------------------------------------

#[test]
fn path_pattern_finds_the_existing_daily_note() {
    let vault = fixture_vault();
    let dest = resolve_one(
        &vault,
        append_path_target("Daily", "Daily/{{date}}.md", "- ", None),
        now(),
    );
    let path = vault.path("Daily/2026-11-27.md");
    assert_eq!(
        dest,
        Destination::Append {
            path: path.clone(),
            matches: vec![path]
        }
    );
}

#[test]
fn path_pattern_without_a_note_creates_one_there() {
    let vault = fixture_vault();
    let dest = resolve_one(
        &vault,
        append_path_target("Daily", "Daily/{{date}}.md", "- ", None),
        at(2026, 11, 28, 8, 0),
    );
    assert_eq!(
        dest,
        Destination::AppendToNew {
            path: vault.path("Daily/2026-11-28.md")
        }
    );
}

#[test]
fn path_pattern_gets_md_appended() {
    let vault = fixture_vault();
    let dest = resolve_one(
        &vault,
        append_path_target("Daily", "/Daily/{{date}}", "", None),
        now(),
    );
    assert_eq!(dest.path(), vault.path("Daily/2026-11-27.md"));
    assert!(matches!(dest, Destination::Append { .. }));
}

// ---- Append mode, Property Rule --------------------------------------------------------

fn matches_of(dest: &Destination) -> Vec<PathBuf> {
    match dest {
        Destination::Append { path, matches } => {
            assert_eq!(&matches[0], path, "matches[0] must be the chosen note");
            matches.clone()
        }
        other => panic!("expected Append, got {other:?}"),
    }
}

#[test]
fn several_matches_are_sorted_newest_first() {
    let vault = fixture_vault();
    vault.set_mtime("Journal/2026-11-27 Morning.md", 1_800_000_000);
    vault.set_mtime("Journal/2026-11-27 Evening.md", 1_700_000_000);
    let dest = resolve_one(&vault, journal_today_target("Journal", false), now());
    assert_eq!(
        matches_of(&dest),
        vec![
            vault.path("Journal/2026-11-27 Morning.md"),
            vault.path("Journal/2026-11-27 Evening.md"),
        ]
    );

    vault.set_mtime("Journal/2026-11-27 Evening.md", 1_900_000_000);
    let dest = resolve_one(&vault, journal_today_target("Journal", false), now());
    assert_eq!(dest.path(), vault.path("Journal/2026-11-27 Evening.md"));
}

#[test]
fn subfolders_are_searched_only_when_enabled() {
    let vault = fixture_vault();
    vault.set_mtime("Journal/2026-11-27 Morning.md", 1_700_000_000);
    vault.set_mtime("Journal/2026-11-27 Evening.md", 1_700_000_100);
    vault.set_mtime("Journal/Archive/2026-11-27 Archived.md", 1_700_000_200);
    let dest = resolve_one(&vault, journal_today_target("Journal", true), now());
    assert_eq!(
        matches_of(&dest),
        vec![
            vault.path("Journal/Archive/2026-11-27 Archived.md"),
            vault.path("Journal/2026-11-27 Evening.md"),
            vault.path("Journal/2026-11-27 Morning.md"),
        ]
    );
}

#[test]
fn whole_vault_search_skips_trash_non_markdown_and_broken_notes() {
    let vault = fixture_vault();
    let dest = resolve_one(&vault, journal_today_target("", true), now());
    let mut found = matches_of(&dest);
    found.sort();
    let mut expected = vec![
        vault.path("Journal/2026-11-27 Evening.md"),
        vault.path("Journal/2026-11-27 Morning.md"),
        vault.path("Journal/Archive/2026-11-27 Archived.md"),
    ];
    expected.sort();
    assert_eq!(found, expected);
}

#[test]
fn notes_in_the_obsidian_folder_are_skipped() {
    let vault = fixture_vault();
    vault.write(
        ".obsidian/plugins/x/note.md",
        "---\ncreated: \"2026-11-28\"\ntags: [journal]\n---\n",
    );
    let dest = resolve_one(
        &vault,
        journal_today_target("", true),
        at(2026, 11, 28, 9, 0),
    );
    assert!(matches!(dest, Destination::AppendToNew { .. }), "{dest:?}");
}

#[test]
fn single_match_on_another_day() {
    let vault = fixture_vault();
    let dest = resolve_one(
        &vault,
        journal_today_target("Journal", false),
        at(2026, 11, 26, 21, 0),
    );
    assert_eq!(
        matches_of(&dest),
        vec![vault.path("Journal/2026-11-26 Journal.md")]
    );
}

#[test]
fn no_match_creates_the_note_at_create_at_relative_to_the_vault() {
    let vault = fixture_vault();
    let dest = resolve_one(
        &vault,
        journal_today_target("Journal", false),
        at(2026, 11, 28, 7, 30),
    );
    assert_eq!(
        dest,
        Destination::AppendToNew {
            path: vault.path("Journal/2026-11-28 Journal.md")
        }
    );
}

#[test]
fn root_folder_without_subfolders_only_looks_at_root_notes() {
    let vault = fixture_vault();
    let dest = resolve_one(&vault, journal_today_target("", false), now());
    assert_eq!(dest.path(), vault.path("Journal/2026-11-27 Journal.md"));
    assert!(matches!(dest, Destination::AppendToNew { .. }));
}

#[test]
fn missing_search_folder_means_no_match() {
    let vault = fixture_vault();
    let dest = resolve_one(&vault, journal_today_target("Nope", true), now());
    assert!(matches!(dest, Destination::AppendToNew { .. }));
}

#[test]
fn crlf_frontmatter_is_read() {
    let vault = fixture_vault();
    let target = append_property_target(
        "Inbox",
        "Inbox",
        false,
        vec![contains("tags", "inbox")],
        "Inbox/Inbox.md",
        None,
    );
    let dest = resolve_one(&vault, target, now());
    assert_eq!(matches_of(&dest), vec![vault.path("Inbox/Inbox.md")]);
}

#[test]
fn only_the_frontmatter_is_read() {
    let vault = fixture_vault();
    // A body that isn't valid UTF-8 would make reading the whole file as text fail.
    let mut bytes = b"---\ncreated: \"2026-11-27\"\ntags: [journal]\n---\n".to_vec();
    bytes.extend(std::iter::repeat_n(0xffu8, 100_000));
    vault.write("Journal/Binary body.md", bytes);
    let dest = resolve_one(&vault, journal_today_target("Journal", false), now());
    assert!(matches_of(&dest).contains(&vault.path("Journal/Binary body.md")));
}

#[test]
fn equals_condition_value_is_rendered_with_date_formats() {
    let vault = fixture_vault();
    vault.write("Weekly/W48.md", "---\nweek: \"2026-W48\"\n---\n");
    let target = append_property_target(
        "Weekly",
        "Weekly",
        false,
        vec![equals("week", "{{date:YYYY-[W]ww}}")],
        "Weekly/{{date:YYYY-[W]ww}}.md",
        None,
    );
    let dest = resolve_one(&vault, target, now());
    assert_eq!(matches_of(&dest), vec![vault.path("Weekly/W48.md")]);
}
