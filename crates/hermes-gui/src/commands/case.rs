//! Case as a long-lived lawyer matter (not a folder, not a chat).

use hermes_work::Case;
use serde::Serialize;
use tauri::State;

use crate::error::GuiError;
use crate::state::AppState;

use super::work::{lock_db, WorkSummary};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CaseSummary {
    pub id: String,
    pub title: String,
    pub status: String,
    pub parties_json: String,
    pub cause: String,
    pub state_json: String,
    pub stage: String,
    pub timeline_json: String,
    pub strategy_json: String,
    pub legal_issues_json: String,
    pub legal_basis_json: String,
    pub communications_json: String,
    pub created_at: String,
    pub updated_at: String,
}

impl From<Case> for CaseSummary {
    fn from(c: Case) -> Self {
        Self {
            id: c.id,
            title: c.title,
            status: c.status,
            parties_json: c.parties_json,
            cause: c.cause,
            state_json: c.state_json,
            stage: c.stage,
            timeline_json: c.timeline_json,
            strategy_json: c.strategy_json,
            legal_issues_json: c.legal_issues_json,
            legal_basis_json: c.legal_basis_json,
            communications_json: c.communications_json,
            created_at: c.created_at,
            updated_at: c.updated_at,
        }
    }
}

fn parties_to_json(raw: Option<&str>) -> String {
    let s = raw.map(str::trim).unwrap_or("");
    if s.is_empty() {
        return "[]".into();
    }
    let names: Vec<String> = s
        .split([',', '，', '\n', '、'])
        .map(|p| p.trim().to_string())
        .filter(|p| !p.is_empty())
        .collect();
    let arr: Vec<serde_json::Value> = names
        .into_iter()
        .map(|name| serde_json::json!({ "name": name }))
        .collect();
    serde_json::to_string(&arr).unwrap_or_else(|_| "[]".into())
}

#[tauri::command]
pub async fn list_cases(state: State<'_, AppState>) -> Result<Vec<CaseSummary>, GuiError> {
    let db = lock_db(&state)?;
    let rows = hermes_work::list_cases(&db).map_err(|e| GuiError::Internal(e.to_string()))?;
    Ok(rows.into_iter().map(CaseSummary::from).collect())
}

#[tauri::command]
pub async fn get_case(state: State<'_, AppState>, id: String) -> Result<CaseSummary, GuiError> {
    let db = lock_db(&state)?;
    hermes_work::get_case(&db, &id)
        .map_err(|e| GuiError::Internal(e.to_string()))?
        .map(CaseSummary::from)
        .ok_or_else(|| GuiError::NotFound("案件不存在".into()))
}

#[tauri::command]
pub async fn create_case(
    state: State<'_, AppState>,
    title: String,
    cause: Option<String>,
    parties: Option<String>,
) -> Result<CaseSummary, GuiError> {
    let title = title.trim();
    if title.is_empty() {
        return Err(GuiError::Internal("请填写案件名称".into()));
    }
    if title.chars().count() > 80 {
        return Err(GuiError::Internal("名称请控制在 80 字以内".into()));
    }
    let mut case = Case::new(title);
    case.cause = cause.unwrap_or_default().trim().to_string();
    case.parties_json = parties_to_json(parties.as_deref());
    let db = lock_db(&state)?;
    hermes_work::insert_case(&db, &case).map_err(|e| GuiError::Internal(e.to_string()))?;
    Ok(CaseSummary::from(case))
}

#[tauri::command]
pub async fn update_case(
    state: State<'_, AppState>,
    id: String,
    title: String,
    cause: Option<String>,
    parties: Option<String>,
) -> Result<(), GuiError> {
    let title = title.trim();
    if title.is_empty() {
        return Err(GuiError::Internal("请填写案件名称".into()));
    }
    let db = lock_db(&state)?;
    let ok = hermes_work::update_case_identity(
        &db,
        &id,
        title,
        cause.as_deref().unwrap_or("").trim(),
        &parties_to_json(parties.as_deref()),
    )
    .map_err(|e| GuiError::Internal(e.to_string()))?;
    if !ok {
        return Err(GuiError::NotFound("案件不存在".into()));
    }
    Ok(())
}

