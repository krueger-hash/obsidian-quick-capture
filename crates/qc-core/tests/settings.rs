//! The settings model: TOML load/save, validation and Target bookkeeping.

mod common;

use std::fs;
use std::path::PathBuf;

use common::*;
use qc_core::settings::{DEFAULT_HOTKEY, DEFAULT_NEW_NOTE_FILENAME, JOURNAL_TARGET_NAME};
use qc_core::{
    ConditionOp, CoreError, MatchRule, Settings, Target, TargetMode, ValidationIssue,
    ValidationSeverity,
};

/// The example from the `settings` module doc comment, verbatim.
const DOC_EXAMPLE: &str = r#"
vault = 'C:\Users\me\Obsidian-Notes'
hotkey = "Ctrl+Alt+N"
autostart = true
always_on_top = true
check_updates = true
default_target = "Journal"

[[targets]]
name = "Journal"
mode = "new_note"
folder = ""
filename = "{{date:YYYY-MM-DD HHmm}}"
template = "Templates/Journal Template.md"

[[targets]]
name = "Daily"
mode = "append"
line_prefix = "- "
template = "Templates/Daily Note Template.md"
[targets.match]
kind = "path"
path = "Daily/{{date}}.md"

[[targets]]
name = "Journal today"
vault = 'D:\Other-Vault'          # optional per-Target Vault override
mode = "append"
[targets.match]
kind = "property"
folder = ""
include_subfolders = false
create_at = "{{date}} Journal.md"
conditions = [
  { property = "created", op = "equals", value = "{{date}}" },
  { property = "tags", op = "contains", value = "journal" },
]
"#;

fn write_temp(content: &str) -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.toml");
    fs::write(&path, content).unwrap();
    (dir, path)
}

fn doc_example() -> Settings {
    let (_dir, path) = write_temp(DOC_EXAMPLE);
    Settings::load(&path).unwrap()
}

fn issues_for<'a>(issues: &'a [ValidationIssue], field: &str) -> Vec<&'a ValidationIssue> {
    issues.iter().filter(|i| i.field == field).collect()
}

// ---- load ------------------------------------------------------------------------------

#[test]
fn doc_example_parses_into_all_three_target_shapes() {
    let s = doc_example();
    assert_eq!(s.vault, PathBuf::from(r"C:\Users\me\Obsidian-Notes"));
    assert_eq!(s.hotkey, "Ctrl+Alt+N");
    assert_eq!(s.default_target, "Journal");
    assert_eq!(s.targets.len(), 3);

    let journal = &s.targets[0];
    assert_eq!(journal.name, "Journal");
    assert_eq!(journal.vault, None);
    assert_eq!(
        journal.template.as_deref(),
        Some("Templates/Journal Template.md")
    );
    assert_eq!(
        journal.mode,
        TargetMode::NewNote {
            folder: String::new(),
            filename: "{{date:YYYY-MM-DD HHmm}}".to_string(),
        }
    );

    let daily = &s.targets[1];
    assert_eq!(
        daily.mode,
        TargetMode::Append {
            line_prefix: "- ".to_string(),
            match_rule: MatchRule::Path {
                path: "Daily/{{date}}.md".to_string()
            },
        }
    );

    let today = &s.targets[2];
    assert_eq!(today.vault, Some(PathBuf::from(r"D:\Other-Vault")));
    assert_eq!(today.template, None);
    let TargetMode::Append {
        line_prefix,
        match_rule:
            MatchRule::Property {
                folder,
                include_subfolders,
                conditions,
                create_at,
            },
    } = &today.mode
    else {
        panic!("expected a Property Rule, got {:?}", today.mode);
    };
    assert_eq!(line_prefix, "");
    assert_eq!(folder, "");
    assert!(!include_subfolders);
    assert_eq!(create_at, "{{date}} Journal.md");
    assert_eq!(conditions.len(), 2);
    assert_eq!(conditions[0].property, "created");
    assert_eq!(conditions[0].op, ConditionOp::Equals);
    assert_eq!(conditions[0].value, "{{date}}");
    assert_eq!(conditions[1].op, ConditionOp::Contains);
}

