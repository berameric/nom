use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Config {
    pub server_url: String,
    pub token: String,
}

impl Config {
    pub fn normalized_server(&self) -> String {
        self.server_url.trim_end_matches('/').to_string()
    }

    pub fn load(path: &Path) -> Result<Option<Self>, String> {
        if !path.exists() {
            return Ok(None);
        }
        let raw = fs::read_to_string(path)
            .map_err(|e| format!("Failed to read config {}: {}", path.display(), e))?;
        let cfg: Config = toml::from_str(&raw)
            .map_err(|e| format!("Invalid config {}: {}", path.display(), e))?;
        Ok(Some(cfg))
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create config dir: {}", e))?;
        }
        let content = toml::to_string_pretty(self)
            .map_err(|e| format!("Failed to serialize config: {}", e))?;
        fs::write(path, content)
            .map_err(|e| format!("Failed to write config {}: {}", path.display(), e))?;

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o600));
        }

        Ok(())
    }

    pub fn remove(path: &Path) -> Result<bool, String> {
        if !path.exists() {
            return Ok(false);
        }
        fs::remove_file(path)
            .map_err(|e| format!("Failed to remove config {}: {}", path.display(), e))?;
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn config_roundtrip_and_remove() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("nom").join("config.toml");

        assert!(Config::load(&path).unwrap().is_none());

        let cfg = Config {
            server_url: "https://lab.nanoopto.edu/".into(),
            token: "nom_secret_123".into(),
        };
        cfg.save(&path).unwrap();

        let loaded = Config::load(&path).unwrap().unwrap();
        assert_eq!(loaded, cfg);
        assert_eq!(loaded.normalized_server(), "https://lab.nanoopto.edu");

        assert!(Config::remove(&path).unwrap());
        assert!(!Config::remove(&path).unwrap());
    }
}
