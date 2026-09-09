use hermes_core::SessionEvent;
use hermes_store::SessionWriter;
use hermes_turn::{ConfirmAction, TurnConfig, TurnEvent};
use tauri::ipc::Channel;
use tauri::State;

use serde::Deserialize;
use crate::attachment_read::{is_unread_extracted, unread_hint};
use crate::context::ContextSources;
use crate::error::GuiError;
use crate::events::ChatStreamEvent;
use crate::state::{ActiveSession, AppState};
/// Max characters of converted document text embedded into the user message.
/// Beyond this, text is truncated with a clear note (full file remains on disk).
const MAX_EMBEDDED_DOC_CHARS: usize = 80_000;

/// One file attachment sent with a message (base64-encoded).
#[derive(Deserialize)]
pub(crate) struct Attachment {
    name: String,
    media_type: String,
    data: String,
}


#[tauri::command]
#[allow(non_snake_case)]
pub async fn send_message(
    state: State<'_, AppState>,
    session_id: String,
    content: String,
    attachments: Vec<Attachment>,
    // camelCase for Tauri/JS interop. true = optional knowledge_search allowed.
    referenceKnowledge: Option<bool>,
    on_event: Channel<ChatStreamEvent>,
) -> Result<(), GuiError> {
    let reference_knowledge = referenceKnowledge.unwrap_or(false);
    tracing::info!(
        %session_id,
        content_len = content.len(),
        attachments = attachments.len(),
        reference_knowledge,
        "send_message start"
    );
    if !hermes_core::can_use_main() {
        return Err(GuiError::Config("license_locked".into()));
    }
    if state.needs_setup() {
        tracing::warn!(%session_id, "send_message blocked: needs_setup");
        return Err(GuiError::Config(
            "请先完成初始设置：在设置向导中填写 API Key".into(),
        ));
    }
    crate::commands::work::touch_session(&state, &session_id);
    if let Ok(mut g) = state.turn_session.lock() {
        *g = Some(session_id.clone());
    }

    let provider = state
        .provider
        .read()
        .map_err(|e| GuiError::Internal(format!("provider lock: {e}")))?
        .clone();
    let host = state.host.clone();
    let model = state.model();
    let mut max_tokens = state.max_tokens();
    let tools = state.tools.lock().await.clone();
    let skills = state.skills.lock().await.clone();
    let workspace_root = state.workspace_root();
    let (limits, cfg_allow, cfg_deny) = {
        let cfg = state
            .config
            .read()
            .map_err(|e| GuiError::Internal(format!("config lock: {e}")))?;
        // Lawyer defaults when [permissions].allow is empty:
        // ① 读/分析/模板生成/卷宗内写入 → 默认放行（工作区沙箱）
        // ② 删除、bash、MCP、造 skill、沙箱外 → 仍确认
        let allow = if cfg.permissions.allow.is_empty() {
            vec![
                // Read & analyze
                "read".into(),
                "grep".into(),
                "glob".into(),
                "think".into(),
                "convert".into(),
                "file_list".into(),
                "file_search".into(),
                "file_preview".into(),
                "file_tree".into(),
                "doc_list".into(),
                "doc_find".into(),
                // Workspace writes (sandboxed to workspace root in tools) — main lawyer path
                "write".into(),
                "edit".into(),
                "file_mkdir".into(),
                "file_move".into(),
                "file_copy".into(),
                // Knowledge: search only when user enables 参考知识库 (see turn prompt).
                // knowledge_save / knowledge_relate 不默认放行——界面「记入办案经验」
                "knowledge_search".into(),
                // 法规库（预装只读国家规范语料）— 始终可查，与用户知识库分离
                "statute_search".into(),
                "statute_get".into(),
                // Memory (notes)
                "memory_save".into(),
                "memory_search".into(),
                // User Word/Excel 模板库
                "file_template_list".into(),
                "file_template_get".into(),
                "file_template_render".into(),
                "file_template_import".into(), // 入库前 UI 已脱敏确认；Agent 路径可直接写库
                // Markdown 写作骨架（create/delete 仍需确认）
                "template_list".into(),
                "template_get".into(),
                "template_render".into(),
                // Web
                "web_search".into(),
                "web_fetch".into(),
                "skill_read".into(),
                "skill_list".into(),
                "case_update_state".into(),
                // NOT auto-allowed (still confirm):
                // bash, file_delete, subagent, mcp, propose_skill, knowledge_save, knowledge_relate, ...
            ]
        } else {
            cfg.permissions.allow.clone()
        };
        (cfg.limits, allow, cfg.permissions.deny.clone())
    };

    // Build the per-turn permission checker by merging the persistent
    // `[permissions]` config with the session-scoped "Always Allow" list.
    let mut allow_rules: Vec<String> = cfg_allow;
    allow_rules.extend(state.always_allowed_tools.lock().await.iter().cloned());
    let permissions = hermes_turn::PermissionChecker::new(&allow_rules, &cfg_deny);

    // Ensure the session is in memory. Never silently create a *new* meta with a
    // different id — that forks history from the frontend's session_id.
    {
        let mut sessions = state.sessions.lock().await;
        if !sessions.contains_key(&session_id) {
            match hydrate_session_by_id(&session_id) {
                Ok(active) => {
                    sessions.insert(session_id.clone(), active);
                }
                Err(e) => {
                    return Err(GuiError::Session(format!(
                        "会话不存在或无法加载（{e}）。请重新点击左侧会话或新建对话。"
                    )));
                }
            }
        }
    }

    let mut sessions = state.sessions.lock().await;
    let active_session = sessions
        .get_mut(&session_id)
        .ok_or_else(|| GuiError::Session("会话状态异常，请新建对话".into()))?;

    let identity_prompt = crate::commands::work::lock_db(&state)
        .ok()
        .and_then(|db| hermes_work::person_turn_prompt(&db).ok())
        .unwrap_or_default();
    let work_snapshot = crate::commands::work::work_context_snapshot(&state, &session_id);
    let work_kind = crate::commands::work::lock_db(&state)
        .ok()
        .and_then(|db| hermes_work::work_by_session_id(&db, &session_id).ok().flatten())
        .map(|w| w.kind)
        .filter(|k| !k.is_empty());
    let sources = ContextSources {
        base: None,
        identity: Some(identity_prompt.clone()),
        // File notes are memos (item 19): default NOT injected. Domain memories go via work snapshot.
        pinned: &[],
        active: &[],
        all_skills: &skills,
        tools: &tools,
        workspace_root: &workspace_root,
        limits,
        work_snapshot: Some(work_snapshot),
        work_kind,
    };
    let mut turn_system = sources.build_turn_system(&content);
    if reference_knowledge {
        turn_system.push_str(
            "\n\n## 本回合：用户已开启「参考经验库」（办案经验）\n\
             ### 提问收窄（强制 · 先于检索）\n\
             若用户问题**过笼统**（例如仅「遗嘱继承怎么应对」「借贷案一般怎么打」、短句且无案由+争点/证据/程序中的具体点），则：\n\
             1. **先反问 1～2 个收窄问题**（例：自书/代书？争点是效力还是份额？是否有失联继承人？）\n\
             2. **在用户补充前不要** knowledge_search，**不要**输出长篇「通常法院会…」通识手册；\n\
             3. 可给 1 句说明：需要案由+关键争点/证据类型才能用你库里的经验作答。\n\
             若用户已写清案由+争点/程序/证据类型，再检索。\n\
             ### 何时检索\n\
             提取案由/争议类型/关键词后，可调用 knowledge_search（limit≤6）。\n\
             优先不设 entry_type（系统会优先返回 playbook → strategy → evidence → rule → case）。\n\
             也可 entry_type=strategy 专查路径，entry_type=evidence 专查采信教训，entry_type=rule 专查规则句。\n\
             ### 如何回答（路径级 · 仅用命中内容）\n\
             当用户问「这类案怎么应对 / 怎么举证 / 证据是否采信 / 常规打法」且问题已足够具体时，按下列结构作答：\n\
             1. **应对路径要点**（来自 strategy/playbook 命中；无则写「库内暂无」）\n\
             2. **举证路线**（证明目标与建议证据；主结构；无则写「库内暂无」）\n\
             3. **采信教训**（来自 evidence；放在举证目标下，可带 n=计数；不孤立评判证据好坏）\n\
             4. **可引用规则句**（来自 rule；要件→法条→结论）\n\
             5. **尺度线索**（样本级金额/结果；无则不编造）\n\
             6. **样本案号**（source_ref）\n\
             ### 纪律（强制）\n\
             - 引用必须标注「【经验库·非本案原文】」+ 案号；\n\
             - **禁止**用经验库填补本案未写明事实；本案事实仍以用户材料/文书原文为准；\n\
             - 命中很少（n<3）时禁止说「法院通常/一定/一般判」；\n\
             - 仍禁止自动 knowledge_save（沉淀走界面「记入办案经验」）。\n",
        );
    } else {
        turn_system.push_str(
            "\n\n## 本回合：未开启「参考经验库」\n\
             **禁止**调用 knowledge_search / knowledge_save / knowledge_relate。\n\
             仅依据用户上传文书与对话内容分析。查法条用 statute_*（法规库）。\n",
        );
    }

    // Build message content: text + attachments
    let mut blocks: Vec<hermes_core::ContentBlock> = vec![
        hermes_core::ContentBlock::Text { text: content.clone() },
    ];

    // Save uploaded files to workspace/uploads/ and give AI the path
    // so it can use its own tools (read, bash, etc.) to access them.
    // For .docx/.pdf we also try to convert and embed text as convenience;
    // for .doc (old binary format) we skip conversion entirely.
    tracing::info!(count=%attachments.len(), "processing attachments");
    for att in &attachments {
        tracing::info!(name=%att.name, mime=%att.media_type, "attachment");
        let mime_lower = att.media_type.to_lowercase();
        let _name_lower = att.name.to_lowercase();

        if mime_lower.starts_with("image/") {
            if let Ok(bytes) = crate::error::base64_decode(&att.data) {
                if let Ok(ingested) = crate::commands::material::ingest_chat_bytes(
                    &state,
                    &att.name,
                    &att.media_type,
                    &bytes,
                    &session_id,
                ) {
                    if let Some(warn) = crate::commands::material::record_attachment_as_case_evidence(
                        &state,
                        &session_id,
                        &ingested.material.id,
                        &att.name,
                        &content,
                    ) {
                        blocks.push(hermes_core::ContentBlock::Text {
                            text: format!("\n[{warn}]\n"),
                        });
                    }
                }
            }
            blocks.push(hermes_core::ContentBlock::Image {
                source: hermes_core::ImageSource {
                    kind: "base64".into(),
                    media_type: att.media_type.clone(),
                    data: att.data.clone(),
                },
            });
        } else {
            // Save file to workspace for AI to read via its tools.
            // All files (PDF, DOCX, DOC, etc.) are saved and the path
            // is included in the conversation so the AI can use read/bash.
            let ext = std::path::Path::new(&att.name)
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("");

            let bytes = match crate::error::base64_decode(&att.data) {
                Ok(b) => b,
                Err(e) => {
                    tracing::warn!(error=%e, "base64 decode failed");
                    blocks.push(hermes_core::ContentBlock::Text {
                        text: format!("\n[文件解码失败: {} — {}]\n", att.name, e),
                    });
                    continue;
                }
            };

            let ingested = match crate::commands::material::ingest_chat_bytes(
                &state,
                &att.name,
                &att.media_type,
                &bytes,
                &session_id,
            ) {
                Ok(r) => r,
                Err(e) => {
                    tracing::warn!(error=%e, "material ingest failed");
                    blocks.push(hermes_core::ContentBlock::Text {
                        text: format!("\n[文件保存失败: {} — {}]\n", att.name, e),
                    });
                    continue;
                }
            };
            let final_path = std::path::PathBuf::from(&workspace_root).join(&ingested.material.rel_path);
            tracing::info!(
                path=%final_path.display(),
                size=%bytes.len(),
                reused=%ingested.reused,
                "file saved as material"
            );
            if let Some(warn) = crate::commands::material::record_attachment_as_case_evidence(
                &state,
                &session_id,
                &ingested.material.id,
                &att.name,
                &content,
            ) {
                blocks.push(hermes_core::ContentBlock::Text {
                    text: format!("\n[{warn}]\n"),
                });
            }

            let path_str = final_path.display().to_string();

            let doc_ext = ext.to_lowercase();
            let try_convert = matches!(doc_ext.as_str(), "pdf" | "docx" | "doc");
            if try_convert {
                match hermes_convert::convert(&final_path).await {
                    Ok(doc) if !is_unread_extracted(&doc.text) => {
                        if let Ok(db) = crate::commands::work::lock_db(&state) {
                            let _ = hermes_work::put_material_text(
                                &db,
                                &ingested.material.id,
                                &doc.text,
                            );
                        }
                        let _ = hermes_work::StorageLayout::from_data_root(hermes_core::data_root())
                            .write_extracted(&ingested.material.id, &doc.text);
                        let (body, truncated) =
                            truncate_chars(&doc.text, MAX_EMBEDDED_DOC_CHARS);
                        let note = if truncated {
                            format!(
                                "\n⚠ 正文过长（共 {} 字符），此处仅嵌入前 {} 字符。完整文件在磁盘，请用 read/convert 按需分段阅读。\n",
                                doc.char_count, MAX_EMBEDDED_DOC_CHARS
                            )
                        } else {
                            String::new()
                        };
                        blocks.push(hermes_core::ContentBlock::Text {
                            text: format!(
                                "\n--- 文件内容: {} ({} 字符) ---\n文件路径: {}（文件保存在工作区，可用 read 工具读取原始文件）\n{}{}\n--- 文件内容结束 ---\n",
                                att.name, doc.char_count, path_str, note, body
                            ),
                        });
                    }
                    Ok(doc) => {
                        let hint = unread_hint(&att.name);
                        let _ = on_event.send(ChatStreamEvent::FileUnread {
                            name: att.name.clone(),
                            hint: hint.clone(),
                        });
                        blocks.push(hermes_core::ContentBlock::Text { text: hint });
                        blocks.push(hermes_core::ContentBlock::Text {
                            text: format!(
                                "\n[用户上传了文件: {}]\n文件路径: {}（提取正文过少，仅 {} 字符，可能是扫描件或旧版 Word。禁止假装已读全文。）\n",
                                att.name, path_str, doc.char_count
                            ),
                        });
                    }
                    Err(e) => {
                        let hint = unread_hint(&att.name);
                        let _ = on_event.send(ChatStreamEvent::FileUnread {
                            name: att.name.clone(),
                            hint: hint.clone(),
                        });
                        blocks.push(hermes_core::ContentBlock::Text { text: hint });
                        blocks.push(hermes_core::ContentBlock::Text {
                            text: format!(
                                "\n[用户上传了文件: {}]\n文件路径: {}（自动转换失败: {}。禁止假装已读全文。）\n",
                                att.name, path_str, e
                            ),
                        });
                    }
                }
            } else {
                blocks.push(hermes_core::ContentBlock::Text {
                    text: format!(
                        "\n[用户上传了文件: {}]\n文件路径: {}（原始文件已保存在工作区，可用 read 或 convert 工具读取和分析）\n",
                        att.name, path_str
                    ),
                });
            }
        }
    }

    let sent_at = chrono::Utc::now();
    let mut user_msg = hermes_core::Message::new(hermes_core::Role::User, blocks);
    user_msg.sent_at = Some(sent_at);
    active_session.session.messages.push(user_msg.clone());
    let _ = active_session
        .writer
        .append(&SessionEvent::UserSentAt(sent_at));
    let _ = active_session
        .writer
        .append(&SessionEvent::Message(user_msg.clone()));
    if active_session.session.title.trim().is_empty() {
        let vis = hermes_core::visible_user_question(&user_msg.content);
        let derived = hermes_core::title_from_question(&vis, 40);
        if !derived.is_empty() {
            active_session.session.title = derived.clone();
            let _ = active_session
                .writer
                .append(&SessionEvent::Title(derived));
        }
    }

    let history = active_session.session.messages.clone();
    drop(sessions);

    // Snapshot for the propose_skill tool to read mid-turn. Must be set
    // before run_turn fires because the tool may be invoked during it.
    if let Ok(mut guard) = state.propose_messages.write() {
        *guard = history.clone();
    }

    let (cancel_tx, cancel_rx) = tokio::sync::oneshot::channel::<()>();
    state
        .cancel_tokens
        .lock()
        .await
        .insert(session_id.clone(), cancel_tx);

    // Confirmation channel for dangerous tool calls.
    let (confirm_tx, mut confirm_rx) =
        tokio::sync::mpsc::channel::<hermes_turn::ConfirmRequest>(8);
    let confirm_tokens_arc = state.confirm_tokens.clone();

    let sid = session_id.clone();
    let work_db = state.work_db.clone();
    let sessions_arc = state.sessions.clone();
    let cancel_tokens_arc = state.cancel_tokens.clone();
    let propose_queue = state.propose_queue.clone();

    // Case-analysis product gate: multi auto-continue if incomplete / max_tokens.
    let case_intent = crate::case_analysis_gate::is_case_analysis_intent(&content)
        || {
            let lower = content.to_lowercase();
            !attachments.is_empty()
                && (lower.contains("分析")
                    || lower.contains("判决")
                    || lower.contains("案子")
                    || lower.contains("案例")
                    || content.trim().is_empty())
        };
    // Case reports are long: floor max_tokens so providers with low defaults do not cut mid-report.
    if case_intent {
        max_tokens = max_tokens.max(8_192);
    }
    // Max automatic continue turns after the first response (U1).
    const CASE_AUTO_CONTINUE_MAX: u32 = 2;

    tokio::spawn(async move {
        let config = TurnConfig {
            model: model.clone(),
            system: if turn_system.is_empty() {
                None
            } else {
                Some(turn_system.clone())
            },
            max_tokens,
            max_tool_rounds: limits.max_tool_rounds,
            permissions: permissions.clone(),
        };

        let cancelled = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let cancelled_flag = cancelled.clone();

        // Suppress TurnEvent::Done until all auto-continues finish so the UI
        // keeps streaming as one assistant reply.
        let make_handler = |evt: Channel<ChatStreamEvent>,
                            cancelled: std::sync::Arc<std::sync::atomic::AtomicBool>| {
            move |event: TurnEvent| match event {
                TurnEvent::TextDelta(text) => {
                    let _ = evt.send(ChatStreamEvent::TextDelta { text });
                }
                TurnEvent::ThinkingDelta(text) => {
                    let _ = evt.send(ChatStreamEvent::ThinkingDelta { text });
                }
                TurnEvent::ToolUseStart { id, name } => {
                    let _ = evt.send(ChatStreamEvent::ToolUseStart { id, name });
                }
                TurnEvent::ToolExecStart { id, name, summary, .. } => {
                    let _ = evt.send(ChatStreamEvent::ToolExecStart { id, name, summary });
                }
                TurnEvent::ToolConfirmPending {
                    id,
                    tool_name,
                    summary,
                } => {
                    let _ = evt.send(ChatStreamEvent::ConfirmRequired {
                        id,
                        tool_name,
                        summary,
                    });
                }
                TurnEvent::ToolUseResult {
                    id,
                    content,
                    is_error,
                } => {
                    let _ = evt.send(ChatStreamEvent::ToolUseResult {
                        id,
                        content,
                        is_error,
                    });
                }
                TurnEvent::Usage {
                    input_tokens,
                    output_tokens,
                } => {
                    let _ = evt.send(ChatStreamEvent::UsageUpdate {
                        input_tokens,
                        output_tokens,
                    });
                }
                TurnEvent::Error(message) => {
                    if message.contains("cancelled") {
                        cancelled.store(true, std::sync::atomic::Ordering::SeqCst);
                    }
                    let _ = evt.send(ChatStreamEvent::Error { message });
                }
                TurnEvent::Done => {
                    // Deferred — emit once after optional auto-continue.
                }
            }
        };

        let confirm_tokens = confirm_tokens_arc.clone();
        let ct = confirm_tokens.clone();
        let confirm_bridge = tokio::spawn(async move {
            while let Some(req) = confirm_rx.recv().await {
                ct.lock().await.insert(req.id, req.reply);
            }
        });

        let on_turn_event = make_handler(on_event.clone(), cancelled_flag.clone());
        tracing::debug!(%sid, history_msgs = history.len(), "run_turn begin");
        let result = hermes_turn::run_turn(
            provider.as_ref(),
            host.as_ref(),
            &tools,
            &history,
            &config,
            Some(confirm_tx),
            on_turn_event,
            cancel_rx,
        )
        .await;

        let mut full_assistant = String::new();
        let mut history_acc = history.clone();
        let mut last_hit_max_tokens = false;
        let mut tools_used: Vec<String> = Vec::new();
        match &result {
            Ok(output) => {
                full_assistant =
                    crate::case_analysis_gate::collect_assistant_text(&output.new_messages);
                last_hit_max_tokens = output.hit_max_tokens();
                history_acc.extend(output.new_messages.clone());
                tracing::info!(
                    %sid,
                    new_messages = output.new_messages.len(),
                    input_tokens = output.usage.input_tokens,
                    output_tokens = output.usage.output_tokens,
                    assistant_chars = full_assistant.chars().count(),
                    stop_reason = ?output.stop_reason,
                    "run_turn ok"
                );
                tools_used.extend(output.new_messages.iter().flat_map(|m| {
                    m.content.iter().filter_map(|b| match b {
                        hermes_core::ContentBlock::ToolUse { name, .. } => Some(name.clone()),
                        _ => None,
                    })
                }));
                if let Some(s) = sessions_arc.lock().await.get_mut(&sid) {
                    for msg in &output.new_messages {
                        s.session.messages.push(msg.clone());
                        let _ = s.writer.append(&SessionEvent::Message(msg.clone()));
                    }
                    s.session.total_input_tokens += output.usage.input_tokens;
                    s.session.total_output_tokens += output.usage.output_tokens;
                }
            }
            Err(e) => {
                tracing::error!(%sid, error=%e, "run_turn failed");
            }
        }

        // Auto-continue up to CASE_AUTO_CONTINUE_MAX when report incomplete or cut by max_tokens.
        let mut continues_done = 0u32;
        while case_intent
            && result.is_ok()
            && !cancelled.load(std::sync::atomic::Ordering::SeqCst)
            && continues_done < CASE_AUTO_CONTINUE_MAX
        {
            let gate = crate::case_analysis_gate::CaseReportGate::evaluate(&full_assistant);
            if !gate.needs_auto_continue(last_hit_max_tokens) {
                break;
            }
            continues_done += 1;
            tracing::info!(
                missing = ?gate.missing_labels(),
                hit_max_tokens = last_hit_max_tokens,
                continues_done,
                "case-analysis incomplete — auto-continue"
            );
            let note = format!(
                "\n\n---\n**（系统）报告未完整**（缺少：{}{}），正在自动续写（{}/{}）…\n\n",
                gate.missing_labels().join("、"),
                if last_hit_max_tokens {
                    "；且输出长度触顶"
                } else {
                    ""
                },
                continues_done,
                CASE_AUTO_CONTINUE_MAX
            );
            let _ = on_event.send(ChatStreamEvent::TextDelta { text: note });

            let cont_text = gate.continue_user_prompt();
            let cont_msg = hermes_core::Message::new(
                hermes_core::Role::User,
                vec![hermes_core::ContentBlock::Text { text: cont_text }],
            );
            // Continue prompt is only for the model (not stored as a user bubble).
            let mut history_for_turn = history_acc.clone();
            history_for_turn.push(cont_msg);

            let (cancel_tx2, cancel_rx2) = tokio::sync::oneshot::channel::<()>();
            cancel_tokens_arc
                .lock()
                .await
                .insert(sid.clone(), cancel_tx2);

            let (confirm_tx2, mut confirm_rx2) =
                tokio::sync::mpsc::channel::<hermes_turn::ConfirmRequest>(8);
            let ct2 = confirm_tokens_arc.clone();
            let confirm_bridge2 = tokio::spawn(async move {
                while let Some(req) = confirm_rx2.recv().await {
                    ct2.lock().await.insert(req.id, req.reply);
                }
            });

            let cont_system = {
                let mut s = turn_system.clone();
                if !s.is_empty() {
                    s.push_str("\n\n");
                }
                s.push_str(
                    "## 续写模式\n\
                     你正在补全裁判文书深度分析。从断点继续，禁止重写速览。\n\
                     必须补齐证据链、法律路径，并以【经验弹药】experience-ammo-v1 结尾。\n\
                     不要 knowledge_save；不要声称已入库或已导出 Word。\n",
                );
                s
            };
            let config2 = TurnConfig {
                model: model.clone(),
                system: Some(cont_system),
                max_tokens,
                max_tool_rounds: limits.max_tool_rounds,
                permissions: permissions.clone(),
            };

            let on_turn_event2 = make_handler(on_event.clone(), cancelled.clone());
            let result2 = hermes_turn::run_turn(
                provider.as_ref(),
                host.as_ref(),
                &tools,
                &history_for_turn,
                &config2,
                Some(confirm_tx2),
                on_turn_event2,
                cancel_rx2,
            )
            .await;
            confirm_bridge2.abort();

            match result2 {
                Ok(output) => {
                    let more = crate::case_analysis_gate::collect_assistant_text(
                        &output.new_messages,
                    );
                    if !more.is_empty() {
                        if !full_assistant.is_empty() {
                            full_assistant.push('\n');
                        }
                        full_assistant.push_str(&more);
                    }
                    last_hit_max_tokens = output.hit_max_tokens();
                    history_acc.extend(output.new_messages.clone());
                    tools_used.extend(output.new_messages.iter().flat_map(|m| {
                        m.content.iter().filter_map(|b| match b {
                            hermes_core::ContentBlock::ToolUse { name, .. } => Some(name.clone()),
                            _ => None,
                        })
                    }));
                    if let Some(s) = sessions_arc.lock().await.get_mut(&sid) {
                        for msg in &output.new_messages {
                            s.session.messages.push(msg.clone());
                            let _ = s.writer.append(&SessionEvent::Message(msg.clone()));
                        }
                        s.session.total_input_tokens += output.usage.input_tokens;
                        s.session.total_output_tokens += output.usage.output_tokens;
                    }
                }
                Err(e) => {
                    tracing::warn!(error=%e, "case-analysis auto-continue failed");
                    break;
                }
            }
        }

        if let Ok(db) = work_db.lock() {
            crate::commands::work::record_turn_agent_run(
                &db,
                &sid,
                &content,
                &full_assistant,
                &tools_used,
            );
        }

        // If still incomplete after auto-continues, leave a visible note (UI also shows 继续生成).
        if case_intent && !cancelled.load(std::sync::atomic::Ordering::SeqCst) {
            let gate = crate::case_analysis_gate::CaseReportGate::evaluate(&full_assistant);
            if !gate.is_report_complete() {
                let tip = format!(
                    "\n\n---\n**（系统）报告仍可能不完整**（缺少：{}）。\
请点击下方 **「继续生成」** 或发送「继续补全分析」。\n",
                    gate.missing_labels().join("、")
                );
                let _ = on_event.send(ChatStreamEvent::TextDelta { text: tip });
            }
        }

        confirm_bridge.abort();

        // Drain skill candidates from the whole turn (incl. continue).
        let drained: Vec<hermes_reflect::SkillCandidate> = {
            match propose_queue.lock() {
                Ok(mut q) => q.drain(..).collect(),
                Err(_) => Vec::new(),
            }
        };
        for c in drained {
            let _ = on_event.send(ChatStreamEvent::SkillCandidateProposed {
                name: c.name,
                description: c.description,
                body: c.body,
                triggers: c.triggers,
            });
        }

        cancel_tokens_arc.lock().await.remove(&sid);
        // Single Done for the whole stream (first turn + optional continue).
        let _ = on_event.send(ChatStreamEvent::Done);
    });

    Ok(())
}

