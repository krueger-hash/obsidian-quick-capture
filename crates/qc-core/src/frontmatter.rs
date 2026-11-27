//! Reading a note's frontmatter properties (only the frontmatter block is read, never the whole
//! file) and evaluating Property Rule conditions against them. Internal to the crate.

use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::Path;

use yaml_rust2::{Yaml, YamlLoader, yaml::Hash};

use crate::ConditionOp;

/// Frontmatter larger than this is treated as "no frontmatter" so a note whose opening `---`
/// is never closed doesn't get read in full.
const MAX_FRONTMATTER_BYTES: u64 = 256 * 1024;

/// A note's frontmatter properties.
pub(crate) struct Properties(Hash);

/// A Property Rule condition whose value has already been rendered for "now".
pub(crate) struct Condition<'a> {
    pub property: &'a str,
    pub op: ConditionOp,
    pub value: String,
}

/// Reads the properties of the note at `path`. `None` if the note can't be read, has no
/// frontmatter, or its frontmatter isn't a valid YAML mapping.
pub(crate) fn read_properties(path: &Path) -> Option<Properties> {
    let file = File::open(path).ok()?;
    let text = read_frontmatter(BufReader::new(file)).ok()??;
    parse_properties(&text)
}

/// True if the note at `path` has frontmatter meeting all `conditions`.
pub(crate) fn note_matches(path: &Path, conditions: &[Condition]) -> bool {
    read_properties(path).is_some_and(|props| props.meet_all(conditions))
}

/// Returns the text between the opening and closing `---` lines, reading nothing past the
/// closing line. `None` if the note doesn't start with a frontmatter block.
fn read_frontmatter(reader: impl BufRead) -> io::Result<Option<String>> {
    let mut reader = reader.take(MAX_FRONTMATTER_BYTES);
    let mut line = Vec::new();

    reader.read_until(b'\n', &mut line)?;
    let first = line.strip_prefix("\u{feff}".as_bytes()).unwrap_or(&line);
    if !is_delimiter(first) {
        return Ok(None);
    }

    let mut block = Vec::new();
    loop {
        line.clear();
        if reader.read_until(b'\n', &mut line)? == 0 {
            // EOF (or size limit) before the closing `---`: not a frontmatter block.
            return Ok(None);
        }
        if is_delimiter(&line) {
            return Ok(String::from_utf8(block).ok());
        }
        block.extend_from_slice(&line);
    }
}

fn is_delimiter(line: &[u8]) -> bool {
    line.trim_ascii_end() == b"---"
}

fn parse_properties(text: &str) -> Option<Properties> {
    if text.trim().is_empty() {
        return Some(Properties(Hash::new()));
    }
    let mut docs = YamlLoader::load_from_str(text).ok()?;
    match docs.drain(..).next()? {
        Yaml::Hash(hash) => Some(Properties(hash)),
        _ => None,
    }
}

impl Properties {
    pub(crate) fn meet_all(&self, conditions: &[Condition]) -> bool {
        conditions
            .iter()
            .all(|c| self.meets(c.property, c.op, &c.value))
    }

    /// Property names are compared case-insensitively (Obsidian treats `Tags` and `tags` as
    /// the same property); values are compared exactly.
    fn get(&self, property: &str) -> Option<&Yaml> {
        let property = property.trim();
        self.0.iter().find_map(|(key, value)| {
            scalar_string(key)
                .filter(|k| k.trim().eq_ignore_ascii_case(property))
                .map(|_| value)
        })
    }

    fn meets(&self, property: &str, op: ConditionOp, expected: &str) -> bool {
        let Some(value) = self.get(property) else {
            return false;
        };
        let equals = |v: &Yaml| scalar_string(v).is_some_and(|s| s == expected);
        match (op, value) {
            (ConditionOp::Contains, Yaml::Array(items)) => items.iter().any(equals),
            (ConditionOp::Equals | ConditionOp::Contains, v) => equals(v),
        }
    }
}

