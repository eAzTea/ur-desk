//! Version info, update check and "open folder" helpers for the About dialog.

use serde::Serialize;
use std::time::Duration;

const REPO: &str = "eAzTea/ur-desk";

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub version: &'static str,
    pub data_dir: String,
    pub logs_dir: String,
    pub repo: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub current: &'static str,
    pub latest: Option<String>,
    pub available: bool,
    pub url: Option<String>,
    pub notes: Option<String>,
}

pub fn info(data: &deck_core::paths::DataDir) -> AppInfo {
    AppInfo {
        version: env!("CARGO_PKG_VERSION"),
        data_dir: data.root().to_string_lossy().into_owned(),
        logs_dir: data.logs_dir().to_string_lossy().into_owned(),
        repo: REPO,
    }
}

/// "v1.2.3" / "1.2.3-beta" -> [1, 2, 3]; anything unparsable yields None.
fn parse_version(s: &str) -> Option<[u64; 3]> {
    let core = s.trim().trim_start_matches('v').split(['-', '+']).next()?;
    let mut parts = core.split('.');
    let mut out = [0u64; 3];
    for slot in out.iter_mut() {
        *slot = parts.next()?.parse().ok()?;
    }
    parts.next().is_none().then_some(out)
}

pub fn is_newer(latest: &str, current: &str) -> bool {
    match (parse_version(latest), parse_version(current)) {
        (Some(l), Some(c)) => l > c,
        _ => false,
    }
}

/// Asks the GitHub releases API for the newest published release. Only reads; nothing is downloaded or installed.
pub fn check_update() -> Result<UpdateInfo, String> {
    let current = env!("CARGO_PKG_VERSION");
    let agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(8)))
        .build()
        .new_agent();
    let url = format!("https://api.github.com/repos/{REPO}/releases/latest");
    let mut resp = match agent
        .get(&url)
        .header("User-Agent", concat!("UR-DESK/", env!("CARGO_PKG_VERSION")))
        .header("Accept", "application/vnd.github+json")
        .call()
    {
        Ok(r) => r,
        Err(ureq::Error::StatusCode(404)) => {
            return Ok(UpdateInfo { current, latest: None, available: false, url: None, notes: None });
        }
        Err(e) => return Err(e.to_string()),
    };
    let text = resp.body_mut().read_to_string().map_err(|e| e.to_string())?;
    let v: serde_json::Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    let tag = v.get("tag_name").and_then(|t| t.as_str()).unwrap_or_default().to_string();
    Ok(UpdateInfo {
        current,
        available: is_newer(&tag, current),
        latest: Some(tag),
        url: v.get("html_url").and_then(|u| u.as_str()).map(str::to_string),
        notes: v.get("body").and_then(|b| b.as_str()).map(|b| b.chars().take(1200).collect()),
    })
}

/// Opens the data or log folder in Explorer.
pub fn open_folder(path: &std::path::Path) -> Result<(), String> {
    std::fs::create_dir_all(path).map_err(|e| e.to_string())?;
    std::process::Command::new("explorer").arg(path).spawn().map(|_| ()).map_err(|e| e.to_string())
}

/// Opens the project's releases page in the default browser (fixed URL, never UI-supplied).
pub fn open_releases() -> Result<(), String> {
    let url = format!("https://github.com/{REPO}/releases/latest");
    std::process::Command::new("explorer").arg(url).spawn().map(|_| ()).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_versions() {
        assert!(is_newer("v0.2.0", "0.1.0"));
        assert!(is_newer("1.0.0", "0.9.9"));
        assert!(!is_newer("v0.1.0", "0.1.0"));
        assert!(!is_newer("v0.1.0-beta", "0.1.0"));
        assert!(!is_newer("garbage", "0.1.0"));
    }
}
