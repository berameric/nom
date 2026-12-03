use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct InstalledTool {
    pub name: String,
    pub version: String,
    pub target: String,
    pub binary_name: String,
    pub sha256: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct InstalledState {
    pub tools: BTreeMap<String, InstalledTool>,
}

impl InstalledState {
    pub fn load(path: &Path) -> Result<Self, String> {
        if !path.exists() {
            return Ok(Self::default());
        }
        let raw = fs::read_to_string(path)
            .map_err(|e| format!("Failed to read state {}: {}", path.display(), e))?;
        serde_json::from_str(&raw)
            .map_err(|e| format!("Corrupt state file {}: {}", path.display(), e))
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create state dir: {}", e))?;
        }
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| format!("Failed to serialize state: {}", e))?;
        fs::write(path, json)
            .map_err(|e| format!("Failed to write state {}: {}", path.display(), e))
    }

    pub fn record(&mut self, tool: InstalledTool) {
        self.tools.insert(tool.name.clone(), tool);
    }

    pub fn remove(&mut self, name: &str) -> Option<InstalledTool> {
        self.tools.remove(name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn state_persists_records_and_removals() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("installed.json");

        let mut st = InstalledState::load(&path).unwrap();
        assert!(st.tools.is_empty());

        st.record(InstalledTool {
            name: "jash".into(),
            version: "0.1.0".into(),
            target: "darwin-arm64".into(),
            binary_name: "jash".into(),
            sha256: "deadbeef".into(),
        });
        st.save(&path).unwrap();

        let mut loaded = InstalledState::load(&path).unwrap();
        assert_eq!(loaded.tools.len(), 1);
        assert_eq!(loaded.tools["jash"].version, "0.1.0");

        assert!(loaded.remove("jash").is_some());
        loaded.save(&path).unwrap();
        assert!(InstalledState::load(&path).unwrap().tools.is_empty());
    }
}
