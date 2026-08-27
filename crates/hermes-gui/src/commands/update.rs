//! Check GitHub Releases for a newer app version (1.0 → 1.1 路径).

use serde::Serialize;

use crate::error::GuiError;

const GITHUB_REPO: &str = "lebiai/lebi-lawyer";

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub current: String,
    pub latest: Option<String>,
    pub newer: bool,
    pub html_url: Option<String>,
    pub notes: Option<String>,
}

fn parse_semver(s: &str) -> Option<(u64, u64, u64)> {
    let t = s.trim().trim_start_matches('v');
    let mut parts = t.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    let patch = parts.next().unwrap_or("0").parse().ok()?;
    Some((major, minor, patch))
}

fn is_newer(latest: &str, current: &str) -> bool {
    match (parse_semver(latest), parse_semver(current)) {
        (Some(l), Some(c)) => l > c,
        _ => false,
    }
}

#[tauri::command]
pub fn app_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

#[tauri::command]
pub fn check_for_update() -> Result<UpdateInfo, GuiError> {
    let current = env!("CARGO_PKG_VERSION").to_string();
    let url = format!("https://api.github.com/repos/{GITHUB_REPO}/releases/latest");
    let body = ureq::get(&url)
        .set("User-Agent", "LEBI-superlawyer")
        .set("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| GuiError::Internal(format!("检查更新失败：{e}")))?
        .into_string()
        .map_err(|e| GuiError::Internal(format!("读取更新信息失败：{e}")))?;

    let v: serde_json::Value = serde_json::from_str(&body)
        .map_err(|e| GuiError::Internal(format!("解析更新信息失败：{e}")))?;

    // 404 / no releases → not newer
    if v.get("message").and_then(|m| m.as_str()) == Some("Not Found") {
        return Ok(UpdateInfo {
            current,
            latest: None,
            newer: false,
            html_url: None,
            notes: None,
        });
    }

    let tag = v
        .get("tag_name")
        .and_then(|t| t.as_str())
        .unwrap_or("")
        .to_string();
    let html_url = v
        .get("html_url")
        .and_then(|t| t.as_str())
        .map(|s| s.to_string());
    let notes = v
        .get("body")
        .and_then(|t| t.as_str())
        .map(|s| s.chars().take(800).collect());
    let newer = is_newer(&tag, &current);

    Ok(UpdateInfo {
        current,
        latest: if tag.is_empty() { None } else { Some(tag) },
        newer,
        html_url,
        notes,
    })
}

#[cfg(test)]
mod tests {
    use super::is_newer;
    #[test]
    fn v11_newer_than_v10() {
        assert!(is_newer("1.1.0", "1.0.0"));
        assert!(is_newer("v1.1.0", "1.0.0"));
        assert!(!is_newer("1.0.0", "1.0.0"));
        assert!(!is_newer("1.0.0", "1.1.0"));
    }
}
