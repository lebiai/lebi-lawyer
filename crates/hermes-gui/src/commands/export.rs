//! Export chat content to Word (.docx) for lawyer deliverables.
//!
//! Primary path: Desktop/<product name> (or localized desktop).
//! Secondary: workspace `documents/generated/` so 材料 panel can find it.

use std::path::{Path, PathBuf};

use chrono::Local;
use serde::Serialize;
use tauri::State;

use crate::error::GuiError;
use crate::state::AppState;

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ExportResult {
    /// Primary file path (desktop export folder preferred).
    pub path: String,
    pub file_name: String,
    /// Absolute path of workspace copy under documents/generated, if written.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub materials_path: Option<String>,
    /// Workspace-relative path for UI hint, e.g. `documents/generated/foo.docx`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub materials_relative: Option<String>,
}

/// Export Markdown (assistant report body) to a `.docx`.
///
/// 1. `~/Desktop/乐彼AI-超级律师/<title>_<timestamp>.docx` (or Downloads / fallback)
/// 2. Also copies into workspace `documents/generated/` when possible
#[tauri::command]
pub fn export_to_docx(
    state: State<'_, AppState>,
    markdown: String,
    title: Option<String>,
    session_id: Option<String>,
) -> Result<ExportResult, GuiError> {
    let md = markdown.trim();
    if md.is_empty() {
        return Err(GuiError::Internal("没有可导出的内容".into()));
    }

    // Strip mermaid code fences — graphs don't render well as plain OOXML.
    let cleaned = strip_mermaid_blocks(md);

    let safe_title = sanitize_filename(
        title
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| infer_title(&cleaned)),
    );

    let stamp = Local::now().format("%Y%m%d_%H%M%S");
    let file_name = format!("{safe_title}_{stamp}.docx");

    let dir = export_dir()?;
    std::fs::create_dir_all(&dir)
        .map_err(|e| GuiError::Internal(format!("创建导出目录失败: {e}")))?;

    let path = dir.join(&file_name);
    hermes_convert::render_to_docx(&cleaned, &path)
        .map_err(|e| GuiError::Internal(format!("生成 Word 失败: {e}")))?;

    let (materials_path, materials_relative) = copy_to_materials(&state, &path, &file_name);
    if let Some(rel) = materials_relative.as_deref() {
        match crate::commands::material::ingest_existing_rel(
            &state,
            rel,
            hermes_work::SRC_AGENT_OUTPUT,
            session_id.as_deref(),
            None,
        ) {
            Ok(ingested) => {
                if let Err(e) = record_export_output(&state, session_id.as_deref(), &safe_title, &ingested.material.id)
                {
                    tracing::warn!(error = %e, "export: output object failed");
                }
            }
            Err(e) => tracing::warn!(error = %e, "export: ingest as work material failed"),
        }
    }

    Ok(ExportResult {
        path: path.to_string_lossy().into_owned(),
        file_name,
        materials_path,
        materials_relative,
    })
}

fn record_export_output(
    state: &AppState,
    session_id: Option<&str>,
    title: &str,
    material_id: &str,
) -> Result<(), GuiError> {
    let db = crate::commands::work::lock_db(state)?;
    let mut o = hermes_work::Output::new("legal_opinion", title);
    o.material_id = Some(material_id.to_string());
    if let Some(sid) = session_id.filter(|s| !s.is_empty()) {
        if let Some(w) = hermes_work::work_by_session_id(&db, sid)
            .map_err(|e| GuiError::Internal(e.to_string()))?
        {
            o.work_id = Some(w.id);
            o.case_id = w.case_id;
        }
    }
    hermes_work::insert_output(&db, &o).map_err(|e| GuiError::Internal(e.to_string()))?;
    let mut run = hermes_work::AgentRun::new();
    run.work_id = o.work_id.clone();
    run.case_id = o.case_id.clone();
    run.result = format!("output:{}", o.id);
    run.materials_json = serde_json::to_string(&[material_id]).unwrap_or_else(|_| "[]".into());
    let _ = hermes_work::insert_agent_run(&db, &run);
    if let Some(cid) = o.case_id.as_deref() {
        let _ = hermes_work::rebuild_case_snapshot(&db, cid);
    }
    Ok(())
}

/// Best-effort copy into lawyer materials so FilePanel can open the export.
fn copy_to_materials(
    state: &AppState,
    primary: &Path,
    file_name: &str,
) -> (Option<String>, Option<String>) {
    let ws = PathBuf::from(state.workspace_root());
    let gen = ws.join("documents").join("generated");
    if let Err(e) = std::fs::create_dir_all(&gen) {
        tracing::warn!("export: cannot create documents/generated: {e}");
        return (None, None);
    }
    let dest = gen.join(file_name);
    // Avoid pointless copy if primary already is the materials path.
    if primary == dest.as_path() {
        return (
            Some(dest.to_string_lossy().into_owned()),
            Some(format!("documents/generated/{file_name}")),
        );
    }
    match std::fs::copy(primary, &dest) {
        Ok(_) => (
            Some(dest.to_string_lossy().into_owned()),
            Some(format!("documents/generated/{file_name}")),
        ),
        Err(e) => {
            tracing::warn!("export: copy to materials failed: {e}");
            (None, None)
        }
    }
}

