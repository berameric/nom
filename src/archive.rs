use flate2::Compression;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use sha2::{Digest, Sha256};
use std::fs::{self, File};
#[cfg(test)]
use std::io::Read;
use std::path::{Path, PathBuf};
use tar::{Archive, Builder};

pub fn sha256_bytes(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    hex::encode(hasher.finalize())
}

#[cfg(test)]
pub fn sha256_file(path: &Path) -> Result<String, String> {
    let mut file = File::open(path)
        .map_err(|e| format!("Failed to open {} for hashing: {}", path.display(), e))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 8192];
    loop {
        let n = file
            .read(&mut buf)
            .map_err(|e| format!("Read error while hashing: {}", e))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hex::encode(hasher.finalize()))
}

pub fn verify_sha256(actual: &str, expected: &str) -> Result<(), String> {
    if actual.eq_ignore_ascii_case(expected.trim()) {
        Ok(())
    } else {
        Err(format!(
            "SHA256 mismatch!\n  expected: {}\n  actual:   {}",
            expected.trim(),
            actual
        ))
    }
}

/// Package a single binary file into a `.tar.gz` archive under `archive_bin_name`,
/// returning `(archive_bytes, sha256_hex)`.
pub fn pack_binary_targz(binary_path: &Path, archive_bin_name: &str) -> Result<(Vec<u8>, String), String> {
    if !binary_path.is_file() {
        return Err(format!("Binary not found: {}", binary_path.display()));
    }
    let mut out = Vec::new();
    {
        let enc = GzEncoder::new(&mut out, Compression::default());
        let mut tar = Builder::new(enc);
        tar.sparse(false);
        let mut f = File::open(binary_path)
            .map_err(|e| format!("Failed to open {}: {}", binary_path.display(), e))?;
        tar.append_file(archive_bin_name, &mut f)
            .map_err(|e| format!("Failed to add {} to archive: {}", archive_bin_name, e))?;
        let enc = tar
            .into_inner()
            .map_err(|e| format!("Failed to finalize tar: {}", e))?;
        enc.finish()
            .map_err(|e| format!("Failed to finish gzip stream: {}", e))?;
    }
    let hash = sha256_bytes(&out);
    Ok((out, hash))
}

/// Extract a `.tar.gz` (or raw binary if `is_targz` is false) into `dest_dir`,
/// setting executable permissions on Unix and returning the installed binary path.
pub fn install_payload(
    bytes: &[u8],
    dest_dir: &Path,
    expected_bin_name: &str,
    is_targz: bool,
) -> Result<PathBuf, String> {
    fs::create_dir_all(dest_dir)
        .map_err(|e| format!("Failed to create {}: {}", dest_dir.display(), e))?;

    let target_path = dest_dir.join(expected_bin_name);

    if is_targz {
        let dec = GzDecoder::new(bytes);
        let mut archive = Archive::new(dec);
        let mut installed_path: Option<PathBuf> = None;

        let entries = archive
            .entries()
            .map_err(|e| format!("Invalid tar.gz archive: {}", e))?;

        for entry_res in entries {
            let mut entry = entry_res.map_err(|e| format!("Corrupt tar entry: {}", e))?;
            let entry_type = entry.header().entry_type();
            if !entry_type.is_file() && !entry_type.is_gnu_sparse() {
                continue;
            }
            let file_name = entry
                .path()
                .ok()
                .and_then(|p| p.file_name().map(|n| n.to_os_string()))
                .ok_or_else(|| "Archive entry has invalid filename".to_string())?;

            // Safe flat extraction into dest_dir (prevents path traversal).
            let out_path = dest_dir.join(&file_name);
            let tmp_path = dest_dir.join(format!(".{}.tmp", file_name.to_string_lossy()));
            entry
                .unpack(&tmp_path)
                .map_err(|e| format!("Failed to unpack {}: {}", out_path.display(), e))?;
            set_executable(&tmp_path)?;
            fs::rename(&tmp_path, &out_path)
                .map_err(|e| format!("Failed to move {} into place: {}", out_path.display(), e))?;

            if file_name.to_string_lossy() == expected_bin_name || installed_path.is_none() {
                installed_path = Some(out_path);
            }
        }

        installed_path.ok_or_else(|| "Archive contained no files".to_string())
    } else {
        let tmp_path = dest_dir.join(format!(".{}.tmp", expected_bin_name));
        fs::write(&tmp_path, bytes)
            .map_err(|e| format!("Failed to write {}: {}", tmp_path.display(), e))?;
        set_executable(&tmp_path)?;
        fs::rename(&tmp_path, &target_path)
            .map_err(|e| format!("Failed to move {} into place: {}", target_path.display(), e))?;
        Ok(target_path)
    }
}

fn set_executable(path: &Path) -> Result<(), String> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o755))
            .map_err(|e| format!("chmod +x failed for {}: {}", path.display(), e))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn pack_hash_verify_and_unpack_roundtrip() {
        let dir = tempdir().unwrap();
        let src_bin = dir.path().join("jash_src");
        let payload = b"#!/bin/sh\necho hello-from-jash\n";
        fs::write(&src_bin, payload).unwrap();

        let (archive_bytes, hash) = pack_binary_targz(&src_bin, "jash").unwrap();
        assert_eq!(hash, sha256_bytes(&archive_bytes));
        verify_sha256(&hash, &hash.to_uppercase()).unwrap();
        assert!(verify_sha256(&hash, "0000").is_err());

        let dest_dir = dir.path().join("bin");
        let installed = install_payload(&archive_bytes, &dest_dir, "jash", true).unwrap();
        assert_eq!(installed, dest_dir.join("jash"));
        assert_eq!(fs::read(&installed).unwrap(), payload);
        assert_eq!(sha256_file(&installed).unwrap(), sha256_bytes(payload));
    }
}
