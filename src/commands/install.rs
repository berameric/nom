use super::require_config;
use crate::api::ApiClient;
use crate::archive::{install_payload, sha256_bytes, verify_sha256};
use crate::cli::parse_tool_spec;
use crate::platform::{NomPaths, current_target};
use crate::shell::{clear_macos_quarantine, detect_shell_rc, ensure_path_in_rc, is_dir_in_path};
use crate::state::{InstalledState, InstalledTool};
use std::fs;

pub fn install(paths: &NomPaths, spec: &str, target_override: Option<&str>) -> Result<(), String> {
    let cfg = require_config(paths)?;
    let client = ApiClient::from_config(&cfg);
    let (slug, version) = parse_tool_spec(spec);
    let target = target_override
        .map(str::to_string)
        .unwrap_or_else(current_target);

    println!(
        "Resolving {} ({}) for {}...",
        slug,
        version.unwrap_or("latest"),
        target
    );
    let info = client.resolve_artifact(slug, &target, version)?;

    let label = format!("{} v{} [{}]", info.slug, info.version, info.target);
    let bytes = client.download_bytes(&info.download_url, &label, Some(info.size_bytes))?;
    let actual_sha = sha256_bytes(&bytes);
    verify_sha256(&actual_sha, &info.sha256)?;

    let bin_name = info
        .binary_name
        .clone()
        .unwrap_or_else(|| info.slug.clone());
    let is_targz = info.filename.ends_with(".tar.gz") || info.filename.ends_with(".tgz");
    let installed_path = install_payload(&bytes, &paths.bin_dir(), &bin_name, is_targz)?;
    clear_macos_quarantine(&installed_path);

    let mut state = InstalledState::load(&paths.state_file())?;
    state.record(InstalledTool {
        name: info.slug.clone(),
        version: info.version.clone(),
        target: info.target.clone(),
        binary_name: bin_name.clone(),
        sha256: actual_sha,
    });
    state.save(&paths.state_file())?;

    println!(
        "Installed {} v{} -> {}",
        info.slug,
        info.version,
        installed_path.display()
    );
    if !info.notes.trim().is_empty() {
        println!("Notes: {}", info.notes.trim());
    }

    if !is_dir_in_path(&paths.bin_dir()) {
        if let Some(home) = paths.nom_home.parent() {
            let rc = detect_shell_rc(home);
            if ensure_path_in_rc(&rc, &paths.bin_dir())? {
                println!(
                    "Added {} to PATH in {} (restart your shell or run `source {}`).",
                    paths.bin_dir().display(),
                    rc.display(),
                    rc.display()
                );
            }
        }
    }

    Ok(())
}

pub fn update(paths: &NomPaths, name: Option<&str>) -> Result<(), String> {
    let cfg = require_config(paths)?;
    let client = ApiClient::from_config(&cfg);
    let state = InstalledState::load(&paths.state_file())?;

    let to_check: Vec<InstalledTool> = match name {
        Some(n) => {
            let tool = state
                .tools
                .get(n)
                .ok_or_else(|| format!("Tool '{}' is not installed.", n))?;
            vec![tool.clone()]
        }
        None => state.tools.values().cloned().collect(),
    };

    if to_check.is_empty() {
        println!("No tools installed yet. Run `nom list` to see available tools.");
        return Ok(());
    }

    let mut updated = 0usize;
    for tool in to_check {
        let latest = client.resolve_artifact(&tool.name, &tool.target, None)?;
        if latest.version == tool.version {
            println!("{} is up to date (v{}).", tool.name, tool.version);
            continue;
        }
        println!(
            "Updating {} v{} -> v{}...",
            tool.name, tool.version, latest.version
        );
        install(paths, &tool.name, Some(&tool.target))?;
        updated += 1;
    }

    if updated == 0 {
        println!("Everything is up to date.");
    }
    Ok(())
}

pub fn self_update(paths: &NomPaths) -> Result<(), String> {
    install(paths, "nom", None)
}

pub fn remove(paths: &NomPaths, name: &str) -> Result<(), String> {
    let mut state = InstalledState::load(&paths.state_file())?;
    let Some(tool) = state.remove(name) else {
        return Err(format!("Tool '{}' is not installed.", name));
    };

    let bin_path = paths.bin_dir().join(&tool.binary_name);
    if bin_path.exists() {
        fs::remove_file(&bin_path)
            .map_err(|e| format!("Failed to remove {}: {}", bin_path.display(), e))?;
    }
    state.save(&paths.state_file())?;
    println!("Removed {} (was v{}).", name, tool.version);
    Ok(())
}
