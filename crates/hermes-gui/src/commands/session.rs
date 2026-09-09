use std::path::PathBuf;

use hermes_core::{Session, SessionEvent, SessionMeta};
use hermes_store::{self, SessionWriter};
use serde::Serialize;
use tauri::State;

use crate::error::GuiError;
use crate::state::{session_path_for, ActiveSession, AppState};

/// Sentinel title for empty sessions — frontend localizes via i18n.
pub const NEW_SESSION_TITLE: &str = "";

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionSummary {
    pub id: String,
    pub title: String,
    pub created_at: String,
    /// File mtime (last JSONL append). Used to group 今日 vs 历史.
    pub updated_at: String,
    pub path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub work_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub case_id: Option<String>,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub work_type: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LoadedSessionData {
    pub id: String,
    pub title: String,
    pub messages: Vec<MessageData>,
    pub input_tokens: u32,
    pub output_tokens: u32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MessageData {
    pub role: String,
    pub content: Vec<ContentBlockData>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub files: Vec<UiFileChip>,
    /// RFC3339. Omitted for historical messages that never got a stamp.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sent_at: Option<String>,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct UiFileChip {
    pub name: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase", tag = "type")]
pub enum ContentBlockData {
    #[serde(rename_all = "camelCase")]
    Text { text: String },
    #[serde(rename_all = "camelCase")]
    Thinking { thinking: String },
    #[serde(rename_all = "camelCase")]
    ToolUse {
        id: String,
        name: String,
        input: serde_json::Value,
    },
    #[serde(rename_all = "camelCase")]
    ToolResult {
        tool_use_id: String,
        content: String,
        is_error: bool,
    },
}

fn content_block_to_data(block: &hermes_core::ContentBlock) -> ContentBlockData {
    match block {
        hermes_core::ContentBlock::Text { text } => ContentBlockData::Text { text: text.clone() },
        hermes_core::ContentBlock::Thinking { thinking, .. } => {
            ContentBlockData::Thinking { thinking: thinking.clone() }
        }
        hermes_core::ContentBlock::ToolUse { id, name, input } => ContentBlockData::ToolUse {
            id: id.clone(),
            name: name.clone(),
            input: input.clone(),
        },
        hermes_core::ContentBlock::ToolResult {
            tool_use_id,
            content,
            is_error,
        } => ContentBlockData::ToolResult {
            tool_use_id: tool_use_id.clone(),
            content: content.clone(),
            is_error: *is_error,
        },
        hermes_core::ContentBlock::Image { source } => ContentBlockData::Text {
            text: format!("[图片: {}]", source.media_type),
        },
    }
}

fn display_title(raw: &str) -> String {
    let t = raw.trim();
    if t.is_empty() || t == "New Chat" {
        NEW_SESSION_TITLE.into()
    } else {
        t.to_string()
    }
}

fn user_message_for_ui(m: &hermes_core::Message) -> MessageData {
    let text = hermes_core::visible_user_question(&m.content);
    let names = hermes_core::upload_names_from_blocks(&m.content);
    let mut content = Vec::new();
    if !text.is_empty() {
        content.push(ContentBlockData::Text { text });
    }
    MessageData {
        role: "user".into(),
        content,
        files: names
            .into_iter()
            .map(|name| UiFileChip { name })
            .collect(),
        sent_at: m.sent_at.map(|t| t.to_rfc3339()),
    }
}

fn file_updated_at(path: &std::path::Path, fallback: &str) -> String {
    std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .map(|t| chrono::DateTime::<chrono::Utc>::from(t).to_rfc3339())
        .unwrap_or_else(|| fallback.to_string())
}

#[tauri::command]
pub async fn list_sessions() -> Result<Vec<SessionSummary>, GuiError> {
    let sessions_dir = hermes_core::data_path("sessions");
    if !sessions_dir.exists() {
        return Ok(Vec::new());
    }

    let mut paths = hermes_store::list_sessions(&sessions_dir)
        .map_err(|e| GuiError::Session(e.to_string()))?;
    // Cap list size for UI responsiveness (newest first from list_sessions).
    paths.truncate(200);

    let mut entries: Vec<SessionSummary> = Vec::with_capacity(paths.len());
    for path in paths {
        match hermes_store::peek_session_list_entry(&path) {
            Ok(peek) => {
                entries.push(SessionSummary {
                    id: peek.id,
                    title: display_title(&peek.title),
                    created_at: peek.created_at.clone(),
                    updated_at: file_updated_at(&path, &peek.created_at),
                    path: path.to_string_lossy().into_owned(),
                    work_id: None,
                    case_id: None,
                    kind: String::new(),
                    work_type: String::new(),
                });
            }
            Err(e) => {
                tracing::warn!(path = %path.display(), error = %e, "skip broken session in list");
            }
        }
    }
    Ok(entries)
}

#[tauri::command]
pub async fn new_session(
    state: State<'_, AppState>,
    kind: Option<String>,
    title: Option<String>,
) -> Result<SessionSummary, GuiError> {
    let model = state.model();
    let provider = state
        .config
        .read()
        .map(|c| c.default_provider.clone())
        .unwrap_or_else(|_| "anthropic".into());
    let meta = SessionMeta::new(model, provider);
    let path = session_path_for(&meta).map_err(|e| GuiError::Session(e.to_string()))?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| GuiError::Session(e.to_string()))?;
    }
    let mut writer = SessionWriter::create(&path).map_err(|e| GuiError::Session(e.to_string()))?;
    writer
        .append(&SessionEvent::Meta(meta.clone()))
        .map_err(|e| GuiError::Session(e.to_string()))?;

    let id = meta.id.clone();
    let created_at = meta.created_at.to_rfc3339();

    let session = Session::new(meta);
    state.sessions.lock().await.insert(
        id.clone(),
        ActiveSession {
            session,
            writer,
            path: path.clone(),
        },
    );

    let initial_title = title
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(NEW_SESSION_TITLE);

    if let Err(e) = super::work::record_new_session(
        &state,
        &id,
        &path,
        &created_at,
        initial_title,
    ) {
        tracing::warn!(error = %e, "record work for new session");
    }

    let kind = kind
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("");
    if !kind.is_empty() {
        if let Ok(db) = super::work::lock_db(&state) {
            let _ = hermes_work::set_work_kind_by_session_id(
                &db,
                &id,
                kind,
                Some(initial_title),
            );
        }
    }

    let (work_id, case_id, stored_kind, stored_title, stored_type) =
        match super::work::lock_db(&state).ok().and_then(|db| {
            hermes_work::work_by_session_id(&db, &id).ok().flatten()
        }) {
            Some(w) => (Some(w.id), w.case_id, w.kind, w.title, w.work_type),
            None => (
                None,
                None,
                kind.to_string(),
                initial_title.to_string(),
                hermes_work::WORK_TYPE_CHAT.to_string(),
            ),
        };

    Ok(SessionSummary {
        id,
        title: stored_title,
        created_at: created_at.clone(),
        updated_at: created_at,
        path: path.to_string_lossy().into_owned(),
        work_id,
        case_id,
        kind: stored_kind,
        work_type: stored_type,
    })
}

#[tauri::command]
pub async fn load_session(
    state: State<'_, AppState>,
    path: String,
) -> Result<LoadedSessionData, GuiError> {
    tracing::info!(%path, "load_session start");
    let path = PathBuf::from(&path);
    let session = hermes_store::read_session(&path).map_err(|e| {
        tracing::error!(error = %e, path = %path.display(), "load_session read failed");
        GuiError::Session(format!("无法打开会话：{e}。文件可能已损坏或被删除。"))
    })?;
    let id = session.meta.id.clone();

    let messages: Vec<MessageData> = session
        .messages
        .iter()
        .map(|m| match m.role {
            hermes_core::Role::User => {
                let only_tool_results = !m.content.is_empty()
                    && m.content.iter().all(|b| {
                        matches!(b, hermes_core::ContentBlock::ToolResult { .. })
                    });
                if only_tool_results {
                    MessageData {
                        role: "user".into(),
                        content: m.content.iter().map(content_block_to_data).collect(),
                        files: Vec::new(),
                        sent_at: m.sent_at.map(|t| t.to_rfc3339()),
                    }
                } else {
                    user_message_for_ui(m)
                }
            }
            hermes_core::Role::Assistant => MessageData {
                role: "assistant".into(),
                content: m.content.iter().map(content_block_to_data).collect(),
                files: Vec::new(),
                sent_at: None,
            },
        })
        .collect();

    tracing::info!(
        %id,
        messages = messages.len(),
        input_tokens = session.total_input_tokens,
        output_tokens = session.total_output_tokens,
        "load_session ok"
    );

    let shown_title = if session.title.trim().is_empty() {
        let q = session
            .messages
            .iter()
            .find(|m| m.role == hermes_core::Role::User)
            .map(|m| {
                hermes_core::title_from_question(
                    &hermes_core::visible_user_question(&m.content),
                    40,
                )
            })
            .unwrap_or_default();
        display_title(&q)
    } else {
        session.title.clone()
    };

    let data = LoadedSessionData {
        id: id.clone(),
        title: shown_title,
        messages,
        input_tokens: session.total_input_tokens,
        output_tokens: session.total_output_tokens,
    };

    let writer =
        SessionWriter::open_append(&path).map_err(|e| GuiError::Session(e.to_string()))?;
    state.sessions.lock().await.insert(
        id,
        ActiveSession {
            session,
            writer,
            path,
        },
    );

    Ok(data)
}

#[tauri::command]
pub async fn delete_session(
    state: State<'_, AppState>,
    path: String,
) -> Result<(), GuiError> {
    let path = PathBuf::from(&path);
    {
        let mut sessions = state.sessions.lock().await;
        sessions.retain(|_, active| active.path != path);
    }
    if path.exists() {
        std::fs::remove_file(&path).map_err(|e| GuiError::Session(e.to_string()))?;
    }
    let path_str = path.to_string_lossy();
    if let Err(e) = super::work::remove_for_path(&state, path_str.as_ref()) {
        tracing::warn!(error = %e, "delete work row");
    }
    Ok(())
}

#[tauri::command]
pub async fn rename_session(
    state: State<'_, AppState>,
    path: String,
    title: String,
) -> Result<String, GuiError> {
    let title = title.trim().to_string();
    if title.is_empty() {
        return Err(GuiError::Session("名称不能为空".into()));
    }
    if title.chars().count() > 80 {
        return Err(GuiError::Session("名称请控制在 80 字以内".into()));
    }
    let path = PathBuf::from(&path);
    {
        let mut sessions = state.sessions.lock().await;
        if let Some(active) = sessions.values_mut().find(|a| a.path == path) {
            active.session.title = title.clone();
            active
                .writer
                .append(&SessionEvent::Title(title.clone()))
                .map_err(|e| GuiError::Session(e.to_string()))?;
            let path_str = path.to_string_lossy();
            let _ = super::work::sync_title(&state, path_str.as_ref(), &title);
            return Ok(title);
        }
    }
    if !path.exists() {
        return Err(GuiError::Session("会话不存在".into()));
    }
    let mut writer =
        SessionWriter::open_append(&path).map_err(|e| GuiError::Session(e.to_string()))?;
    writer
        .append(&SessionEvent::Title(title.clone()))
        .map_err(|e| GuiError::Session(e.to_string()))?;
    let path_str = path.to_string_lossy();
    let _ = super::work::sync_title(&state, path_str.as_ref(), &title);
    Ok(title)
}
