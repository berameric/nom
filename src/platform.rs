use std::path::PathBuf;

/// Normalized OS-arch target string matching the Nano-Opto release API.
pub fn current_target() -> String {
    let os = match std::env::consts::OS {
        "macos" => "darwin",
        other => other,
    };
    let arch = match std::env::consts::ARCH {
        "aarch64" => "arm64",
        other => other,
    };
    format!("{}-{}", os, arch)
}

#[derive(Debug, Clone)]
pub struct NomPaths {
    pub config_dir: PathBuf,
    pub nom_home: PathBuf,
}

impl NomPaths {
    pub fn detect() -> Result<Self, String> {
        let home = std::env::var("HOME")
            .or_else(|_| std::env::var("USERPROFILE"))
            .map(PathBuf::from)
            .map_err(|_| "Could not determine HOME directory".to_string())?;
        Ok(Self::from_home(home))
    }

    pub fn from_home(home: PathBuf) -> Self {
        Self {
            config_dir: home.join(".config").join("nom"),
            nom_home: home.join(".nom"),
        }
    }

    pub fn config_file(&self) -> PathBuf {
        self.config_dir.join("config.toml")
    }

    pub fn bin_dir(&self) -> PathBuf {
        self.nom_home.join("bin")
    }

    pub fn state_file(&self) -> PathBuf {
        self.nom_home.join("installed.json")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn current_target_is_non_empty_os_arch_pair() {
        let t = current_target();
        let parts: Vec<&str> = t.split('-').collect();
        assert_eq!(parts.len(), 2, "target was: {}", t);
        assert!(!parts[0].is_empty() && !parts[1].is_empty());
    }

    #[test]
    fn nom_paths_derive_expected_locations() {
        let p = NomPaths::from_home(PathBuf::from("/tmp/fakehome"));
        assert_eq!(p.config_file(), PathBuf::from("/tmp/fakehome/.config/nom/config.toml"));
        assert_eq!(p.bin_dir(), PathBuf::from("/tmp/fakehome/.nom/bin"));
        assert_eq!(p.state_file(), PathBuf::from("/tmp/fakehome/.nom/installed.json"));
    }
}
