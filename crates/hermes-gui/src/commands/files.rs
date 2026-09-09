//! Workspace file management for the lawyer desktop UI.
//! Thin Tauri projection over `hermes-files` (same sandbox as Agent tools / server).

use std::path::{Path, PathBuf};

use hermes_files::{FileEntry, FilePreview, SearchResult, TreeNode};
use serde::Serialize;
use tauri::State;

use crate::error::GuiError;
use crate::state::AppState;

fn map_err(e: hermes_files::FileError) -> GuiError {
    GuiError::Internal(user_facing_file_error(&e))
}

fn user_facing_file_error(e: &hermes_files::FileError) -> String {
    use hermes_files::FileError::*;
    match e {
        NotFound(_) => "文件或文件夹不存在".into(),
        AlreadyExists(_) => "目标已存在".into(),
        PermissionDenied(_) => "没有权限".into(),
        NotADirectory(_) => "需要的是文件夹".into(),
        NotAFile(_) => "需要的是文件".into(),
        EscapeAttempt | OutsideWorkspace(_) => "不能访问工作区以外的路径".into(),
        CopyTargetExists(_) => "复制失败：目标已存在".into(),
        DirectoryNotEmpty(_) => "文件夹非空，不能删除（请先清空）".into(),
        InvalidFileName(n) => format!("无效的名称：{n}"),
        SearchTooBroad(_, n) => format!("搜索范围过大（已扫描约 {n} 项），请缩小目录或关键词"),
        NonUnicodePath(_) => "路径包含无法识别的字符".into(),
        Io(err) => format!("文件操作失败：{err}"),
    }
}

/// Join workspace-relative path. Empty / "." → workspace root.
fn resolve_rel(ws: &Path, rel: &str) -> PathBuf {
    let r = rel.trim().trim_start_matches('/');
    if r.is_empty() || r == "." {
        ws.to_path_buf()
    } else {
        ws.join(r)
    }
}

fn workspace(state: &AppState) -> PathBuf {
    PathBuf::from(state.workspace_root())
}