/// Open a file with the OS default application (Word / WPS / Preview…).
#[tauri::command]
pub fn open_path(path: String) -> Result<(), GuiError> {
    let p = PathBuf::from(&path);
    if !p.exists() {
        return Err(GuiError::NotFound(format!("文件不存在: {path}")));
    }

    #[cfg(target_os = "macos")]
    {
        let status = std::process::Command::new("open")
            .arg(&path)
            .status()
            .map_err(|e| GuiError::Internal(format!("open failed: {e}")))?;
        if !status.success() {
            return Err(GuiError::Internal("无法用默认应用打开文件".into()));
        }
        return Ok(());
    }

    #[cfg(target_os = "windows")]
    {
        let status = std::process::Command::new("cmd")
            .args(["/C", "start", "", &path])
            .status()
            .map_err(|e| GuiError::Internal(format!("start failed: {e}")))?;
        if !status.success() {
            return Err(GuiError::Internal("无法用默认应用打开文件".into()));
        }
        return Ok(());
    }

    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        let status = std::process::Command::new("xdg-open")
            .arg(&path)
            .status()
            .map_err(|e| GuiError::Internal(format!("xdg-open failed: {e}")))?;
        if !status.success() {
            return Err(GuiError::Internal("无法用默认应用打开文件".into()));
        }
        Ok(())
    }
}

/// Reveal the file in Finder / Explorer (best-effort).
#[tauri::command]
pub fn reveal_in_folder(path: String) -> Result<(), GuiError> {
    let p = PathBuf::from(&path);
    if !p.exists() {
        return Err(GuiError::NotFound(format!("文件不存在: {path}")));
    }

    #[cfg(target_os = "macos")]
    {
        let status = std::process::Command::new("open")
            .args(["-R", &path])
            .status()
            .map_err(|e| GuiError::Internal(format!("open -R failed: {e}")))?;
        if !status.success() {
            return Err(GuiError::Internal("无法在 Finder 中显示文件".into()));
        }
        return Ok(());
    }

    #[cfg(target_os = "windows")]
    {
        let status = std::process::Command::new("explorer")
            .args(["/select,", &path])
            .status()
            .map_err(|e| GuiError::Internal(format!("explorer failed: {e}")))?;
        if !status.success() {
            return Err(GuiError::Internal("无法在资源管理器中显示文件".into()));
        }
        return Ok(());
    }

    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        if let Some(parent) = p.parent() {
            let _ = std::process::Command::new("xdg-open").arg(parent).status();
        }
        Ok(())
    }
}

/// Prefer OS desktop dir (handles localized “桌面”), then Downloads, then app exports.
fn export_dir() -> Result<PathBuf, GuiError> {
    if let Some(desktop) = dirs::desktop_dir() {
        return Ok(desktop.join(hermes_core::PRODUCT_NAME_ZH));
    }
    if let Some(home) = dirs::home_dir() {
        // Fallbacks when desktop_dir is unavailable (rare headless).
        for name in ["Desktop", "桌面"] {
            let d = home.join(name);
            if d.is_dir() {
                return Ok(d.join(hermes_core::PRODUCT_NAME_ZH));
            }
        }
        let downloads = dirs::download_dir().unwrap_or_else(|| home.join("Downloads"));
        return Ok(downloads.join(hermes_core::PRODUCT_NAME_ZH));
    }
    Err(GuiError::Internal(
        "无法确定导出目录（找不到用户主目录）".into(),
    ))
}

fn sanitize_filename(name: &str) -> String {
    let s: String = name
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .collect();
    let s = s.trim().trim_matches('.');
    if s.is_empty() {
        hermes_core::PRODUCT_NAME_ZH.into()
    } else {
        s.chars().take(60).collect()
    }
}

fn infer_title(md: &str) -> &str {
    for line in md.lines() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix("# ") {
            let rest = rest.trim();
            if !rest.is_empty() {
                return rest;
            }
        }
    }
    "法律文档"
}

fn strip_mermaid_blocks(md: &str) -> String {
    let mut out = String::with_capacity(md.len());
    let mut in_mermaid = false;
    for line in md.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("```mermaid") {
            in_mermaid = true;
            out.push_str("\n*[图表已省略，请在应用内查看]*\n\n");
            continue;
        }
        if in_mermaid {
            if trimmed.starts_with("```") {
                in_mermaid = false;
            }
            continue;
        }
        out.push_str(line);
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_strips_illegal() {
        assert_eq!(sanitize_filename("a/b:c"), "a_b_c");
        assert_eq!(sanitize_filename("..."), hermes_core::PRODUCT_NAME_ZH);
    }

    #[test]
    fn infer_h1() {
        assert_eq!(infer_title("# 案件分析\n\n正文"), "案件分析");
        assert_eq!(infer_title("no heading"), "法律文档");
    }

    #[test]
    fn strip_mermaid() {
        let md = "前\n```mermaid\ngraph TD\nA-->B\n```\n后";
        let out = strip_mermaid_blocks(md);
        assert!(out.contains("前"));
        assert!(out.contains("后"));
        assert!(!out.contains("graph TD"));
        assert!(out.contains("图表已省略"));
    }
}
