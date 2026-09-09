//! Lawyer-facing Work list. Session JSONL remains the transcript.

use hermes_work::Work;
use serde::Serialize;
use tauri::State;

use crate::error::GuiError;
use crate::state::AppState;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkSummary {
    /// Session meta id — still used as the chat runtime key.
    pub id: String,
    pub work_id: String,
    pub title: String,
    pub status: String,
    pub created_at: String,
    pub updated_at: String,
    pub path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub case_id: Option<String>,
    pub kind: String,
    pub work_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_title: Option<String>,
}

impl From<Work> for WorkSummary {
    fn from(w: Work) -> Self {
        Self {
            id: w.session_id,
            work_id: w.id,
            title: w.title,
            status: w.status,
            created_at: w.created_at,
            updated_at: w.last_active_at,
            path: w.session_path,
            case_id: w.case_id,
            kind: w.kind,
            work_type: w.work_type,
            output_title: None,
        }
    }
}

pub(crate) fn lock_db(state: &AppState) -> Result<std::sync::MutexGuard<'_, rusqlite::Connection>, GuiError> {
    state
        .work_db
        .lock()
        .map_err(|e| GuiError::Internal(format!("work db lock: {e}")))
}

#[tauri::command]
pub async fn list_works(state: State<'_, AppState>) -> Result<Vec<WorkSummary>, GuiError> {
    let db = lock_db(&state)?;
    let works = hermes_work::list_works(&db, 200)
        .map_err(|e| GuiError::Internal(e.to_string()))?;
    let titles = hermes_work::latest_output_title_by_work(&db).unwrap_or_default();
    Ok(works
        .into_iter()
        .map(|w| {
            let output_title = titles.get(&w.id).cloned();
            let mut s = WorkSummary::from(w);
            s.output_title = output_title;
            s
        })
        .collect())
}

pub fn record_new_session(
    state: &AppState,
    session_id: &str,
    path: &std::path::Path,
    created_at: &str,
    title: &str,
) -> Result<(), GuiError> {
    let db = lock_db(state)?;
    let path_str = path.to_string_lossy().into_owned();
    if hermes_work::work_for_session_path(&db, &path_str)
        .map_err(|e| GuiError::Internal(e.to_string()))?
        .is_some()
    {
        return Ok(());
    }
    let mut work = hermes_work::Work::new_open(session_id, path_str);
    work.title = title.to_string();
    work.created_at = created_at.to_string();
    work.updated_at = created_at.to_string();
    work.last_active_at = created_at.to_string();
    hermes_work::insert_work(&db, &work).map_err(|e| GuiError::Internal(e.to_string()))?;
    Ok(())
}

pub fn sync_title(state: &AppState, path: &str, title: &str) -> Result<(), GuiError> {
    let db = lock_db(state)?;
    let _ = hermes_work::update_title_by_session_path(&db, path, title)
        .map_err(|e| GuiError::Internal(e.to_string()))?;
    Ok(())
}

pub fn remove_for_path(state: &AppState, path: &str) -> Result<(), GuiError> {
    let db = lock_db(state)?;
    hermes_work::delete_by_session_path(&db, path).map_err(|e| GuiError::Internal(e.to_string()))?;
    Ok(())
}

pub fn touch_session(state: &AppState, session_id: &str) {
    if let Ok(db) = lock_db(state) {
        let _ = hermes_work::touch_by_session_id(&db, session_id);
    }
}