/// Ensure lawyer-facing top-level dirs exist.
pub fn ensure_material_dirs(ws: &Path) -> Result<(), GuiError> {
    for name in ["uploads", "documents", "documents/generated", "materials"] {
        let p = ws.join(name);
        std::fs::create_dir_all(&p).map_err(|e| {
            GuiError::Internal(format!("创建目录 {} 失败: {e}", p.display()))
        })?;
    }
    Ok(())
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceInfo {
    pub root: String,
    pub uploads_rel: String,
    pub documents_rel: String,
}

#[tauri::command]
pub fn files_workspace_info(state: State<'_, AppState>) -> Result<WorkspaceInfo, GuiError> {
    let ws = workspace(&state);
    ensure_material_dirs(&ws)?;
    Ok(WorkspaceInfo {
        root: ws.to_string_lossy().into_owned(),
        uploads_rel: "uploads".into(),
        documents_rel: "documents".into(),
    })
}

#[tauri::command]
pub fn files_list(
    state: State<'_, AppState>,
    path: Option<String>,
) -> Result<Vec<FileEntry>, GuiError> {
    let ws = workspace(&state);
    ensure_material_dirs(&ws)?;
    let rel = path.as_deref().unwrap_or("");
    let dir = resolve_rel(&ws, rel);
    hermes_files::ops::list(&dir, &ws).map_err(map_err)
}

#[tauri::command]
pub fn files_tree(
    state: State<'_, AppState>,
    path: Option<String>,
    depth: Option<usize>,
) -> Result<TreeNode, GuiError> {
    let ws = workspace(&state);
    let rel = path.as_deref().unwrap_or("");
    let dir = resolve_rel(&ws, rel);
    hermes_files::ops::tree(&dir, depth.unwrap_or(3), &ws).map_err(map_err)
}

#[tauri::command]
pub fn files_info(state: State<'_, AppState>, path: String) -> Result<FileEntry, GuiError> {
    let ws = workspace(&state);
    let p = resolve_rel(&ws, &path);
    hermes_files::ops::info(&p, &ws).map_err(map_err)
}

#[tauri::command]
pub fn files_preview(state: State<'_, AppState>, path: String) -> Result<FilePreview, GuiError> {
    let ws = workspace(&state);
    let p = resolve_rel(&ws, &path);
    hermes_files::preview::preview(&p, &ws).map_err(map_err)
}

#[tauri::command]
pub fn files_search(
    state: State<'_, AppState>,
    keyword: String,
    path: Option<String>,
) -> Result<Vec<SearchResult>, GuiError> {
    let ws = workspace(&state);
    let kw = keyword.trim();
    if kw.is_empty() {
        return Ok(Vec::new());
    }
    let root = resolve_rel(&ws, path.as_deref().unwrap_or(""));
    hermes_files::search::search(&root, kw, &ws, true, true).map_err(map_err)
}

#[tauri::command]
pub fn files_mkdir(state: State<'_, AppState>, path: String) -> Result<(), GuiError> {
    let ws = workspace(&state);
    let p = resolve_rel(&ws, &path);
    hermes_files::ops::mkdir(&p, &ws).map_err(map_err)
}

#[tauri::command]
pub fn files_rename(
    state: State<'_, AppState>,
    source: String,
    target: String,
) -> Result<(), GuiError> {
    let ws = workspace(&state);
    let src = resolve_rel(&ws, &source);
    let dst = resolve_rel(&ws, &target);
    hermes_files::ops::rename(&src, &dst, &ws).map_err(map_err)
}

#[tauri::command]
pub fn files_copy(
    state: State<'_, AppState>,
    source: String,
    target: String,
) -> Result<(), GuiError> {
    let ws = workspace(&state);
    let src = resolve_rel(&ws, &source);
    let dst = resolve_rel(&ws, &target);
    hermes_files::ops::copy(&src, &dst, &ws).map_err(map_err)
}

#[tauri::command]
pub fn files_delete(state: State<'_, AppState>, path: String) -> Result<(), GuiError> {
    let ws = workspace(&state);
    let p = resolve_rel(&ws, &path);
    hermes_files::ops::delete(&p, &ws).map_err(map_err)
}

const MAX_ATTACH_BYTES: u64 = 10 * 1024 * 1024;

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct FileAttachmentDto {
    pub name: String,
    pub media_type: String,
    pub data: String,
}

/// Read a workspace file as a chat attachment (base64), for「用此材料提问」.
#[tauri::command]
pub fn files_as_attachment(
    state: State<'_, AppState>,
    path: String,
) -> Result<FileAttachmentDto, GuiError> {
    use base64::Engine;

    let ws = workspace(&state);
    let p = resolve_rel(&ws, &path);
    let entry = hermes_files::ops::info(&p, &ws).map_err(map_err)?;
    if entry.is_dir {
        return Err(GuiError::Internal("不能把文件夹当作对话附件".into()));
    }
    if entry.size > MAX_ATTACH_BYTES {
        return Err(GuiError::Internal(format!(
            "「{}」超过 10 MB，无法直接带入对话。请拆分或换较小文件。",
            entry.name
        )));
    }
    let bytes = std::fs::read(&entry.path)
        .map_err(|e| GuiError::Internal(format!("读取文件失败: {e}")))?;
    let data = base64::engine::general_purpose::STANDARD.encode(&bytes);
    let media_type = if entry.mime_type.is_empty() {
        "application/octet-stream".into()
    } else {
        entry.mime_type
    };
    Ok(FileAttachmentDto {
        name: entry.name,
        media_type,
        data,
    })
}

const MAX_UPLOAD_BYTES: u64 = 20 * 1024 * 1024;

/// Write a file into the workspace (base64 body). Used by 材料页「上传到当前目录」.
#[tauri::command]
pub fn files_write_bytes(
    state: State<'_, AppState>,
    path: String,
    data: String,
) -> Result<FileEntry, GuiError> {
    use base64::Engine;

    let ws = workspace(&state);
    ensure_material_dirs(&ws)?;
    let rel = path.trim().trim_start_matches('/').replace('\\', "/");
    if rel.is_empty() || rel.contains("..") {
        return Err(GuiError::Internal("无效的保存路径".into()));
    }
    let dest = resolve_rel(&ws, &rel);
    // Parent must stay in workspace
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent).map_err(|e| {
            GuiError::Internal(format!("创建目录失败: {e}"))
        })?;
    }
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(data.trim())
        .map_err(|e| GuiError::Internal(format!("文件解码失败: {e}")))?;
    if bytes.len() as u64 > MAX_UPLOAD_BYTES {
        return Err(GuiError::Internal(
            "文件超过 20MB，请拆分或压缩后再上传".into(),
        ));
    }
    // Avoid overwrite by suffix if exists
    let final_path = if dest.exists() {
        let stem = dest
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("file");
        let ext = dest
            .extension()
            .and_then(|s| s.to_str())
            .map(|e| format!(".{e}"))
            .unwrap_or_default();
        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0);
        dest.with_file_name(format!("{stem}_{ts}{ext}"))
    } else {
        dest
    };
    std::fs::write(&final_path, &bytes)
        .map_err(|e| GuiError::Internal(format!("写入失败: {e}")))?;
    hermes_files::ops::info(&final_path, &ws).map_err(map_err)
}

/// Reveal path in Finder/Explorer. Accepts workspace-relative or absolute.
#[tauri::command]
pub fn files_reveal(state: State<'_, AppState>, path: String) -> Result<(), GuiError> {
    let ws = workspace(&state);
    let p = if Path::new(&path).is_absolute() {
        PathBuf::from(&path)
    } else {
        resolve_rel(&ws, &path)
    };
    let abs = if p.exists() {
        std::fs::canonicalize(&p).unwrap_or(p)
    } else {
        return Err(GuiError::NotFound(format!("路径不存在: {path}")));
    };
    let s = abs.to_string_lossy().into_owned();
    crate::commands::export::reveal_in_folder(s)
}
