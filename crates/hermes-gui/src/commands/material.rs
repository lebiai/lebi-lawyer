//! Material ingest and listing. File on disk is the carrier; the row is the object.

use std::path::PathBuf;
use uuid::Uuid;

use hermes_work::{
    ext_of, Material, StorageLayout, LAYER_INPUT, LAYER_OUTPUT, LAYER_WORKING, PERSIST_PERSISTENT,
    PERSIST_TEMPORARY, SRC_AGENT_OUTPUT, SRC_CASE_INPUT, SRC_CHAT_INPUT, SRC_IMPORT, SRC_UPLOAD,
};
use serde::Serialize;
use tauri::State;

use crate::error::GuiError;
use crate::state::AppState;

use super::work::lock_db;

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct MaterialDto {
    pub id: String,
    pub title: String,
    pub source: String,
    pub role: String,
    pub rel_path: String,
    pub mime: String,
    pub sha256: String,
    pub created_at: String,
    pub persist: String,
    pub processing: String,
    pub tech_type: String,
    pub biz_type: String,
    pub version: i32,
    pub layer: String,
}

impl From<Material> for MaterialDto {
    fn from(m: Material) -> Self {
        Self {
            id: m.id,
            title: m.title,
            source: m.source,
            role: m.role,
            rel_path: m.rel_path,
            mime: m.mime,
            sha256: m.sha256,
            created_at: m.created_at,
            persist: m.persist,
            processing: m.processing,
            tech_type: m.tech_type,
            biz_type: m.biz_type,
            version: m.version,
            layer: m.layer,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IngestResult {
    pub material: MaterialDto,
    pub reused: bool,
}

fn links_for_session(
    db: &rusqlite::Connection,
    session_id: Option<&str>,
) -> Result<(Option<String>, Option<String>), GuiError> {
    let Some(sid) = session_id.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok((None, None));
    };
    let work = hermes_work::work_by_session_id(db, sid)
        .map_err(|e| GuiError::Internal(e.to_string()))?;
    Ok(match work {
        Some(w) => (Some(w.id), w.case_id),
        None => (None, None),
    })
}

/// Work from the open session. Case from the caller, or from the work if it is already filed.
fn resolve_links(
    db: &rusqlite::Connection,
    session_id: Option<&str>,
    case_id: Option<&str>,
) -> Result<(Option<String>, Option<String>), GuiError> {
    let (work_id, work_case) = links_for_session(db, session_id)?;
    let cid = case_id
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .or(work_case);
    Ok((work_id, cid))
}

fn persist_for(source: &str, explicit_case: bool) -> &'static str {
    if explicit_case || source == SRC_AGENT_OUTPUT || source == SRC_IMPORT {
        PERSIST_PERSISTENT
    } else {
        PERSIST_TEMPORARY
    }
}

fn source_for(source: &str, explicit_case: bool) -> String {
    if explicit_case && source == SRC_UPLOAD {
        SRC_CASE_INPUT.to_string()
    } else {
        source.to_string()
    }
}

fn apply_material_meta(mat: &mut Material, name: &str, size: i64, source: &str) {
    mat.role = hermes_work::infer_role(name).to_string();
    mat.tech_type = hermes_work::infer_tech_type(&mat.mime).into();
    mat.biz_type = hermes_work::infer_biz_type(name, &mat.role).into();
    mat.size_bytes = size;
    mat.layer = if source == SRC_AGENT_OUTPUT {
        LAYER_OUTPUT
    } else if source == SRC_CHAT_INPUT || source == SRC_UPLOAD {
        LAYER_INPUT
    } else {
        LAYER_WORKING
    }
    .to_string();
}

/// Save bytes as a Material under `materials/{id}/name`. Same hash → reuse + link.
pub fn ingest_bytes(
    state: &AppState,
    name: &str,
    mime: &str,
    bytes: &[u8],
    source: &str,
    session_id: Option<&str>,
    case_id: Option<&str>,
) -> Result<IngestResult, GuiError> {
    let sha = hermes_work::sha256_hex(bytes);
    let ws = PathBuf::from(state.workspace_root());
    let db = lock_db(state)?;
    let (work_id, case_id) = resolve_links(&db, session_id, case_id)?;
    let explicit_case = case_id.is_some();
    let persist = persist_for(source, explicit_case);
    let source = source_for(source, explicit_case);

    if let Some(existing) = hermes_work::get_by_sha256(&db, &sha)
        .map_err(|e| GuiError::Internal(e.to_string()))?
    {
        if let Some(wid) = work_id.as_deref() {
            hermes_work::link_work(&db, &existing.id, wid)
                .map_err(|e| GuiError::Internal(e.to_string()))?;
        }
        if let Some(cid) = case_id.as_deref() {
            hermes_work::promote_material_to_case(&db, &existing.id, cid)
                .map_err(|e| GuiError::Internal(e.to_string()))?;
        }
        return Ok(IngestResult {
            material: MaterialDto::from(existing),
            reused: true,
        });
    }

    let mut mat = Material::new(
        name,
        source.clone(),
        "pending",
        if mime.is_empty() {
            hermes_work::mime_from_name(name)
        } else {
            mime.to_string()
        },
        &sha,
    );
    apply_material_meta(&mut mat, name, bytes.len() as i64, &source);
    mat.persist = persist.to_string();
    if let Some(wid) = work_id.as_deref() {
        mat.origin_work_id = Some(wid.to_string());
        if let Ok(Some(prev)) = hermes_work::latest_by_title_for_work(&db, wid, name) {
            if prev.sha256 != sha {
                mat.parent_id = Some(prev.id);
                mat.version = prev.version + 1;
                mat.change_summary = "新版本".into();
            }
        }
    }
    let ext = ext_of(name);
    let rel = StorageLayout::original_rel(&mat.id, &ext);
    mat.rel_path = rel.clone();
    let layout = StorageLayout::from_data_root(hermes_core::data_root());
    layout
        .write_original(&mat.id, &ext, bytes)
        .map_err(|e| GuiError::Internal(format!("写入材料原件失败: {e}")))?;
    layout
        .mirror_to_workspace(&ws, &rel, bytes)
        .map_err(|e| GuiError::Internal(format!("同步工作区材料失败: {e}")))?;

    hermes_work::insert_material(&db, &mat).map_err(|e| GuiError::Internal(e.to_string()))?;
    if let Some(wid) = work_id.as_deref() {
        hermes_work::link_work(&db, &mat.id, wid).map_err(|e| GuiError::Internal(e.to_string()))?;
    }
    if let Some(cid) = case_id.as_deref() {
        hermes_work::promote_material_to_case(&db, &mat.id, cid)
            .map_err(|e| GuiError::Internal(e.to_string()))?;
    }
    Ok(IngestResult {
        material: MaterialDto::from(mat),
        reused: false,
    })
}

/// Register an existing workspace file (legacy path / generated docx).
pub fn ingest_existing_rel(
    state: &AppState,
    rel: &str,
    source: &str,
    session_id: Option<&str>,
    case_id: Option<&str>,
) -> Result<IngestResult, GuiError> {
    let ws = PathBuf::from(state.workspace_root());
    let path = ws.join(rel);
    let bytes =
        std::fs::read(&path).map_err(|e| GuiError::Internal(format!("读取材料失败: {e}")))?;
    let name = path
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "file".into());
    let sha = hermes_work::sha256_hex(&bytes);
    let db = lock_db(state)?;
    let (work_id, case_id) = resolve_links(&db, session_id, case_id)?;
    let explicit_case = case_id.is_some();
    let persist = persist_for(source, explicit_case);
    let source = source_for(source, explicit_case);
    if let Some(existing) = hermes_work::get_by_sha256(&db, &sha)
        .map_err(|e| GuiError::Internal(e.to_string()))?
    {
        if let Some(wid) = work_id.as_deref() {
            hermes_work::link_work(&db, &existing.id, wid)
                .map_err(|e| GuiError::Internal(e.to_string()))?;
        }
        if let Some(cid) = case_id.as_deref() {
            hermes_work::promote_material_to_case(&db, &existing.id, cid)
                .map_err(|e| GuiError::Internal(e.to_string()))?;
        }
        return Ok(IngestResult {
            material: MaterialDto::from(existing),
            reused: true,
        });
    }
    let mut mat = Material::new(
        &name,
        source.clone(),
        rel.replace('\\', "/"),
        hermes_work::mime_from_name(&name),
        sha,
    );
    apply_material_meta(&mut mat, &name, bytes.len() as i64, &source);
    mat.persist = persist.to_string();
    if let Some(wid) = work_id.as_deref() {
        mat.origin_work_id = Some(wid.to_string());
    }
    hermes_work::insert_material(&db, &mat).map_err(|e| GuiError::Internal(e.to_string()))?;
    if let Some(wid) = work_id.as_deref() {
        hermes_work::link_work(&db, &mat.id, wid).map_err(|e| GuiError::Internal(e.to_string()))?;
    }
    if let Some(cid) = case_id.as_deref() {
        hermes_work::promote_material_to_case(&db, &mat.id, cid)
            .map_err(|e| GuiError::Internal(e.to_string()))?;
    }
    Ok(IngestResult {
        material: MaterialDto::from(mat),
        reused: false,
    })
}