#[tauri::command]
pub async fn cancel_stream(
    state: State<'_, AppState>,
    session_id: String,
) -> Result<(), GuiError> {
    if let Some(tx) = state.cancel_tokens.lock().await.remove(&session_id) {
        let _ = tx.send(());
    }
    Ok(())
}

/// Load an existing session file whose meta.id matches `session_id`.
fn hydrate_session_by_id(session_id: &str) -> Result<ActiveSession, String> {
    let sessions_dir = hermes_core::data_path("sessions");
    if !sessions_dir.exists() {
        return Err("尚无会话目录".into());
    }

    let entries = std::fs::read_dir(&sessions_dir).map_err(|e| e.to_string())?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("jsonl") {
            continue;
        }
        let session = match hermes_store::read_session(&path) {
            Ok(s) => s,
            Err(_) => continue,
        };
        if session.meta.id != session_id {
            continue;
        }
        let writer = SessionWriter::open_append(&path).map_err(|e| e.to_string())?;
        return Ok(ActiveSession {
            session,
            writer,
            path,
        });
    }
    Err(format!("未找到 id={session_id} 的会话文件"))
}

fn truncate_chars(text: &str, max_chars: usize) -> (String, bool) {
    let count = text.chars().count();
    if count <= max_chars {
        return (text.to_string(), false);
    }
    let truncated: String = text.chars().take(max_chars).collect();
    (truncated, true)
}

