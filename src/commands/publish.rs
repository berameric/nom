use super::require_config;
use crate::api::ApiClient;
use crate::archive::pack_binary_targz;
use crate::manifest::ProjectManifest;
use crate::platform::{NomPaths, current_target};
use std::path::{Path, PathBuf};

#[allow(clippy::too_many_arguments)]
pub fn publish(
    paths: &NomPaths,
    version: &str,
    app_override: Option<String>,
    file_override: Option<PathBuf>,
    target_override: Option<String>,
    notes: &str,
    manifest_path: &Path,
) -> Result<(), String> {
    let cfg = require_config(paths)?;
    let client = ApiClient::from_config(&cfg);

    let manifest = if manifest_path.exists() {
        Some(ProjectManifest::load(manifest_path)?)
    } else {
        None
    };

    let slug = app_override
        .or_else(|| manifest.as_ref().map(|m| m.name.clone()))
        .ok_or_else(|| "Specify `--app <slug>` or create a `nom.toml` manifest.".to_string())?;

    let bin_path = file_override
        .or_else(|| manifest.as_ref().map(|m| PathBuf::from(&m.bin)))
        .ok_or_else(|| "Specify `--file <binary>` or set `bin` in `nom.toml`.".to_string())?;

    let binary_name = manifest
        .as_ref()
        .map(|m| m.installed_binary_name().to_string())
        .unwrap_or_else(|| slug.clone());

    let description = manifest
        .as_ref()
        .map(|m| m.description.clone())
        .unwrap_or_default();

    let target = target_override.unwrap_or_else(current_target);
    let archive_filename = format!("{}-{}-{}.tar.gz", slug, version, target);

    println!(
        "Packing {} ({}) -> {}...",
        bin_path.display(),
        target,
        archive_filename
    );
    let (archive_bytes, sha256) = pack_binary_targz(&bin_path, &binary_name)?;

    println!(
        "Uploading {} v{} ({:.1} KB, sha256 {}...) to {}...",
        slug,
        version,
        (archive_bytes.len() as f64) / 1024.0,
        &sha256[..12],
        cfg.normalized_server()
    );

    let resp = client.upload_release(
        &slug,
        version,
        &target,
        notes,
        &description,
        &binary_name,
        &archive_filename,
        &archive_bytes,
    )?;

    println!(
        "Published {} v{} [{}] ({} bytes, sha256 {})",
        resp.slug, resp.version, resp.target, resp.size_bytes, resp.sha256
    );
    Ok(())
}