#[test]
fn optional_fields_get_defaults() {
    let (_dir, path) = write_temp(
        r#"
vault = 'C:\Vault'
default_target = "Inbox"

[[targets]]
name = "Inbox"
mode = "new_note"
filename = "{{date}}"

[[targets]]
name = "Log"
mode = "append"
[targets.match]
kind = "property"
create_at = "Log.md"
conditions = [{ property = "type", op = "equals", value = "log" }]
"#,
    );
    let s = Settings::load(&path).unwrap();
    assert_eq!(s.hotkey, DEFAULT_HOTKEY);
    assert!(s.autostart && s.always_on_top && s.check_updates);
    assert_eq!(
        s.targets[0].mode,
        TargetMode::NewNote {
            folder: String::new(),
            filename: "{{date}}".to_string()
        }
    );
    let TargetMode::Append {
        line_prefix,
        match_rule:
            MatchRule::Property {
                folder,
                include_subfolders,
                ..
            },
    } = &s.targets[1].mode
    else {
        panic!("expected a Property Rule");
    };
    assert_eq!(line_prefix, "");
    assert_eq!(folder, "");
    assert!(!include_subfolders);
}

#[test]
fn invalid_toml_is_a_settings_parse_error() {
    let (_dir, path) = write_temp("vault = \n[[targets]");
    assert!(matches!(
        Settings::load(&path),
        Err(CoreError::SettingsParse(_))
    ));
}

#[test]
fn unknown_mode_is_a_settings_parse_error() {
    let (_dir, path) = write_temp(
        "vault = 'C:\\V'\ndefault_target = \"A\"\n[[targets]]\nname = \"A\"\nmode = \"prepend\"\n",
    );
    assert!(matches!(
        Settings::load(&path),
        Err(CoreError::SettingsParse(_))
    ));
}

#[test]
fn missing_file_is_an_io_error() {
    let dir = tempfile::tempdir().unwrap();
    assert!(matches!(
        Settings::load(&dir.path().join("nope.toml")),
        Err(CoreError::Io { .. })
    ));
}

// ---- save ------------------------------------------------------------------------------

#[test]
fn save_then_load_round_trips_all_three_target_shapes() {
    let original = doc_example();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.toml");
    original.save(&path).unwrap();
    assert_eq!(Settings::load(&path).unwrap(), original);
}

#[test]
fn round_trip_keeps_non_default_values() {
    let mut s = doc_example();
    s.hotkey = "Ctrl+Shift+Space".to_string();
    s.autostart = false;
    s.always_on_top = false;
    s.check_updates = false;
    s.default_target = "Daily".to_string();
    if let TargetMode::Append {
        match_rule:
            MatchRule::Property {
                include_subfolders,
                folder,
                ..
            },
        line_prefix,
    } = &mut s.targets[2].mode
    {
        *include_subfolders = true;
        *folder = "Journal".to_string();
        *line_prefix = "- [ ] ".to_string();
    }
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.toml");
    s.save(&path).unwrap();
    assert_eq!(Settings::load(&path).unwrap(), s);
}

#[test]
fn save_creates_the_parent_folder_and_leaves_no_temp_file() {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("Quick Capture");
    let path = folder.join("settings.toml");
    doc_example().save(&path).unwrap();
    assert!(path.is_file());
    let names: Vec<_> = fs::read_dir(&folder)
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(names, vec!["settings.toml"]);
}

#[test]
fn save_overwrites_an_existing_file() {
    let (_dir, path) = write_temp("old content");
    let s = Settings::new_with_journal(PathBuf::from(r"C:\Vault"), None);
    s.save(&path).unwrap();
    assert_eq!(Settings::load(&path).unwrap(), s);
}

