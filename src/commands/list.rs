use super::require_config;
use crate::api::ApiClient;
use crate::config::Config;
use crate::platform::{NomPaths, current_target};
use crate::shell::{detect_shell_rc, ensure_path_in_rc, is_dir_in_path};
use crate::state::InstalledState;

pub fn list(paths: &NomPaths) -> Result<(), String> {
    let cfg = require_config(paths)?;
    let client = ApiClient::from_config(&cfg);
    let tools = client.list_tools()?;
    let state = InstalledState::load(&paths.state_file())?;

    if tools.is_empty() {
        println!("No tools published on {} yet.", cfg.normalized_server());
        return Ok(());
    }

    println!(
        "{:<16} {:<12} {:<12} {}",
        "TOOL", "INSTALLED", "LATEST", "DESCRIPTION"
    );
    println!("{}", "-".repeat(68));

    for t in tools {
        let installed_ver = state
            .tools
            .get(&t.slug)
            .map(|i| i.version.as_str())
            .unwrap_or("-");
        let latest_ver = t.latest_version.as_deref().unwrap_or("-");
        let marker = if installed_ver != "-" && latest_ver != "-" && installed_ver != latest_ver {
            format!("{} ↑", latest_ver)
        } else {
            latest_ver.to_string()
        };
        println!(
            "{:<16} {:<12} {:<12} {}",
            t.slug, installed_ver, marker, t.description
        );
    }

    Ok(())
}

pub fn init_path(paths: &NomPaths) -> Result<(), String> {
    let home = paths
        .nom_home
        .parent()
        .ok_or_else(|| "Could not locate HOME directory".to_string())?;
    let rc = detect_shell_rc(home);
    if ensure_path_in_rc(&rc, &paths.bin_dir())? {
        println!("Added {} to {}.", paths.bin_dir().display(), rc.display());
        println!("Run `source {}` or open a new terminal.", rc.display());
    } else {
        println!("{} is already configured in {}.", paths.bin_dir().display(), rc.display());
    }
    Ok(())
}

pub fn doctor(paths: &NomPaths) -> Result<(), String> {
    println!("nom v{} ({})", env!("CARGO_PKG_VERSION"), current_target());
    println!("Bin dir: {}", paths.bin_dir().display());
    println!(
        "In PATH: {}",
        if is_dir_in_path(&paths.bin_dir()) {
            "yes"
        } else {
            "no (run `nom init-path`)"
        }
    );

    let state = InstalledState::load(&paths.state_file())?;
    println!("Installed tools: {}", state.tools.len());

    match Config::load(&paths.config_file())? {
        None => println!("Auth:    not logged in (run `nom login`)"),
        Some(cfg) => {
            println!("Server:  {}", cfg.normalized_server());
            let client = ApiClient::from_config(&cfg);
            match client.whoami() {
                Ok(me) => println!("Auth:    OK ({}, role: {})", me.email, me.role),
                Err(e) => println!("Auth:    ERROR ({})", e),
            }
        }
    }

    Ok(())
}