#[tauri::command]
pub async fn list_materials(
    state: State<'_, AppState>,
    scope: String,
    session_id: Option<String>,
    case_id: Option<String>,
) -> Result<Vec<MaterialDto>, GuiError> {
    let db = lock_db(&state)?;
    let rows = match scope.as_str() {
        "work" => {
            let sid = session_id.as_deref().unwrap_or("");
            match hermes_work::work_by_session_id(&db, sid)
                .map_err(|e| GuiError::Internal(e.to_string()))?
            {
                Some(w) => hermes_work::list_for_work(&db, &w.id)
                    .map_err(|e| GuiError::Internal(e.to_string()))?,
                None => Vec::new(),
            }
        }
        "case" => {
            let cid = case_id.as_deref().filter(|s| !s.is_empty()).map(str::to_string);
            let cid = match cid {
                Some(c) => c,
                None => {
                    let sid = session_id.as_deref().unwrap_or("");
                    hermes_work::work_by_session_id(&db, sid)
                        .map_err(|e| GuiError::Internal(e.to_string()))?
                        .and_then(|w| w.case_id)
                        .unwrap_or_default()
                }
            };
            if cid.is_empty() {
                Vec::new()
            } else {
                hermes_work::list_for_case(&db, &cid)
                    .map_err(|e| GuiError::Internal(e.to_string()))?
            }
        }
        _ => hermes_work::list_unclassified(&db)
            .map_err(|e| GuiError::Internal(e.to_string()))?,
    };
    Ok(rows.into_iter().map(MaterialDto::from).collect())
}

