use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Debug, Parser)]
#[command(
    name = "nom",
    version,
    about = "Nano-Opto Lab private app manager (install, update, publish)"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Sign in to Nano-Opto via your browser (or pass --token for headless login)
    Login {
        /// Base URL of the Nano-Opto server
        #[arg(long, default_value = "https://nanoopto.istanbul.edu.tr")]
        server: String,
        /// Optional pre-issued CLI token (skips browser login)
        #[arg(long)]
        token: Option<String>,
    },

    /// Remove saved credentials
    Logout,

    /// Show the authenticated lab member and permissions
    Whoami,

    /// List available lab tools and installed versions
    #[command(alias = "ls")]
    List,

    /// Install a lab tool (supports `name` or `name@version`)
    Install {
        /// Tool slug, optionally pinned with `@version` (e.g. `jash` or `jash@0.1.0`)
        spec: String,
        /// Override target platform (defaults to current OS-arch)
        #[arg(long)]
        target: Option<String>,
    },

    /// Update one installed tool, or all installed tools if omitted
    Update {
        /// Optional tool slug to update
        name: Option<String>,
    },

    /// Update `nom` itself from the Nano-Opto server
    SelfUpdate,

    /// Uninstall a lab tool
    #[command(alias = "rm")]
    Remove {
        /// Tool slug to remove
        name: String,
    },

    /// Add `~/.nom/bin` to your shell PATH (`~/.zshrc` / `~/.bashrc`)
    InitPath,

    /// Check PATH, credentials, server connectivity, and installed tools
    Doctor,

    /// Package and upload a new tool release (requires publish permission)
    Publish {
        /// Release version (e.g. 0.1.0)
        #[arg(long)]
        version: String,
        /// Optional tool slug (defaults to `name` in nom.toml)
        #[arg(long)]
        app: Option<String>,
        /// Optional path to compiled binary (defaults to `bin` in nom.toml)
        #[arg(long)]
        file: Option<PathBuf>,
        /// Target platform (defaults to current OS-arch)
        #[arg(long)]
        target: Option<String>,
        /// Release notes / changelog
        #[arg(long, default_value = "")]
        notes: String,
        /// Path to nom.toml manifest
        #[arg(long, default_value = "nom.toml")]
        manifest: PathBuf,
    },
}

/// Split `jash@0.1.0` -> `("jash", Some("0.1.0"))`, or `jash` -> `("jash", None)`.
pub fn parse_tool_spec(spec: &str) -> (&str, Option<&str>) {
    match spec.split_once('@') {
        Some((name, ver)) if !ver.is_empty() => (name, Some(ver)),
        _ => (spec, None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_tool_spec_with_and_without_version() {
        assert_eq!(parse_tool_spec("jash"), ("jash", None));
        assert_eq!(parse_tool_spec("jash@0.2.0"), ("jash", Some("0.2.0")));
        assert_eq!(parse_tool_spec("jash@"), ("jash@", None));
    }
}
