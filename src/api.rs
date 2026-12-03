use crate::config::Config;
use crate::progress::{ProgressBar, ProgressReader};
use serde::Deserialize;
use std::io::{Cursor, Read};
use std::time::Duration;

#[derive(Debug, Clone, Deserialize)]
pub struct WhoAmI {
    pub email: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub role: String,
    #[serde(default)]
    pub can_publish: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[allow(dead_code)]
pub struct ToolSummary {
    pub slug: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub latest_version: Option<String>,
    #[serde(default)]
    pub targets: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ArtifactInfo {
    pub slug: String,
    pub version: String,
    pub target: String,
    pub filename: String,
    pub sha256: String,
    pub size_bytes: u64,
    pub download_url: String,
    #[serde(default)]
    pub binary_name: Option<String>,
    #[serde(default)]
    pub notes: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UploadResponse {
    pub slug: String,
    pub version: String,
    pub target: String,
    pub sha256: String,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CliAuthStartResp {
    pub session_id: String,
    pub user_code: String,
    pub verify_path: String,
    pub expires_in: u64,
    pub interval: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CliAuthPollResp {
    pub status: String,
    #[serde(default)]
    pub token: Option<String>,
    #[serde(default)]
    pub expires_at: Option<String>,
}

pub fn start_browser_auth(base_url: &str, device_name: &str) -> Result<CliAuthStartResp, String> {
    let url = format!("{}/api/v2/tools/cli-auth/start/", base_url.trim_end_matches('/'));
    let resp = ureq::post(&url)
        .send_json(ureq::json!({ "device_name": device_name }))
        .map_err(format_ureq_err)?;
    resp.into_json()
        .map_err(|e| format!("Invalid cli-auth start response: {}", e))
}

pub fn poll_browser_auth(base_url: &str, session_id: &str) -> Result<CliAuthPollResp, String> {
    let url = format!(
        "{}/api/v2/tools/cli-auth/poll/{}/",
        base_url.trim_end_matches('/'),
        session_id
    );
    match ureq::get(&url).call() {
        Ok(resp) => resp
            .into_json()
            .map_err(|e| format!("Invalid cli-auth poll response: {}", e)),
        Err(ureq::Error::Status(410, _)) => Ok(CliAuthPollResp {
            status: "expired".into(),
            token: None,
            expires_at: None,
        }),
        Err(e) => Err(format_ureq_err(e)),
    }
}

pub struct ApiClient {
    base_url: String,
    token: String,
    agent: ureq::Agent,
}

impl ApiClient {
    pub fn from_config(cfg: &Config) -> Self {
        let agent = ureq::AgentBuilder::new()
            .timeout_connect(Duration::from_secs(10))
            .timeout_read(Duration::from_secs(120))
            .timeout_write(Duration::from_secs(120))
            .build();
        Self {
            base_url: cfg.normalized_server(),
            token: cfg.token.clone(),
            agent,
        }
    }

    fn auth_header(&self) -> String {
        format!("Bearer {}", self.token)
    }

    pub fn whoami(&self) -> Result<WhoAmI, String> {
        let url = format!("{}/api/v2/tools/whoami/", self.base_url);
        let resp = self
            .agent
            .get(&url)
            .set("Authorization", &self.auth_header())
            .call()
            .map_err(format_ureq_err)?;
        resp.into_json()
            .map_err(|e| format!("Invalid whoami response: {}", e))
    }

    pub fn list_tools(&self) -> Result<Vec<ToolSummary>, String> {
        let url = format!("{}/api/v2/tools/", self.base_url);
        let resp = self
            .agent
            .get(&url)
            .set("Authorization", &self.auth_header())
            .call()
            .map_err(format_ureq_err)?;
        resp.into_json()
            .map_err(|e| format!("Invalid tool list response: {}", e))
    }

    pub fn resolve_artifact(
        &self,
        slug: &str,
        target: &str,
        version: Option<&str>,
    ) -> Result<ArtifactInfo, String> {
        let url = match version {
            Some(v) => format!(
                "{}/api/v2/tools/{}/releases/{}/?target={}",
                self.base_url, slug, v, target
            ),
            None => format!(
                "{}/api/v2/tools/{}/latest/?target={}",
                self.base_url, slug, target
            ),
        };
        let resp = self
            .agent
            .get(&url)
            .set("Authorization", &self.auth_header())
            .call()
            .map_err(format_ureq_err)?;
        resp.into_json()
            .map_err(|e| format!("Invalid release metadata: {}", e))
    }

    pub fn download_bytes(
        &self,
        download_url: &str,
        label: &str,
        expected_size: Option<u64>,
    ) -> Result<Vec<u8>, String> {
        let full_url = if download_url.starts_with("http://") || download_url.starts_with("https://")
        {
            download_url.to_string()
        } else {
            format!("{}{}", self.base_url, download_url)
        };

        let resp = self
            .agent
            .get(&full_url)
            .set("Authorization", &self.auth_header())
            .call()
            .map_err(format_ureq_err)?;

        let total = resp
            .header("Content-Length")
            .and_then(|s| s.parse::<u64>().ok())
            .or(expected_size);

        let mut bar = ProgressBar::new("↓", label, total);
        let mut reader = resp.into_reader();
        let mut bytes = Vec::with_capacity(total.unwrap_or(0) as usize);
        let mut buf = [0u8; 16 * 1024];

        loop {
            let n = reader
                .read(&mut buf)
                .map_err(|e| format!("Download read failed: {}", e))?;
            if n == 0 {
                break;
            }
            bytes.extend_from_slice(&buf[..n]);
            bar.inc(n as u64);
        }
        bar.finish();
        Ok(bytes)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn upload_release(
        &self,
        slug: &str,
        version: &str,
        target: &str,
        notes: &str,
        description: &str,
        binary_name: &str,
        filename: &str,
        payload: &[u8],
    ) -> Result<UploadResponse, String> {
        let url = format!("{}/api/v2/tools/{}/upload/", self.base_url, slug);
        let boundary = "----NomUploadBoundary7MA4YWxkTrZu0gW";
        let body = build_multipart_body(
            boundary,
            &[
                ("version", version),
                ("target", target),
                ("notes", notes),
                ("description", description),
                ("binary_name", binary_name),
            ],
            "file",
            filename,
            payload,
        );

        let total_len = body.len() as u64;
        let label = format!("{} v{} [{}]", slug, version, target);
        let content_type = format!("multipart/form-data; boundary={}", boundary);
        let mut reader = ProgressReader::new(Cursor::new(body), "↑", label, total_len);

        let resp = self
            .agent
            .post(&url)
            .set("Authorization", &self.auth_header())
            .set("Content-Type", &content_type)
            .set("Content-Length", &total_len.to_string())
            .send(&mut reader)
            .map_err(format_ureq_err)?;
        reader.finish();

        resp.into_json()
            .map_err(|e| format!("Invalid upload response: {}", e))
    }
}

pub fn build_multipart_body(
    boundary: &str,
    fields: &[(&str, &str)],
    file_field: &str,
    filename: &str,
    file_bytes: &[u8],
) -> Vec<u8> {
    let mut out = Vec::with_capacity(file_bytes.len() + 512);
    for (k, v) in fields {
        out.extend_from_slice(format!("--{}\r\n", boundary).as_bytes());
        out.extend_from_slice(
            format!("Content-Disposition: form-data; name=\"{}\"\r\n\r\n", k).as_bytes(),
        );
        out.extend_from_slice(v.as_bytes());
        out.extend_from_slice(b"\r\n");
    }
    out.extend_from_slice(format!("--{}\r\n", boundary).as_bytes());
    out.extend_from_slice(
        format!(
            "Content-Disposition: form-data; name=\"{}\"; filename=\"{}\"\r\n",
            file_field, filename
        )
        .as_bytes(),
    );
    out.extend_from_slice(b"Content-Type: application/gzip\r\n\r\n");
    out.extend_from_slice(file_bytes);
    out.extend_from_slice(format!("\r\n--{}--\r\n", boundary).as_bytes());
    out
}

fn format_ureq_err(err: ureq::Error) -> String {
    match err {
        ureq::Error::Status(code, resp) => {
            let body = resp.into_string().unwrap_or_default();
            if body.is_empty() {
                format!("HTTP {}", code)
            } else {
                format!("HTTP {}: {}", code, body.trim())
            }
        }
        ureq::Error::Transport(t) => format!("Network error: {}", t),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multipart_body_contains_fields_and_payload() {
        let body = build_multipart_body(
            "BOUND123",
            &[("version", "0.2.0"), ("target", "darwin-arm64")],
            "file",
            "jash-darwin-arm64.tar.gz",
            b"RAWDATA",
        );
        let s = String::from_utf8(body).unwrap();
        assert!(s.contains("--BOUND123\r\n"));
        assert!(s.contains("name=\"version\"\r\n\r\n0.2.0\r\n"));
        assert!(s.contains("name=\"target\"\r\n\r\ndarwin-arm64\r\n"));
        assert!(s.contains("filename=\"jash-darwin-arm64.tar.gz\""));
        assert!(s.contains("RAWDATA\r\n--BOUND123--\r\n"));
    }

    #[test]
    fn parses_artifact_info_json() {
        let json = r#"{
            "slug": "jash",
            "version": "0.1.0",
            "target": "darwin-arm64",
            "filename": "jash-darwin-arm64.tar.gz",
            "sha256": "abc123",
            "size_bytes": 690736,
            "download_url": "/api/v2/tools/jash/download/0.1.0/darwin-arm64/",
            "binary_name": "jash",
            "notes": "Initial release"
        }"#;
        let info: ArtifactInfo = serde_json::from_str(json).unwrap();
        assert_eq!(info.slug, "jash");
        assert_eq!(info.version, "0.1.0");
        assert_eq!(info.size_bytes, 690736);
    }
}
