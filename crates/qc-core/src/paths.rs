//! Joining the vault-relative, forward-slash paths used in the settings onto a Vault folder.

use std::path::{Path, PathBuf};

/// Joins a vault-relative path (`/` or `\` separated, leading slashes ignored) onto `vault`.
/// Empty and `.` segments are dropped, so `""` yields the Vault itself.
pub(crate) fn vault_join(vault: &Path, relative: &str) -> PathBuf {
    let mut path = vault.to_path_buf();
    for segment in relative.split(['/', '\\']) {
        let segment = segment.trim();
        if !segment.is_empty() && segment != "." {
            path.push(segment);
        }
    }
    path
}

/// Absolute path of a Target's Template, or `None` if no (non-blank) Template is configured.
pub(crate) fn template_path(vault: &Path, template: Option<&str>) -> Option<PathBuf> {
    template
        .filter(|t| !t.trim().is_empty())
        .map(|t| vault_join(vault, t))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joins_forward_slash_paths() {
        let vault = Path::new(r"C:\Vault");
        assert_eq!(
            vault_join(vault, "Templates/Journal Template.md"),
            Path::new(r"C:\Vault\Templates\Journal Template.md")
        );
        assert_eq!(
            vault_join(vault, "/Daily//x.md"),
            Path::new(r"C:\Vault\Daily\x.md")
        );
        assert_eq!(
            vault_join(vault, r"\Daily\x.md"),
            Path::new(r"C:\Vault\Daily\x.md")
        );
        assert_eq!(vault_join(vault, ""), vault);
        assert_eq!(vault_join(vault, "./a"), Path::new(r"C:\Vault\a"));
    }

    #[test]
    fn blank_template_counts_as_none() {
        let vault = Path::new(r"C:\Vault");
        assert_eq!(template_path(vault, None), None);
        assert_eq!(template_path(vault, Some("  ")), None);
        assert_eq!(
            template_path(vault, Some("T.md")),
            Some(PathBuf::from(r"C:\Vault\T.md"))
        );
    }
}