#[test]
fn saved_file_is_hand_editable_toml() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.toml");
    doc_example().save(&path).unwrap();
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains("[[targets]]"), "{text}");
    assert!(text.contains(r#"mode = "append""#), "{text}");
    assert!(text.contains(r#"kind = "property""#), "{text}");
}

// ---- default_path / new_with_journal ---------------------------------------------------

#[test]
fn default_path_is_in_appdata() {
    let path = Settings::default_path();
    assert!(path.ends_with(r"Quick Capture\settings.toml"), "{path:?}");
    if let Some(appdata) = std::env::var_os("APPDATA") {
        assert_eq!(
            path,
            PathBuf::from(appdata)
                .join("Quick Capture")
                .join("settings.toml")
        );
    }
}

#[test]
fn new_with_journal_matches_onboarding_defaults() {
    let s = Settings::new_with_journal(
        PathBuf::from(r"C:\Vault"),
        Some("Templates/Journal Template.md".to_string()),
    );
    assert_eq!(s.vault, PathBuf::from(r"C:\Vault"));
    assert_eq!(s.hotkey, DEFAULT_HOTKEY);
    assert!(s.autostart && s.always_on_top && s.check_updates);
    assert_eq!(s.default_target, JOURNAL_TARGET_NAME);
    assert_eq!(
        s.targets,
        vec![Target {
            name: JOURNAL_TARGET_NAME.to_string(),
            vault: None,
            template: Some("Templates/Journal Template.md".to_string()),
            mode: TargetMode::NewNote {
                folder: String::new(),
                filename: DEFAULT_NEW_NOTE_FILENAME.to_string(),
            },
        }]
    );
    assert!(
        Settings::new_with_journal(PathBuf::from(r"C:\Vault"), None).targets[0]
            .template
            .is_none()
    );
}

// ---- default_target / remove_target ----------------------------------------------------

fn three_targets() -> Settings {
    let mut s = settings_with(
        &PathBuf::from(r"C:\Vault"),
        vec![
            new_note_target("A", "", "{{date}}", None),
            new_note_target("B", "", "{{date}}", None),
            new_note_target("C", "", "{{date}}", None),
        ],
    );
    s.default_target = "B".to_string();
    s
}

#[test]
fn default_target_is_the_named_one() {
    assert_eq!(three_targets().default_target().name, "B");
}

#[test]
fn dangling_default_target_falls_back_to_the_first() {
    let mut s = three_targets();
    s.default_target = "Gone".to_string();
    assert_eq!(s.default_target().name, "A");
}

#[test]
fn removing_a_target_keeps_the_others_in_order() {
    let mut s = three_targets();
    s.remove_target("C").unwrap();
    let names: Vec<_> = s.targets.iter().map(|t| t.name.as_str()).collect();
    assert_eq!(names, ["A", "B"]);
    assert_eq!(s.default_target, "B");
}

#[test]
fn removing_the_default_target_makes_the_first_remaining_one_default() {
    let mut s = three_targets();
    s.remove_target("B").unwrap();
    assert_eq!(s.default_target, "A");

    let mut s = three_targets();
    s.default_target = "A".to_string();
    s.remove_target("A").unwrap();
    assert_eq!(s.default_target, "B");
}

#[test]
fn the_last_target_cannot_be_removed() {
    let mut s = Settings::new_with_journal(PathBuf::from(r"C:\Vault"), None);
    assert!(matches!(
        s.remove_target("Journal"),
        Err(CoreError::LastTarget)
    ));
    assert_eq!(s.targets.len(), 1);
}

#[test]
fn removing_an_unknown_target_is_an_error() {
    let mut s = three_targets();
    assert!(matches!(
        s.remove_target("Nope"),
        Err(CoreError::UnknownTarget(name)) if name == "Nope"
    ));
    assert_eq!(s.targets.len(), 3);
}

// ---- validate --------------------------------------------------------------------------

fn valid_settings(vault: &TestVault) -> Settings {
    settings_with(
        &vault.root,
        vec![
            new_note_target(
                "Journal",
                "",
                "{{date}}",
                Some("Templates/Journal Template.md"),
            ),
            append_path_target(
                "Daily",
                "Daily/{{date}}.md",
                "- ",
                Some("Templates/Daily Note Template.md"),
            ),
            journal_today_target("Journal", false),
        ],
    )
}

#[test]
fn valid_settings_have_no_issues() {
    let vault = fixture_vault();
    assert_eq!(valid_settings(&vault).validate(), vec![]);
}

#[test]
fn no_targets_is_an_error() {
    let vault = fixture_vault();
    let mut s = valid_settings(&vault);
    s.targets.clear();
    let issues = s.validate();
    let found = issues_for(&issues, "targets");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].severity, ValidationSeverity::Error);
    assert_eq!(found[0].target, None);
}

#[test]
fn empty_and_duplicate_names_are_errors() {
    let vault = fixture_vault();
    let mut s = valid_settings(&vault);
    s.targets[1].name = "  ".to_string();
    s.targets[2].name = "Journal".to_string();
    let issues = s.validate();
    let names = issues_for(&issues, "name");
    assert_eq!(names.len(), 2, "{issues:#?}");
    assert!(
        names
            .iter()
            .all(|i| i.severity == ValidationSeverity::Error)
    );
    assert!(names.iter().any(|i| i.target.as_deref() == Some("Journal")));
}

#[test]
fn unknown_default_target_is_an_error() {
    let vault = fixture_vault();
    let mut s = valid_settings(&vault);
    s.default_target = "Gone".to_string();
    let issues = s.validate();
    let found = issues_for(&issues, "default_target");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].severity, ValidationSeverity::Error);
}