#[tauri::command]
pub async fn ingest_material_bytes(
    state: State<'_, AppState>,
    name: String,
    mime: String,
    data: String,
    session_id: Option<String>,
    case_id: Option<String>,
) -> Result<IngestResult, GuiError> {
    let bytes = crate::error::base64_decode(&data)?;
    ingest_bytes(
        &state,
        &name,
        &mime,
        &bytes,
        SRC_UPLOAD,
        session_id.as_deref(),
        case_id.as_deref(),
    )
}

#[tauri::command]
pub async fn ingest_material_path(
    state: State<'_, AppState>,
    relative_path: String,
    session_id: Option<String>,
    case_id: Option<String>,
) -> Result<IngestResult, GuiError> {
    ingest_existing_rel(
        &state,
        &relative_path,
        SRC_UPLOAD,
        session_id.as_deref(),
        case_id.as_deref(),
    )
}

pub fn ingest_chat_bytes(
    state: &AppState,
    name: &str,
    mime: &str,
    bytes: &[u8],
    session_id: &str,
) -> Result<IngestResult, GuiError> {
    ingest_bytes(
        state,
        name,
        mime,
        bytes,
        SRC_CHAT_INPUT,
        Some(session_id),
        None,
    )
}

/// Lawyer named this file as evidence. Write it; do not wait for another confirm.
pub fn lawyer_classifies_as_evidence(text: &str) -> bool {
    let t: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    const MARKERS: &[&str] = &[
        "是证据",
        "作为证据",
        "当作证据",
        "属于证据",
        "本案证据",
        "案件的证据",
        "证据材料",
        "证据文件",
        "这份证据",
        "这个证据",
        "该份证据",
        "提交证据",
    ];
    MARKERS.iter().any(|m| t.contains(m))
}

