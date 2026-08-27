//! User Word/Excel 模板库 (mother templates).
//! Storage: ~/.small-rust-hermes/file-templates/
//! Distinct from Markdown writing templates in `templates.rs`.

use std::collections::HashMap;
use std::path::PathBuf;

use hermes_tools::user_file_template::{FileTemplateMeta, FileTemplateStore, RenderOutcome};
use serde::Serialize;
use tauri::State;

use crate::error::GuiError;
use crate::state::AppState;

fn store() -> Result<FileTemplateStore, GuiError> {
    FileTemplateStore::standard().map_err(|e| GuiError::Internal(e.to_string()))
}

fn map_tool(e: hermes_core::Error) -> GuiError {
    GuiError::Internal(e.to_string())
}

fn workspace(state: &AppState) -> PathBuf {
    PathBuf::from(state.workspace_root())
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct FileTemplateItem {
    pub id: String,
    pub name: String,
    pub aliases: Vec<String>,
    pub tags: Vec<String>,
    pub source_kind: String,
    pub file_ext: String,
    pub mime: String,
    pub created_at: String,
    pub updated_at: String,
    pub notes: String,
    /// Blank form fields detected in the mother template.
    pub fill_slots: Vec<String>,
}

impl From<FileTemplateMeta> for FileTemplateItem {
    fn from(m: FileTemplateMeta) -> Self {
        Self {
            id: m.id,
            name: m.name,
            aliases: m.aliases,
            tags: m.tags,
            source_kind: m.source_kind,
            file_ext: m.file_ext,
            mime: m.mime,
            created_at: m.created_at,
            updated_at: m.updated_at,
            notes: m.notes,
            fill_slots: m.fill_slots,
        }
    }
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct FileTemplateRenderResult {
    pub relative_path: String,
    pub absolute_path: String,
    pub template_name: String,
    pub mode: String,
    pub notes: Vec<String>,
    pub opened: bool,
}

impl From<RenderOutcome> for FileTemplateRenderResult {
    fn from(o: RenderOutcome) -> Self {
        Self {
            relative_path: o.relative_path,
            absolute_path: o.path.to_string_lossy().into_owned(),
            template_name: o.template_name,
            mode: o.mode,
            notes: o.notes,
            opened: o.opened,
        }
    }
}

#[tauri::command]
pub fn file_templates_list() -> Result<Vec<FileTemplateItem>, GuiError> {
    let s = store()?;
    let list = s.list().map_err(map_tool)?;
    Ok(list.into_iter().map(FileTemplateItem::from).collect())
}

#[tauri::command]
pub fn file_templates_get(id_or_name: String) -> Result<Option<FileTemplateItem>, GuiError> {
    let s = store()?;
    let t = s.get(id_or_name.trim()).map_err(map_tool)?;
    Ok(t.map(FileTemplateItem::from))
}

/// Import raw file bytes (base64) from the UI file picker.
#[tauri::command]
pub fn file_templates_import_bytes(
    name: String,
    file_name: String,
    data: String,
    notes: Option<String>,
) -> Result<FileTemplateItem, GuiError> {
    use base64::Engine;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(data.trim())
        .map_err(|e| GuiError::Internal(format!("模板文件解码失败: {e}")))?;
    let s = store()?;
    let meta = s
        .import_bytes(
            name.trim(),
            &file_name,
            &bytes,
            "upload",
            notes.as_deref().unwrap_or(""),
        )
        .map_err(map_tool)?;
    Ok(FileTemplateItem::from(meta))
}

/// Import a workspace file (uploads/documents) into 模板库.
#[tauri::command]
pub fn file_templates_import_from_workspace(
    state: State<'_, AppState>,
    path: String,
    name: Option<String>,
    notes: Option<String>,
) -> Result<FileTemplateItem, GuiError> {
    let ws = workspace(&state);
    let rel = path.trim().trim_start_matches('/');
    let full = if std::path::Path::new(rel).is_absolute() {
        PathBuf::from(rel)
    } else {
        ws.join(rel)
    };
    // Prefer staying inside workspace
    let canon_ws = std::fs::canonicalize(&ws).unwrap_or(ws.clone());
    if let Ok(canon) = std::fs::canonicalize(&full) {
        if !canon.starts_with(&canon_ws) {
            return Err(GuiError::Internal(
                "只能从工作区内的文件做成模板（聊天上传或我的卷宗）".into(),
            ));
        }
    } else if !full.exists() {
        return Err(GuiError::NotFound(format!("文件不存在: {path}")));
    }
    let s = store()?;
    let source_kind = if rel.starts_with("uploads") {
        "from_chat"
    } else {
        "from_document"
    };
    let meta = s
        .import_from_path(
            &full,
            name.as_deref().map(str::trim).filter(|s| !s.is_empty()),
            source_kind,
            notes.as_deref().unwrap_or(""),
        )
        .map_err(map_tool)?;
    Ok(FileTemplateItem::from(meta))
}

#[tauri::command]
pub fn file_templates_rename(id: String, name: String) -> Result<FileTemplateItem, GuiError> {
    let s = store()?;
    let meta = s.rename(&id, &name).map_err(map_tool)?;
    Ok(FileTemplateItem::from(meta))
}

#[tauri::command]
pub fn file_templates_delete(id: String) -> Result<bool, GuiError> {
    let s = store()?;
    s.delete(&id).map_err(map_tool)
}

/// Optional direct render from UI (also available via Agent tool).
#[tauri::command]
pub fn file_templates_render(
    state: State<'_, AppState>,
    id_or_name: String,
    content_markdown: Option<String>,
    output_name: Option<String>,
) -> Result<FileTemplateRenderResult, GuiError> {
    let ws = workspace(&state);
    let s = store()?;
    let values = HashMap::new();
    let outcome = s
        .render(
            &ws,
            &id_or_name,
            &values,
            content_markdown.as_deref(),
            output_name.as_deref(),
        )
        .map_err(map_tool)?;
    Ok(FileTemplateRenderResult::from(outcome))
}