#[tauri::command]
pub async fn attach_work_to_case(
    state: State<'_, AppState>,
    session_path: String,
    case_id: String,
) -> Result<(), GuiError> {
    let db = lock_db(&state)?;
    let work = hermes_work::work_for_session_path(&db, &session_path)
        .map_err(|e| GuiError::Internal(e.to_string()))?
        .ok_or_else(|| GuiError::NotFound("找不到这件工作".into()))?;
    hermes_work::get_case(&db, &case_id)
        .map_err(|e| GuiError::Internal(e.to_string()))?
        .ok_or_else(|| GuiError::NotFound("案件不存在".into()))?;
    hermes_work::set_work_case(&db, &work.id, &case_id)
        .map_err(|e| GuiError::Internal(e.to_string()))?;
    Ok(())
}

#[tauri::command]
pub async fn list_case_works(
    state: State<'_, AppState>,
    case_id: String,
) -> Result<Vec<WorkSummary>, GuiError> {
    let db = lock_db(&state)?;
    let rows = hermes_work::list_works_for_case(&db, &case_id)
        .map_err(|e| GuiError::Internal(e.to_string()))?;
    let titles = hermes_work::latest_output_title_by_work(&db).unwrap_or_default();
    Ok(rows
        .into_iter()
        .map(|w| {
            let output_title = titles.get(&w.id).cloned();
            let mut s = WorkSummary::from(w);
            s.output_title = output_title;
            s
        })
        .collect())
}

#[tauri::command]
pub async fn get_case_workspace(
    state: State<'_, AppState>,
    id: String,
) -> Result<hermes_work::CaseWorkspaceView, GuiError> {
    let db = lock_db(&state)?;
    hermes_work::load_case_workspace(&db, &id)
        .map_err(|e| GuiError::Internal(e.to_string()))?
        .ok_or_else(|| GuiError::NotFound("案件不存在".into()))
}

#[tauri::command]
pub async fn add_case_board_item(
    state: State<'_, AppState>,
    case_id: String,
    kind: String,
    body: String,
    extra: Option<serde_json::Value>,
) -> Result<(), GuiError> {
    let body = body.trim().to_string();
    if body.is_empty() && kind != "basis" && kind != "evidence" {
        return Err(GuiError::Internal("请填写内容".into()));
    }
    let extra = extra.unwrap_or(serde_json::Value::Null);
    let field = |k: &str| extra.get(k).and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
    let db = lock_db(&state)?;
    hermes_work::get_case(&db, &case_id)
        .map_err(|e| GuiError::Internal(e.to_string()))?
        .ok_or_else(|| GuiError::NotFound("案件不存在".into()))?;
    match kind.as_str() {
        "fact" => {
            hermes_work::insert_case_fact(&db, &case_id, &body, "unconfirmed")
                .map_err(|e| GuiError::Internal(e.to_string()))?;
        }
        "issue" => {
            hermes_work::insert_case_issue(&db, &case_id, &body)
                .map_err(|e| GuiError::Internal(e.to_string()))?;
        }
        "task" => {
            let mut t = hermes_work::Task::new(&body);
            t.case_id = Some(case_id.clone());
            t.kind = field("kind");
            hermes_work::insert_task(&db, &t).map_err(|e| GuiError::Internal(e.to_string()))?;
        }
        "decision" => {
            let mut d = hermes_work::Decision::new(&body);
            d.case_id = Some(case_id.clone());
            d.reason = field("reason");
            d.actor = {
                let a = field("actor");
                if a.is_empty() { "律师".into() } else { a }
            };
            hermes_work::insert_decision(&db, &d).map_err(|e| GuiError::Internal(e.to_string()))?;
        }
        "timeline" => {
            hermes_work::insert_case_timeline(&db, &case_id, &field("occurredAt"), &body)
                .map_err(|e| GuiError::Internal(e.to_string()))?;
        }
        "basis" => {
            hermes_work::insert_case_legal_basis(
                &db,
                &case_id,
                &field("kind"),
                &field("citation"),
                &body,
            )
            .map_err(|e| GuiError::Internal(e.to_string()))?;
        }
        "strategy" => {
            hermes_work::insert_case_strategy(&db, &case_id, &field("kind"), &body)
                .map_err(|e| GuiError::Internal(e.to_string()))?;
        }
        "comm" => {
            hermes_work::insert_case_communication(
                &db,
                &case_id,
                &field("occurredAt"),
                &field("channel"),
                &body,
            )
            .map_err(|e| GuiError::Internal(e.to_string()))?;
        }
        "evidence" => {
            let mid = field("materialId");
            if mid.is_empty() {
                return Err(GuiError::Internal("请选择材料".into()));
            }
            let fid = field("factId");
            let stance = field("stance");
            hermes_work::insert_case_evidence(
                &db,
                &case_id,
                &mid,
                if fid.is_empty() { None } else { Some(fid.as_str()) },
                if stance.is_empty() { "supports" } else { stance.as_str() },
            )
            .map_err(|e| GuiError::Internal(e.to_string()))?;
        }
        _ => return Err(GuiError::Internal("无法识别这一项".into())),
    }
    hermes_work::rebuild_derived_case(&db, &case_id)
        .map_err(|e| GuiError::Internal(e.to_string()))?;
    Ok(())
}

