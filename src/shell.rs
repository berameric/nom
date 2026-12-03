use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const PATH_MARKER: &str = "# Added by nom (Nano-Opto Manager)";

pub fn is_dir_in_path(dir: &Path) -> bool {
    let Ok(path_var) = std::env::var("PATH") else {
        return false;
    };
    let target = dir.to_string_lossy();
    std::env::split_paths(&path_var).any(|p| p == dir || p.to_string_lossy() == target)
}

/// Detect the user's primary shell profile file (`~/.zshrc` or `~/.bashrc`).
pub fn detect_shell_rc(home: &Path) -> PathBuf {
    let shell = std::env::var("SHELL").unwrap_or_default();
    if shell.ends_with("zsh") || home.join(".zshrc").exists() {
        home.join(".zshrc")
    } else if shell.ends_with("bash") || home.join(".bashrc").exists() {
        home.join(".bashrc")
    } else {
        home.join(".profile")
    }
}

/// Idempotently add `bin_dir` to `rc_path`. Returns `Ok(true)` if added, `Ok(false)` if already present.
pub fn ensure_path_in_rc(rc_path: &Path, bin_dir: &Path) -> Result<bool, String> {
    let export_line = format!("export PATH=\"{}:$PATH\"", bin_dir.display());
    let existing = if rc_path.exists() {
        fs::read_to_string(rc_path)
            .map_err(|e| format!("Failed to read {}: {}", rc_path.display(), e))?
    } else {
        String::new()
    };

    if existing.contains(&bin_dir.display().to_string()) || existing.contains(PATH_MARKER) {
        return Ok(false);
    }

    let mut updated = existing;
    if !updated.is_empty() && !updated.ends_with('\n') {
        updated.push('\n');
    }
    updated.push_str(&format!("\n{}\n{}\n", PATH_MARKER, export_line));

    fs::write(rc_path, updated)
        .map_err(|e| format!("Failed to update {}: {}", rc_path.display(), e))?;
    Ok(true)
}

/// Best-effort open a URL in the user's default browser.
pub fn open_browser(url: &str) -> bool {
    #[cfg(target_os = "macos")]
    let res = Command::new("open").arg(url).status();
    #[cfg(target_os = "linux")]
    let res = Command::new("xdg-open").arg(url).status();
    #[cfg(target_os = "windows")]
    let res = Command::new("cmd").args(["/C", "start", "", url]).status();
    res.map(|s| s.success()).unwrap_or(false)
}

/// Best-effort clear of macOS Gatekeeper quarantine attribute so downloaded lab binaries run cleanly.
pub fn clear_macos_quarantine(path: &Path) {
    #[cfg(target_os = "macos")]
    {
        let _ = Command::new("xattr")
            .args(["-d", "com.apple.quarantine"])
            .arg(path)
            .output();
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = path;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn ensure_path_in_rc_is_idempotent() {
        let dir = tempdir().unwrap();
        let rc = dir.path().join(".zshrc");
        let bin_dir = dir.path().join(".nom").join("bin");

        fs::write(&rc, "# existing config\n").unwrap();

        assert!(ensure_path_in_rc(&rc, &bin_dir).unwrap());
        let first = fs::read_to_string(&rc).unwrap();
        assert!(first.contains(&bin_dir.display().to_string()));

        // Second call must not duplicate
        assert!(!ensure_path_in_rc(&rc, &bin_dir).unwrap());
        let second = fs::read_to_string(&rc).unwrap();
        assert_eq!(first, second);
    }
}