/// Minimum sufficient context for the current work (not the whole chat).
pub fn work_context_snapshot(state: &AppState, session_id: &str) -> String {
    let Ok(db) = lock_db(state) else {
        return String::new();
    };
    let Ok(Some(work)) = hermes_work::work_by_session_id(&db, session_id) else {
        return String::new();
    };
    let mut buf = String::from("## 当前工作\n");
    let title = if work.title.trim().is_empty() {
        "（未命名）"
    } else {
        work.title.trim()
    };
    buf.push_str(&format!("- 标题：{title}\n"));
    buf.push_str(&format!("- 状态：{}\n", work.status));
    let place = if work.work_type == hermes_work::WORK_TYPE_CASE {
        "案件工作 Case"
    } else {
        "碎活 Chat"
    };
    buf.push_str(&format!("- 工作发生地：{place}\n"));
    let kind_label = hermes_work::kind_label_zh(&work.kind);
    if !kind_label.is_empty() {
        buf.push_str(&format!("- 日常任务类型：{kind_label}\n"));
    }

    let mats_work = hermes_work::list_for_work(&db, &work.id).unwrap_or_default();
    if let Some(cid) = work.case_id.as_deref().filter(|s| !s.is_empty()) {
        if let Ok(Some(case)) = hermes_work::get_case(&db, cid) {
            buf.push_str("\n## 当前案件\n");
            buf.push_str(&format!("- 名称：{}\n", case.title));
            if !case.cause.trim().is_empty() {
                buf.push_str(&format!("- 案由：{}\n", case.cause.trim()));
            }
            if !case.stage.trim().is_empty() {
                buf.push_str(&format!("- 阶段：{}\n", case.stage.trim()));
            }
            buf.push('\n');
            let facts = hermes_work::list_case_facts(&db, cid).unwrap_or_default();
            let issues = hermes_work::list_case_issues(&db, cid).unwrap_or_default();
            let decisions = hermes_work::list_decisions_for_case(&db, cid).unwrap_or_default();
            let tasks = hermes_work::list_tasks_for_case(&db, cid).unwrap_or_default();
            if facts.is_empty() && issues.is_empty() && decisions.is_empty() {
                let st = hermes_work::parse_state(&case.state_json);
                buf.push_str(&hermes_work::snapshot_text(&st));
            } else {
                buf.push_str("- 已掌握事实：\n");
                if facts.is_empty() {
                    buf.push_str("  · 无\n");
                } else {
                    for (_, b, st, _) in facts.iter().take(20) {
                        buf.push_str(&format!("  · [{st}] {b}\n"));
                    }
                }
                buf.push_str("- 争议焦点：\n");
                if issues.is_empty() {
                    buf.push_str("  · 无\n");
                } else {
                    for (_, b, _) in issues.iter().take(20) {
                        buf.push_str(&format!("  · {b}\n"));
                    }
                }
                buf.push_str("- 已有决策：\n");
                if decisions.is_empty() {
                    buf.push_str("  · 无\n");
                } else {
                    for d in decisions.iter().take(20) {
                        buf.push_str(&format!("  · {}（{}）\n", d.body, d.reason));
                    }
                }
                buf.push_str("- 任务：\n");
                if tasks.is_empty() {
                    buf.push_str("  · 无\n");
                } else {
                    for t in tasks.iter().take(20) {
                        buf.push_str(&format!("  · [{}] {}\n", t.status, t.title));
                    }
                }
            }
            buf.push('\n');
            let mems = hermes_work::memories_for_context(&db, Some(cid)).unwrap_or_default();
            if !mems.is_empty() {
                buf.push_str("## 应加载的记忆（亲口/决策派生，不含推测）\n");
                for m in mems.into_iter().take(12) {
                    buf.push_str(&format!("- [{}|c={:.2}] {}\n", m.source, m.confidence, m.content));
                }
                buf.push('\n');
            }
            let mats_case = hermes_work::list_for_case(&db, cid).unwrap_or_default();
            let mut titles: Vec<String> = mats_case.into_iter().map(|m| m.title).collect();
            if titles.is_empty() {
                titles = mats_work.into_iter().map(|m| m.title).collect();
            }
            buf.push_str("\n## 相关材料（标题）\n");
            if titles.is_empty() {
                buf.push_str("- 无\n");
            } else {
                for t in titles.into_iter().take(20) {
                    buf.push_str(&format!("- {t}\n"));
                }
            }
            buf.push_str(
                "\n律师怎么定性就怎么用 case_update_state 写入（证据/争议点/亲口事实）。有误只在回复里提醒，不要拦。禁止贴分析全文。\n",
            );
        }
    } else {
        buf.push_str("- 未挂案件（日常工作）。禁止调用 case_update_state。\n");
        if !mats_work.is_empty() {
            buf.push_str("\n## 相关材料（标题）\n");
            for m in mats_work.into_iter().take(20) {
                buf.push_str(&format!("- {}\n", m.title));
            }
        }
        let mems = hermes_work::memories_for_context(&db, None).unwrap_or_default();
        if !mems.is_empty() {
            buf.push_str("\n## 应加载的记忆（亲口/决策派生，不含推测）\n");
            for m in mems.into_iter().take(8) {
                buf.push_str(&format!("- [{}] {}\n", m.source, m.content));
            }
        }
    }
    buf
}

pub fn record_turn_agent_run(
    db: &rusqlite::Connection,
    session_id: &str,
    user_text: &str,
    assistant_text: &str,
    tool_names: &[String],
) {
    let Ok(Some(work)) = hermes_work::work_by_session_id(&db, session_id) else {
        return;
    };
    let mats = hermes_work::list_for_work(&db, &work.id).unwrap_or_default();
    let mat_ids: Vec<String> = mats.iter().map(|m| m.id.clone()).collect();
    let mut run = hermes_work::AgentRun::new();
    run.work_id = Some(work.id);
    run.case_id = work.case_id.clone();
    run.input_context = user_text.chars().take(2000).collect();
    run.result = assistant_text.chars().take(4000).collect();
    run.materials_json = serde_json::to_string(&mat_ids).unwrap_or_else(|_| "[]".into());
    run.tools_json = serde_json::to_string(tool_names).unwrap_or_else(|_| "[]".into());
    let _ = hermes_work::insert_agent_run(&db, &run);
    if let Some(cid) = work.case_id.as_deref() {
        let _ = hermes_work::rebuild_derived_case(&db, cid);
    }
}