#[tauri::command]
pub async fn confirm_case_fact(state: State<'_, AppState>, id: String) -> Result<(), GuiError> {
    let db = lock_db(&state)?;
    let ok = hermes_work::confirm_case_fact(&db, &id).map_err(|e| GuiError::Internal(e.to_string()))?;
    if !ok {
        return Err(GuiError::NotFound("找不到这条事实".into()));
    }
    Ok(())
}

#[tauri::command]
pub async fn remove_case_board_item(
    state: State<'_, AppState>,
    kind: String,
    id: String,
    case_id: String,
) -> Result<(), GuiError> {
    let db = lock_db(&state)?;
    let ok = hermes_work::delete_case_board_item(&db, &kind, &id)
        .map_err(|e| GuiError::Internal(e.to_string()))?;
    if !ok {
        return Err(GuiError::NotFound("找不到这一项".into()));
    }
    if !case_id.trim().is_empty() {
        let _ = hermes_work::rebuild_derived_case(&db, &case_id);
    }
    Ok(())
}

#[tauri::command]
pub async fn set_case_stage(
    state: State<'_, AppState>,
    id: String,
    stage: String,
) -> Result<(), GuiError> {
    let db = lock_db(&state)?;
    hermes_work::get_case(&db, &id)
        .map_err(|e| GuiError::Internal(e.to_string()))?
        .ok_or_else(|| GuiError::NotFound("案件不存在".into()))?;
    hermes_work::set_case_stage(&db, &id, &stage).map_err(|e| GuiError::Internal(e.to_string()))?;
    Ok(())
}

#[tauri::command]
pub async fn mark_work_done(
    state: State<'_, AppState>,
    session_id: String,
) -> Result<(), GuiError> {
    let db = lock_db(&state)?;
    let ok = hermes_work::set_work_status_by_session_id(&db, &session_id, hermes_work::STATUS_DONE)
        .map_err(|e| GuiError::Internal(e.to_string()))?;
    if !ok {
        return Err(GuiError::NotFound("找不到这件工作".into()));
    }
    if let Some(work) = hermes_work::work_by_session_id(&db, &session_id)
        .map_err(|e| GuiError::Internal(e.to_string()))?
    {
        hermes_work::ensure_output_for_work(&db, &work)
            .map_err(|e| GuiError::Internal(e.to_string()))?;
    }
    Ok(())
}