/// A scalar property value as a string, the way it is written in the note. `None` for
/// lists, mappings and empty values.
fn scalar_string(value: &Yaml) -> Option<String> {
    match value {
        Yaml::String(s) | Yaml::Real(s) => Some(s.clone()),
        Yaml::Integer(i) => Some(i.to_string()),
        Yaml::Boolean(b) => Some(b.to_string()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frontmatter(text: &str) -> Option<String> {
        read_frontmatter(text.as_bytes()).unwrap()
    }

    fn props(yaml: &str) -> Properties {
        parse_properties(yaml).expect("valid frontmatter")
    }

    fn holds(yaml: &str, property: &str, op: ConditionOp, value: &str) -> bool {
        props(yaml).meets(property, op, value)
    }

    use ConditionOp::{Contains, Equals};

    #[test]
    fn extracts_the_block_between_the_delimiters() {
        assert_eq!(
            frontmatter("---\ncreated: x\n---\nbody\n").as_deref(),
            Some("created: x\n")
        );
        assert_eq!(
            frontmatter("---\r\na: 1\r\n---\r\nbody").as_deref(),
            Some("a: 1\r\n")
        );
        assert_eq!(frontmatter("---\n---\n").as_deref(), Some(""));
        assert_eq!(
            frontmatter("\u{feff}---\na: 1\n---\n").as_deref(),
            Some("a: 1\n")
        );
    }

    #[test]
    fn no_block_without_opening_or_closing_delimiter() {
        assert_eq!(frontmatter("a: 1\n---\n"), None);
        assert_eq!(frontmatter("\n---\na: 1\n---\n"), None);
        assert_eq!(frontmatter("---\na: 1\nno end"), None);
        assert_eq!(frontmatter(""), None);
    }

    #[test]
    fn stops_reading_at_the_closing_delimiter() {
        // Bytes after the frontmatter (here: invalid UTF-8) are never looked at.
        let mut bytes = b"---\na: 1\n---\n".to_vec();
        bytes.extend_from_slice(&[0xff, 0xfe, 0x00, 0x80]);
        let mut reader = &bytes[..];
        assert_eq!(
            read_frontmatter(&mut reader).unwrap().as_deref(),
            Some("a: 1\n")
        );
        assert_eq!(reader, &[0xff, 0xfe, 0x00, 0x80]);
    }

    #[test]
    fn malformed_or_non_mapping_frontmatter_has_no_properties() {
        assert!(parse_properties("created: \"2026\ntags: [journal\n").is_none());
        assert!(parse_properties("- just\n- a list\n").is_none());
        assert!(parse_properties("just text").is_none());
    }

    #[test]
    fn equals_compares_scalars_as_strings() {
        assert!(holds(
            "created: \"2026-11-27\"",
            "created",
            Equals,
            "2026-11-27"
        ));
        assert!(holds(
            "created: 2026-11-27",
            "created",
            Equals,
            "2026-11-27"
        ));
        assert!(holds("mood: 7", "mood", Equals, "7"));
        assert!(holds("rating: 4.5", "rating", Equals, "4.5"));
        assert!(holds("done: true", "done", Equals, "true"));
        assert!(!holds(
            "created: 2026-11-26",
            "created",
            Equals,
            "2026-11-27"
        ));
        assert!(!holds("tags: [a]", "tags", Equals, "a"));
        assert!(!holds("created:", "created", Equals, ""));
        assert!(!holds("other: x", "created", Equals, "x"));
    }

    #[test]
    fn contains_checks_list_items_or_an_equal_scalar() {
        assert!(holds(
            "tags:\n  - daily\n  - journal\n",
            "tags",
            Contains,
            "journal"
        ));
        assert!(holds(
            "tags: [journal, evening]",
            "tags",
            Contains,
            "evening"
        ));
        assert!(holds("tags: journal", "tags", Contains, "journal"));
        assert!(!holds("tags: [meeting]", "tags", Contains, "journal"));
        assert!(!holds("tags: journaling", "tags", Contains, "journal"));
        assert!(!holds("tags: []", "tags", Contains, "journal"));
    }

    #[test]
    fn property_names_are_case_insensitive() {
        assert!(holds("Tags: [journal]", "tags", Contains, "journal"));
        assert!(holds("created: x", " Created ", Equals, "x"));
    }

    #[test]
    fn all_conditions_must_hold() {
        let p = props("created: 2026-11-27\ntags: [journal]\n");
        let cond = |property, op, value: &str| Condition {
            property,
            op,
            value: value.to_string(),
        };
        assert!(p.meet_all(&[
            cond("created", Equals, "2026-11-27"),
            cond("tags", Contains, "journal"),
        ]));
        assert!(!p.meet_all(&[
            cond("created", Equals, "2026-11-27"),
            cond("tags", Contains, "meeting"),
        ]));
    }
}
