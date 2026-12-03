use super::require_config;
use crate::api::{ApiClient, poll_browser_auth, start_browser_auth};
use crate::config::Config;
use crate::platform::NomPaths;
use crate::progress::Spinner;
use crate::shell::open_browser;
use std::thread;
use std::time::{Duration, Instant};

pub fn login(paths: &NomPaths, server: String, token_opt: Option<String>) -> Result<(), String> {
    let base_url = server.trim().trim_end_matches('/').to_string();
    if base_url.is_empty() {
        return Err("--server cannot be empty.".into());
    }

    let (token, expires_at) = match token_opt {
        Some(t) => {
            let trimmed = t.trim().to_string();
            if trimmed.is_empty() {
                return Err("--token cannot be empty.".into());
            }
            (trimmed, None)
        }
        None => run_browser_login(&base_url)?,
    };

    let cfg = Config {
        server_url: base_url,
        token,
    };
    cfg.save(&paths.config_file())?;
    println!("Saved credentials to {}", paths.config_file().display());

    let client = ApiClient::from_config(&cfg);
    match client.whoami() {
        Ok(me) => {
            println!(
                "Logged in as {} ({}, role: {})",
                me.email, me.name, me.role
            );
            if me.can_publish {
                println!("Publish permission: enabled");
            }
            if let Some(exp) = expires_at {
                println!("Token expires: {}", exp);
            }
        }
        Err(e) => {
            eprintln!("Warning: credentials saved, but server check failed: {}", e);
        }
    }
    Ok(())
}

fn run_browser_login(base_url: &str) -> Result<(String, Option<String>), String> {
    let device_name = std::env::var("HOSTNAME")
        .or_else(|_| std::env::var("USER"))
        .unwrap_or_else(|_| "cli".to_string());

    let started = start_browser_auth(base_url, &device_name)?;
    let verify_url = format!("{}{}", base_url, started.verify_path);

    println!("Verification code: {}", started.user_code);
    println!("Open this URL in your browser to authorize `nom`:");
    println!("  {}", verify_url);

    if open_browser(&verify_url) {
        println!("(Opened in your default browser — waiting for approval...)");
    } else {
        println!("(Waiting for browser approval...)");
    }

    let deadline = Instant::now() + Duration::from_secs(started.expires_in.max(30));
    let poll_every = Duration::from_secs(started.interval.clamp(1, 5));
    let mut spinner = Spinner::new("Waiting for browser approval...");
    let mut last_poll = Instant::now() - poll_every;

    while Instant::now() < deadline {
        spinner.step();
        if last_poll.elapsed() >= poll_every {
            last_poll = Instant::now();
            let poll = poll_browser_auth(base_url, &started.session_id)?;
            match poll.status.as_str() {
                "pending" => {}
                "approved" => {
                    spinner.finish("✓ Browser approval received.");
                    let tok = poll.token.ok_or_else(|| {
                        "Server approved login but did not return a token.".to_string()
                    })?;
                    return Ok((tok, poll.expires_at));
                }
                _ => {
                    spinner.finish("✗ Login session expired.");
                    return Err("Login session expired. Run `nom login` again.".into());
                }
            }
        }
        thread::sleep(Duration::from_millis(120));
    }

    spinner.finish("✗ Timed out.");
    Err("Login timed out waiting for browser approval.".into())
}

pub fn logout(paths: &NomPaths) -> Result<(), String> {
    if Config::remove(&paths.config_file())? {
        println!("Logged out (removed {}).", paths.config_file().display());
    } else {
        println!("Already logged out.");
    }
    Ok(())
}

pub fn whoami(paths: &NomPaths) -> Result<(), String> {
    let cfg = require_config(paths)?;
    let client = ApiClient::from_config(&cfg);
    let me = client.whoami()?;
    println!("Server:  {}", cfg.normalized_server());
    println!("User:    {} ({})", me.name, me.email);
    println!("Role:    {}", me.role);
    println!(
        "Publish: {}",
        if me.can_publish { "yes" } else { "no" }
    );
    Ok(())
}
