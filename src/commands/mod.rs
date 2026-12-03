mod auth;
mod install;
mod list;
mod publish;

use crate::cli::{Cli, Command};
use crate::config::Config;
use crate::platform::NomPaths;

pub fn run(cli: Cli) -> Result<(), String> {
    let paths = NomPaths::detect()?;

    match cli.command {
        Command::Login { server, token } => auth::login(&paths, server, token),
        Command::Logout => auth::logout(&paths),
        Command::Whoami => auth::whoami(&paths),
        Command::List => list::list(&paths),
        Command::Install { spec, target } => install::install(&paths, &spec, target.as_deref()),
        Command::Update { name } => install::update(&paths, name.as_deref()),
        Command::SelfUpdate => install::self_update(&paths),
        Command::Remove { name } => install::remove(&paths, &name),
        Command::InitPath => list::init_path(&paths),
        Command::Doctor => list::doctor(&paths),
        Command::Publish {
            version,
            app,
            file,
            target,
            notes,
            manifest,
        } => publish::publish(&paths, &version, app, file, target, &notes, &manifest),
    }
}

pub(crate) fn require_config(paths: &NomPaths) -> Result<Config, String> {
    Config::load(&paths.config_file())?.ok_or_else(|| {
        "Not logged in. Run `nom login --server <url> --token <token>` first.".to_string()
    })
}