/// Returns a lawyer-visible warning when evidence was claimed but not written.
pub fn record_attachment_as_case_evidence(
    state: &AppState,
    session_id: &str,
    material_id: &str,
    file_name: &str,
    user_text: &str,
) -> Option<String> {
    if !lawyer_classifies_as_evidence(user_text) {
        return None;
    }
    let Ok(db) = lock_db(state) else {
        return Some(format!(
            "「{file_name}」你说是证据，但没能写入证据栏。"
        ));
    };
    let work = match hermes_work::work_by_session_id(&db, session_id) {
        Ok(Some(w)) => w,
        _ => {
            return Some(format!(
                "「{file_name}」你说是证据，但找不到当前工作，证据栏未写入。"
            ));
        }
    };
    let Some(cid) = work.case_id.filter(|s| !s.is_empty()) else {
        return Some(format!(
            "「{file_name}」你说是证据，但这件工作还没归入案件，证据栏未写入。请先归入案件。"
        ));
    };
    if let Err(e) = hermes_work::set_material_role(&db, material_id, hermes_work::ROLE_EVIDENCE) {
        return Some(format!("「{file_name}」你说是证据，但没能写入证据栏：{e}"));
    }
    if let Err(e) = hermes_work::promote_material_to_case(&db, material_id, &cid) {
        return Some(format!("「{file_name}」你说是证据，但没能归入本案：{e}"));
    }
    if let Err(e) = hermes_work::record_case_evidence(&db, &cid, material_id, None, "supports") {
        return Some(format!("「{file_name}」你说是证据，但没能写入证据栏：{e}"));
    }
    let _ = hermes_work::rebuild_derived_case(&db, &cid);
    None
}

#[tauri::command]
pub async fn promote_material_to_case(
    state: State<'_, AppState>,
    material_id: String,
    case_id: String,
) -> Result<MaterialDto, GuiError> {
    let db = lock_db(&state)?;
    hermes_work::get_case(&db, &case_id)
        .map_err(|e| GuiError::Internal(e.to_string()))?
        .ok_or_else(|| GuiError::NotFound("案件不存在".into()))?;
    hermes_work::get_material(&db, &material_id)
        .map_err(|e| GuiError::Internal(e.to_string()))?
        .ok_or_else(|| GuiError::NotFound("材料不存在".into()))?;
    hermes_work::promote_material_to_case(&db, &material_id, &case_id)
        .map_err(|e| GuiError::Internal(e.to_string()))?;
    hermes_work::get_material(&db, &material_id)
        .map_err(|e| GuiError::Internal(e.to_string()))?
        .map(MaterialDto::from)
        .ok_or_else(|| GuiError::NotFound("材料不存在".into()))
}

#[tauri::command]
pub async fn remember_material(
    state: State<'_, AppState>,
    material_id: String,
    note: Option<String>,
) -> Result<(), GuiError> {
    let db = lock_db(&state)?;
    hermes_work::remember_material_as_memory(&db, &material_id, note.as_deref().unwrap_or(""))
        .map_err(|e| GuiError::Internal(e.to_string()))?;
    Ok(())
}

#[tauri::command]
pub async fn set_material_role(
    state: State<'_, AppState>,
    material_id: String,
    role: String,
) -> Result<(), GuiError> {
    let db = lock_db(&state)?;
    let ok = hermes_work::set_material_role(&db, &material_id, &role)
        .map_err(|e| GuiError::Internal(e.to_string()))?;
    if !ok {
        return Err(GuiError::NotFound("材料不存在".into()));
    }
    Ok(())
}

#[tauri::command]
pub async fn confirm_material_knowledge(
    state: State<'_, AppState>,
    material_id: String,
) -> Result<(), GuiError> {
    let db = lock_db(&state)?;
    let mat = hermes_work::get_material(&db, &material_id)
        .map_err(|e| GuiError::Internal(e.to_string()))?
        .ok_or_else(|| GuiError::NotFound("材料不存在".into()))?;
    let kdb = state
        .knowledge_db
        .lock()
        .map_err(|e| GuiError::Internal(format!("knowledge db: {e}")))?;
    let now = chrono::Utc::now().to_rfc3339();
    let kid = format!("kn_{}", Uuid::new_v4().simple());
    kdb.execute(
        "INSERT INTO kb_entries (id, entry_type, title, content, summary, source_ref, tags, is_active, created_at, updated_at)
         VALUES (?1, 'note', ?2, ?3, ?4, ?5, '[]', 1, ?6, ?6)",
        rusqlite::params![
            kid,
            format!("确认知识：{}", mat.title),
            format!("律师确认材料「{}」为可长期复用知识，不是本案未定性扫描件。", mat.title),
            mat.title,
            mat.id,
            now
        ],
    )
    .map_err(|e| GuiError::Internal(e.to_string()))?;
    drop(kdb);
    hermes_work::confirm_material_as_knowledge(&db, &material_id, &kid, "confirmed")
        .map_err(|e| GuiError::Internal(e.to_string()))?;
    Ok(())
}
