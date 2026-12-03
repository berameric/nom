use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

/// Project-side `nom.toml` manifest placed in a lab tool's repository root
/// so `nom publish --version X.Y.Z` works with minimal flags.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProjectManifest {
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default = "default_kind")]
    pub kind: String,
    pub bin: String,
    #[serde(default)]
    pub binary_name: Option<String>,
}

fn default_kind() -> String {
    "cli".to_string()
}

impl ProjectManifest {
    pub fn load(path: &Path) -> Result<Self, String> {
        let raw = fs::read_to_string(path)
            .map_err(|e| format!("Failed to read {}: {}", path.display(), e))?;
        let manifest: Self = toml::from_str(&raw)
            .map_err(|e| format!("Invalid {}: {}", path.display(), e))?;
        if manifest.name.trim().is_empty() {
            return Err("nom.toml: `name` cannot be empty".into());
        }
        if manifest.bin.trim().is_empty() {
            return Err("nom.toml: `bin` cannot be empty".into());
        }
        Ok(manifest)
    }

    pub fn installed_binary_name(&self) -> &str {
        self.binary_name.as_deref().unwrap_or(&self.name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn parses_valid_nom_toml() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("nom.toml");
        fs::write(
            &path,
            r#"
name = "jash"
description = "Jarrell-Ash monochromator TUI"
bin = "target/release/jash"
"#,
        )
        .unwrap();

        let m = ProjectManifest::load(&path).unwrap();
        assert_eq!(m.name, "jash");
        assert_eq!(m.kind, "cli");
        assert_eq!(m.installed_binary_name(), "jash");
    }

    #[test]
    fn rejects_empty_name() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("nom.toml");
        fs::write(&path, "name = \"\"\nbin = \"foo\"\n").unwrap();
        assert!(ProjectManifest::load(&path).is_err());
    }
}