#[test]
fn empty_patterns_are_errors() {
    let vault = fixture_vault();
    let s = settings_with(
        &vault.root,
        vec![
            new_note_target("A", "", " ", None),
            append_path_target("B", "", "", None),
            append_property_target(
                "C",
                "",
                false,
                vec![equals("created", "{{date}}")],
                "",
                None,
            ),
        ],
    );
    let issues = s.validate();
    for (target, field) in [
        ("A", "filename"),
        ("B", "match.path"),
        ("C", "match.create_at"),
    ] {
        let found = issues_for(&issues, field);
        assert_eq!(found.len(), 1, "{field}: {issues:#?}");
        assert_eq!(found[0].target.as_deref(), Some(target));
        assert_eq!(found[0].severity, ValidationSeverity::Error);
    }
}

#[test]
fn property_rule_needs_conditions_with_property_names() {
    let vault = fixture_vault();
    let s = settings_with(
        &vault.root,
        vec![
            append_property_target("None", "", false, vec![], "x.md", None),
            append_property_target("Blank", "", false, vec![equals(" ", "x")], "x.md", None),
        ],
    );
    let issues = s.validate();
    let found = issues_for(&issues, "match.conditions");
    assert_eq!(found.len(), 2, "{issues:#?}");
    assert!(
        found
            .iter()
            .all(|i| i.severity == ValidationSeverity::Error)
    );
}

#[test]
fn missing_vaults_and_templates_are_warnings() {
    let vault = fixture_vault();
    let mut s = valid_settings(&vault);
    s.targets[0].template = Some("Templates/Nope.md".to_string());
    s.targets[1].vault = Some(vault.dir.path().join("Missing Vault"));
    let issues = s.validate();
    assert!(
        issues
            .iter()
            .all(|i| i.severity == ValidationSeverity::Warning),
        "{issues:#?}"
    );
    let template = issues_for(&issues, "template");
    assert!(
        template
            .iter()
            .any(|i| i.target.as_deref() == Some("Journal"))
    );
    let vaults = issues_for(&issues, "vault");
    assert_eq!(vaults.len(), 1, "{issues:#?}");
    assert_eq!(vaults[0].target.as_deref(), Some("Daily"));

    s.vault = vault.dir.path().join("Also Missing");
    let issues = s.validate();
    assert!(
        issues_for(&issues, "vault")
            .iter()
            .any(|i| i.target.is_none())
    );
}

#[test]
fn issue_messages_are_not_empty() {
    let mut s = Settings::new_with_journal(PathBuf::from(r"Z:\definitely\missing"), None);
    s.default_target = "Gone".to_string();
    let issues = s.validate();
    assert!(!issues.is_empty());
    assert!(issues.iter().all(|i| !i.message.trim().is_empty()));
}