#[cfg(test)]
mod tests {
    use super::truncate_chars;

    #[test]
    fn truncate_chars_under_limit() {
        let (s, t) = truncate_chars("你好世界", 10);
        assert_eq!(s, "你好世界");
        assert!(!t);
    }

    #[test]
    fn truncate_chars_over_limit() {
        let (s, t) = truncate_chars("一二三四五六七八九十", 5);
        assert_eq!(s, "一二三四五");
        assert!(t);
        assert_eq!(s.chars().count(), 5);
    }
}

#[tauri::command]
pub async fn respond_confirm(
    state: State<'_, AppState>,
    id: String,
    action: String,
    tool_name: Option<String>,
    reason: Option<String>,
) -> Result<(), GuiError> {
    tracing::info!(
        %id,
        %action,
        tool = tool_name.as_deref().unwrap_or("-"),
        "respond_confirm"
    );
    let parsed = match action.to_lowercase().as_str() {
        "allow" | "y" => ConfirmAction::Allow,
        "alwaysallow" | "always_allow" => {
            if let Some(name) = &tool_name {
                state
                    .always_allowed_tools
                    .lock()
                    .await
                    .insert(name.clone());
            }
            ConfirmAction::AlwaysAllow
        }
        _ => ConfirmAction::Deny {
            reason: reason.filter(|s| !s.trim().is_empty()),
        },
    };
    if let Some(reply) = state.confirm_tokens.lock().await.remove(&id) {
        let _ = reply.send(parsed);
    }
    Ok(())
}


