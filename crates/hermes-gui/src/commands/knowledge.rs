//! Knowledge base GUI commands.
//!
//! Persist path (product contract): user confirms via UI → deterministic save.
//! Analysis turns must not auto-write (see case-analysis skill + system prompt).

use hermes_knowledge::models::{EntryType, KnowledgeEntry};
use hermes_knowledge::query;
use hermes_knowledge::relations;
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::error::GuiError;
use crate::state::AppState;

/// Hard cap so a lawyer (or a paste) cannot dump a full report into one card.
const MAX_COMMIT_CHARS: usize = 4000;
const MIN_COMMIT_CHARS: usize = 20;

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct KnowledgeItem {
    pub id: String,
    pub entry_type: String,
    pub title: String,
    pub summary: String,
    pub source_ref: String,
    pub tags: Vec<String>,
    pub created_at: String,
}

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct PersistResult {
    pub case_id: String,
    pub rule_id: String,
    pub case_number: String,
    /// true if an existing entry with same source_ref was updated
    pub updated_existing: bool,
    pub message: String,
}

#[derive(Debug, Serialize, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PersistDraft {
    pub entry_type: String,
    pub title: String,
    pub content: String,
    pub summary: String,
    pub source_ref: String,
    pub tags: Vec<String>,
    pub selected: bool,
    /// True if an active entry with same type+source_ref already exists (will update).
    #[serde(default)]
    pub already_exists: bool,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct PersistPreview {
    pub case_number: String,
    pub drafts: Vec<PersistDraft>,
    pub note: String,
}

#[tauri::command]
pub fn list_knowledge(state: State<'_, AppState>) -> Result<Vec<KnowledgeItem>, GuiError> {
    let db = state.knowledge_db.lock().map_err(|e| {
        GuiError::Internal(format!("knowledge db lock: {e}"))
    })?;

    let mut stmt = db
        .prepare(
            "SELECT id, entry_type, title, summary, source_ref, tags, created_at
             FROM kb_entries
             WHERE is_active = 1
             ORDER BY created_at DESC
             LIMIT 50",
        )
        .map_err(|e| GuiError::Internal(format!("query: {e}")))?;

    let rows = stmt
        .query_map([], |row| {
            let tags_str: String = row.get(5)?;
            Ok(KnowledgeItem {
                id: row.get(0)?,
                entry_type: row.get(1)?,
                title: row.get(2)?,
                summary: row.get(3)?,
                source_ref: row.get(4)?,
                tags: serde_json::from_str(&tags_str).unwrap_or_default(),
                created_at: row.get(6)?,
            })
        })
        .map_err(|e| GuiError::Internal(format!("query rows: {e}")))?;

    let mut items = Vec::new();
    for row in rows {
        items.push(row.map_err(|e| GuiError::Internal(format!("row: {e}")))?);
    }
    Ok(items)
}

#[tauri::command]
pub fn delete_knowledge(state: State<'_, AppState>, id: String) -> Result<bool, GuiError> {
    let db = state.knowledge_db.lock().map_err(|e| {
        GuiError::Internal(format!("knowledge db lock: {e}"))
    })?;

    let affected = db
        .execute("UPDATE kb_entries SET is_active = 0 WHERE id = ?1", [&id])
        .map_err(|e| GuiError::Internal(format!("delete: {e}")))?;

    Ok(affected > 0)
}

// —— E3 案型经验包（Playbook）——

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct PlaybookSuggestionDto {
    pub matter_key: String,
    pub display_name: String,
    pub n_samples: usize,
    pub sample_case_nos: Vec<String>,
    pub pattern_tags: Vec<String>,
    pub draft_title: String,
    pub draft_summary: String,
    pub draft_content: String,
    pub can_say_usual: bool,
    pub already_saved: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfirmPlaybookArgs {
    pub matter_key: String,
    pub draft_title: String,
    pub draft_summary: String,
    pub draft_content: String,
    pub sample_case_nos: Vec<String>,
    pub pattern_tags: Vec<String>,
}

/// Suggest case-type playbooks from ammo cards (no write).
#[tauri::command]
pub fn playbook_list_suggestions(
    state: State<'_, AppState>,
) -> Result<Vec<PlaybookSuggestionDto>, GuiError> {
    let db = state
        .knowledge_db
        .lock()
        .map_err(|e| GuiError::Internal(format!("knowledge db lock: {e}")))?;
    let list = hermes_knowledge::playbook::suggest_playbooks(&db)
        .map_err(|e| GuiError::Internal(e.to_string()))?;
    Ok(list
        .into_iter()
        .map(|s| PlaybookSuggestionDto {
            matter_key: s.matter_key,
            display_name: s.display_name,
            n_samples: s.n_samples,
            sample_case_nos: s.sample_case_nos,
            pattern_tags: s.pattern_tags,
            draft_title: s.draft_title,
            draft_summary: s.draft_summary,
            draft_content: s.draft_content,
            can_say_usual: s.can_say_usual,
            already_saved: s.already_saved,
        })
        .collect())
}

/// User-confirmed save/update of a playbook (never auto).
#[tauri::command]
pub fn playbook_confirm(
    state: State<'_, AppState>,
    args: ConfirmPlaybookArgs,
) -> Result<String, GuiError> {
    if args.matter_key.trim().is_empty() || args.draft_content.trim().chars().count() < 40 {
        return Err(GuiError::Internal("案型或正文过短，无法确认经验包。".into()));
    }
    let db = state
        .knowledge_db
        .lock()
        .map_err(|e| GuiError::Internal(format!("knowledge db lock: {e}")))?;
    hermes_knowledge::playbook::confirm_playbook(
        &db,
        args.matter_key.trim(),
        &args.draft_title,
        &args.draft_summary,
        &args.draft_content,
        &args.sample_case_nos,
        &args.pattern_tags,
    )
    .map_err(|e| GuiError::Internal(e.to_string()))
}

#[tauri::command]
pub fn playbook_list_saved(state: State<'_, AppState>) -> Result<Vec<KnowledgeItem>, GuiError> {
    let db = state
        .knowledge_db
        .lock()
        .map_err(|e| GuiError::Internal(format!("knowledge db lock: {e}")))?;
    let list = hermes_knowledge::playbook::list_playbooks(&db, 30)
        .map_err(|e| GuiError::Internal(e.to_string()))?;
    Ok(list
        .into_iter()
        .map(|e| KnowledgeItem {
            id: e.id,
            entry_type: e.entry_type,
            title: e.title,
            summary: e.summary,
            source_ref: e.source_ref,
            tags: e.tags,
            created_at: e.created_at,
        })
        .collect())
}

/// Judgment reports with ammo → experience cards.
/// Other daily work → short reusable cards (`work_persist`).
fn build_persist_drafts(md: &str) -> Result<(String, Vec<PersistDraft>), GuiError> {
    let md = md.trim();
    if crate::commands::work_persist::should_use_ammo_path(md) {
        let ammo = crate::commands::experience_ammo::parse_report(md)?;
        return Ok(drafts_from_ammo(ammo));
    }
    crate::commands::work_persist::drafts_from_work(md)
}

/// On-demand cards from ammo content (not fixed 3).
///
/// - **case**: at most 1 (if holding present — always after parse gate)
/// - **rule**: one card per `rules[]` item; `source_ref` = `{案号}#rule-{n}`
/// - **strategy (办案路径)**: 1 if pathway or proof_plan non-empty
/// - **evidence (E4 采信教训)**: 0～1 if evidence_events non-empty; does **not** replace proof_plan
/// - Empty optional blocks → no extra cards
fn drafts_from_ammo(a: crate::commands::experience_ammo::ExperienceAmmo) -> (String, Vec<PersistDraft>) {
    let case_number = a.case_no.clone();
    let cause = a.cause.clone();
    let mut tags_common = vec![
        "办案可复用".into(),
        "用户确认".into(),
        "经验弹药".into(),
        cause.clone(),
    ];
    tags_common.extend(a.pattern_tags.iter().cloned());

    let mut drafts: Vec<PersistDraft> = Vec::new();

    // —— case：一案最多一张 ——
    if !a.holding.trim().is_empty() {
        let facts = a
            .key_facts
            .iter()
            .map(|f| format!("· {f}"))
            .collect::<Vec<_>>()
            .join("\n");
        let pathway_brief = if a.pathway.is_empty() {
            "（见规则/举证卡）".into()
        } else {
            a.pathway
                .iter()
                .take(3)
                .enumerate()
                .map(|(i, s)| format!("{}. {s}", i + 1))
                .collect::<Vec<_>>()
                .join("\n")
        };
        let scale_block = if a.scale_notes.trim().is_empty() {
            String::new()
        } else {
            format!(
                "\n\n【尺度线索】（样本级·非全国统计）\n{}\n",
                a.scale_notes.trim()
            )
        };
        let mut tags = tags_common.clone();
        tags.insert(0, "判例".into());
        let outcome = if a.outcome.is_empty() {
            "见要旨".into()
        } else {
            a.outcome.clone()
        };
        drafts.push(PersistDraft {
            entry_type: "case".into(),
            title: format!("【{}】{} · {}", cause, outcome, case_number),
            content: format!(
                "【裁判要旨】\n{}\n\n\
                 【索引】\n\
                 案号：{}\n\
                 案由：{}\n\
                 案型：{}\n\
                 法院：{}\n\
                 审级：{}\n\
                 结果：{}\n\
                 模式标签：{}\n\n\
                 【关键事实（本案可对照）】\n{}\n\n\
                 【应对路径摘要】\n{}{scale_block}\n\
                 【办案提示】\n\
                 多规则见独立规则卡；完整路径见办案路径卡；采信教训见 evidence 卡。经验库非新案事实源。",
                a.holding,
                a.case_no,
                a.cause,
                a.matter_type,
                a.court,
                a.instance,
                a.outcome,
                a.pattern_tags.join("；"),
                facts,
                pathway_brief
            ),
            summary: a.holding.chars().take(120).collect(),
            source_ref: case_number.clone(),
            tags,
            selected: true,
            already_exists: false,
        });
    }

    // —— rule：按条拆卡 ——
    let n_rules = a.rules.len();
    for (i, rule_text) in a.rules.iter().enumerate() {
        let n = i + 1;
        let title = if n_rules <= 1 {
            format!("【{}】可引用规则 · {}", cause, case_number)
        } else {
            format!("【{}】可引用规则 ({n}/{n_rules}) · {}", cause, case_number)
        };
        let mut tags = tags_common.clone();
        tags.insert(0, "裁判规则".into());
        tags.push(format!("rule-{n}"));
        drafts.push(PersistDraft {
            entry_type: "rule".into(),
            title,
            content: format!(
                "来源案号：{}\n案由：{}\n规则序号：{n}/{n_rules}\n\n\
                 【可引用规则】（写代理词时可改写；须仍对应本案说理）\n{}\n\n\
                 【对应要旨】\n{}",
                a.case_no, a.cause, rule_text, a.holding
            ),
            summary: rule_text.chars().take(100).collect(),
            // Dedup key per rule so multi-rule cases update independently
            source_ref: format!("{case_number}#rule-{n}"),
            tags,
            selected: true,
            already_exists: false,
        });
    }

    // —— 办案路径：有 pathway 或 proof_plan 才建一张 ——
    let has_path = !a.pathway.is_empty() || !a.proof_plan.is_empty();
    if has_path {
        let pathway = a
            .pathway
            .iter()
            .enumerate()
            .map(|(i, s)| format!("{}. {s}", i + 1))
            .collect::<Vec<_>>()
            .join("\n");
        let mut proof_s = String::new();
        for (i, p) in a.proof_plan.iter().enumerate() {
            proof_s.push_str(&format!("#### 目标{}：{}\n{}\n\n", i + 1, p.goal, p.body));
        }
        let opp = if a.opposition.is_empty() {
            String::new()
        } else {
            format!(
                "\n【对方攻防】\n{}\n",
                a.opposition
                    .iter()
                    .map(|x| format!("· {x}"))
                    .collect::<Vec<_>>()
                    .join("\n")
            )
        };
        let proc = if a.procedure.is_empty() {
            String::new()
        } else {
            format!(
                "\n【程序要点】\n{}\n",
                a.procedure
                    .iter()
                    .map(|x| format!("· {x}"))
                    .collect::<Vec<_>>()
                    .join("\n")
            )
        };
        let acts = if a.strategy_actions.is_empty() {
            String::new()
        } else {
            format!(
                "\n【策略动作】\n{}",
                a.strategy_actions
                    .iter()
                    .map(|x| format!("· {x}"))
                    .collect::<Vec<_>>()
                    .join("\n")
            )
        };
        let pathway_block = if a.pathway.is_empty() {
            "（本案以举证路线为主）\n".into()
        } else {
            format!("{pathway}\n\n")
        };
        let proof_block = if a.proof_plan.is_empty() {
            String::new()
        } else {
            format!("【举证路线】（按证明目标；对应本案证据链）\n{proof_s}")
        };
        let pathway_summary = a
            .pathway
            .first()
            .cloned()
            .or_else(|| a.proof_plan.first().map(|p| format!("举证：{}", p.goal)))
            .unwrap_or_else(|| "办案路径".into());

        let mut tags = tags_common.clone();
        tags.insert(0, "策略".into());
        tags.push("办案路径".into());

        drafts.push(PersistDraft {
            entry_type: "strategy".into(),
            title: format!("【{}】办案路径 · {}", cause, case_number),
            content: format!(
                "来源案号：{cn}\n案型：{mt}\n\n\
                 【应对路径】（从本案提炼；非通识手册）\n{pathway_block}\
                 {proof_block}{opp}{proc}{acts}\n\n\
                 （引用须标注【经验库·非本案原文】+案号。禁止用本卡填补新案未举证事实。\
                 采信计数见「采信教训」卡，不替代本卡举证路线。）",
                cn = a.case_no,
                mt = a.matter_type,
            ),
            summary: pathway_summary.chars().take(100).collect(),
            source_ref: format!("{case_number}#pathway"),
            tags,
            selected: true,
            already_exists: false,
        });
    }

    // —— E4 采信教训：有结构化事件才建一张（不替代 proof_plan）——
    if !a.evidence_events.is_empty() {
        let mut lines = String::from("【采信教训事件】（路径内可计数；样本不足禁止「通常」）\n");
        for (i, ev) in a.evidence_events.iter().enumerate() {
            let adm = match ev.admitted.as_str() {
                "admitted" => "采信",
                "rejected" => "未采信",
                "partial" => "部分采信",
                _ => "结果未明",
            };
            lines.push_str(&format!(
                "{}. 类型：{} 结果：{} 标签：{} 说明：{}\n",
                i + 1,
                ev.evidence_type,
                adm,
                if ev.reason_tag.is_empty() {
                    "（无）"
                } else {
                    &ev.reason_tag
                },
                ev.note
            ));
        }
        let summary = a
            .evidence_events
            .first()
            .map(|e| format!("{}·{}", e.evidence_type, e.admitted))
            .unwrap_or_else(|| "采信教训".into());
        let mut tags = tags_common.clone();
        tags.insert(0, "采信教训".into());
        tags.push("evidence".into());
        drafts.push(PersistDraft {
            entry_type: "evidence".into(),
            title: format!(
                "【{}】采信教训（{}条）· {}",
                cause,
                a.evidence_events.len(),
                case_number
            ),
            content: format!(
                "来源案号：{}\n案由：{}\n\n\
                 {lines}\n\
                 【纪律】\n\
                 - 服务「举证路线」内的采信教训计数，**不替代**证明目标清单；\n\
                 - 标注【经验库·非本案原文】+案号；\n\
                 - 单案/少样本时禁止说「法院通常采信××」。\n",
                a.case_no, a.cause
            ),
            summary: summary.chars().take(100).collect(),
            source_ref: format!("{case_number}#evidence"),
            tags,
            selected: true,
            already_exists: false,
        });
    }

    (case_number, drafts)
}

/// Preview drafts for user checkboxes before writing.
#[tauri::command]
pub fn preview_case_persist(
    state: State<'_, AppState>,
    markdown: String,
) -> Result<PersistPreview, GuiError> {
    let (case_number, mut drafts) = build_persist_drafts(markdown.trim())?;
    // Annotate which cards already exist (same type + source_ref) → will update.
    if let Ok(db) = state.knowledge_db.lock() {
        for d in &mut drafts {
            if let Ok(Some(_)) = query::query_by_source(&db, &d.entry_type, &d.source_ref) {
                d.already_exists = true;
            }
        }
    }
    let n_exist = drafts.iter().filter(|d| d.already_exists).count();
    let n_rules = drafts.iter().filter(|d| d.entry_type == "rule").count();
    let n_path = drafts.iter().filter(|d| d.entry_type == "strategy").count();
    let n_evid = drafts.iter().filter(|d| d.entry_type == "evidence").count();
    let mut parts = vec![format!("共 {} 张", drafts.len())];
    if n_rules > 0 {
        parts.push(format!("规则 {n_rules}"));
    }
    if n_path > 0 {
        parts.push(format!("路径 {n_path}"));
    }
    if n_evid > 0 {
        parts.push(format!("采信教训 {n_evid}"));
    }
    let note = if n_exist > 0 {
        format!(
            "{}。其中 {n_exist} 张库中已有（确认后更新）。取消勾选则不写入。",
            parts.join(" · ")
        )
    } else {
        format!(
            "{}。请确认摘要无误后写入；取消勾选不需要的卡。",
            parts.join(" · ")
        )
    };
    Ok(PersistPreview {
        case_number,
        drafts,
        note,
    })
}

/// Commit user-selected (and possibly edited) short cards.
/// Full analysis reports are work product, not reusable knowledge — rejected here.
#[tauri::command]
pub fn commit_case_persist(
    state: State<'_, AppState>,
    drafts: Vec<PersistDraft>,
) -> Result<PersistResult, GuiError> {
    let db = state
        .knowledge_db
        .lock()
        .map_err(|e| GuiError::Internal(format!("knowledge db lock: {e}")))?;
    write_selected_drafts(&db, drafts)
}

/// One-shot persist used to skip the preview. Lawyer must confirm short cards in UI.
#[tauri::command]
pub fn persist_case_analysis(
    _state: State<'_, AppState>,
    _markdown: String,
) -> Result<PersistResult, GuiError> {
    Err(GuiError::Internal(
        "请在对话文末点「记入办案经验」，勾选短卡片后再写入。".into(),
    ))
}

fn write_selected_drafts(
    db: &rusqlite::Connection,
    drafts: Vec<PersistDraft>,
) -> Result<PersistResult, GuiError> {
    let selected: Vec<_> = drafts.into_iter().filter(|d| d.selected).collect();
    if selected.is_empty() {
        return Err(GuiError::Internal("请至少勾选一条再保存。".into()));
    }

    let mut any_updated = false;
    let mut n_updated = 0usize;
    let mut n_inserted = 0usize;
    let mut case_id = String::new();
    let mut rule_ids: Vec<String> = Vec::new();
    let mut evidence_ids: Vec<String> = Vec::new();
    let mut case_number = String::new();
    let mut strategy_id = String::new();

    for d in &selected {
        if d.source_ref.trim().is_empty() {
            return Err(GuiError::Internal("来源（source_ref）不能为空。".into()));
        }
        let content = d.content.trim();
        if content.contains("完整分析见会话") {
            return Err(GuiError::Internal(
                "含「完整分析见会话」，不能入库。请改成可复用要点后再保存。".into(),
            ));
        }
        let n_chars = content.chars().count();
        if n_chars < MIN_COMMIT_CHARS {
            return Err(GuiError::Internal(format!(
                "「{}」正文过短，请检查。",
                d.title
            )));
        }
        if n_chars > MAX_COMMIT_CHARS {
            return Err(GuiError::Internal(format!(
                "「{}」超过短卡上限（{MAX_COMMIT_CHARS} 字），请删成可复用要点后再写入。",
                d.title
            )));
        }
        let et = EntryType::from_str(&d.entry_type).ok_or_else(|| {
            GuiError::Internal(format!("无效类型: {}", d.entry_type))
        })?;
        case_number = d
            .source_ref
            .split('#')
            .next()
            .unwrap_or(&d.source_ref)
            .to_string();
        let mut this_updated = false;
        let id = upsert_by_source(
            db,
            et,
            &d.source_ref,
            &d.title,
            content,
            &d.summary,
            d.tags.clone(),
            &mut this_updated,
        )?;
        if this_updated {
            any_updated = true;
            n_updated += 1;
        } else {
            n_inserted += 1;
        }
        match d.entry_type.as_str() {
            "case" => case_id = id,
            "rule" => rule_ids.push(id),
            "strategy" => strategy_id = id,
            "evidence" => evidence_ids.push(id),
            _ => {}
        }
    }

    if !case_id.is_empty() {
        for rule_id in &rule_ids {
            if let Err(e) = relations::add_relation(db, rule_id, &case_id, "derived_from") {
                tracing::warn!(error = %e, "relate rule→case failed");
            }
        }
        if !strategy_id.is_empty() {
            if let Err(e) = relations::add_relation(db, &strategy_id, &case_id, "applies_to") {
                tracing::warn!(error = %e, "relate strategy→case failed");
            }
        }
        for eid in &evidence_ids {
            if let Err(e) = relations::add_relation(db, eid, &case_id, "derived_from") {
                tracing::warn!(error = %e, "relate evidence→case failed");
            }
        }
    }

    let saved = n_updated + n_inserted;
    let src_label = if case_number.contains("work-") || case_number.starts_with('《') {
        format!("来源 {case_number}")
    } else {
        format!("案号 {case_number}")
    };
    let message = match (n_inserted, n_updated) {
        (0, u) if u > 0 => format!("已更新办案经验 {u} 条（{src_label}，未重复插入）。"),
        (i, 0) if i > 0 => format!("已写入办案经验 {i} 条（{src_label}）。"),
        (i, u) => format!("已沉淀办案经验 {saved} 条（新增 {i}、更新 {u}；{src_label}）。"),
    };

    Ok(PersistResult {
        case_id,
        rule_id: rule_ids.first().cloned().unwrap_or_default(),
        case_number,
        updated_existing: any_updated,
        message,
    })
}

fn upsert_by_source(
    db: &rusqlite::Connection,
    et: EntryType,
    source_ref: &str,
    title: &str,
    content: &str,
    summary: &str,
    tags: Vec<String>,
    updated_flag: &mut bool,
) -> Result<String, GuiError> {
    if let Ok(Some(existing)) = query::query_by_source(db, et.as_str(), source_ref) {
        *updated_flag = true;
        let mut entry = KnowledgeEntry::new(et, title, content);
        entry.id = existing.id.clone();
        entry = entry
            .with_summary(summary)
            .with_source(source_ref)
            .with_tags(tags);
        query::save_entry(db, &entry).map_err(|e| GuiError::Internal(e.to_string()))?;
        Ok(existing.id)
    } else {
        let entry = KnowledgeEntry::new(et, title, content)
            .with_summary(summary)
            .with_source(source_ref)
            .with_tags(tags);
        let id = query::save_entry(db, &entry).map_err(|e| GuiError::Internal(e.to_string()))?;
        Ok(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::experience_ammo::tests::sample_report_with_ammo;

    #[test]
    fn lawyer_path_cards_from_ammo_block() {
        let (cn, drafts) = build_persist_drafts(&sample_report_with_ammo()).expect("drafts");
        assert_eq!(cn, "（2024）京01民终1234号");
        // on-demand: 1 case + 2 rules + 1 pathway + 1 evidence (E4) = 5
        assert_eq!(
            drafts.len(),
            5,
            "expected 1 case + 2 rules + 1 path + 1 evidence, got {:?}",
            drafts
                .iter()
                .map(|d| d.entry_type.as_str())
                .collect::<Vec<_>>()
        );

        let case = drafts.iter().find(|d| d.entry_type == "case").unwrap();
        assert!(case.content.contains("【裁判要旨】"));
        assert!(case.content.contains("【尺度线索】"));
        assert!(!case.summary.contains("就「"));
        assert_eq!(case.source_ref, "（2024）京01民终1234号");

        let rules: Vec<_> = drafts.iter().filter(|d| d.entry_type == "rule").collect();
        assert_eq!(rules.len(), 2);
        assert!(rules[0].source_ref.ends_with("#rule-1"));
        assert!(rules[1].source_ref.ends_with("#rule-2"));
        assert!(rules[0].content.contains("第六百六十七条") || rules[0].title.contains("规则"));
        assert!(rules.iter().all(|r| r.selected));

        let st = drafts.iter().find(|d| d.entry_type == "strategy").unwrap();
        assert!(st.content.contains("【应对路径】"));
        assert!(st.content.contains("【举证路线】"));
        assert!(st.source_ref.ends_with("#pathway"));

        let ev = drafts.iter().find(|d| d.entry_type == "evidence").unwrap();
        assert!(ev.content.contains("【采信教训事件】"));
        assert!(ev.content.contains("转账记录"));
        assert!(ev.source_ref.ends_with("#evidence"));
    }

    #[test]
    fn persist_rejects_report_without_ammo() {
        let md = format!(
            "争议焦点：是否违约\n证据链分析：原告举证\n法律路径：适用民法典\n{}",
            "详".repeat(900)
        );
        let err = build_persist_drafts(&md).unwrap_err().to_string();
        assert!(
            err.contains("经验弹药") || err.contains("弹药"),
            "{err}"
        );
    }

    fn temp_kb() -> (std::path::PathBuf, rusqlite::Connection) {
        let dir = std::env::temp_dir().join(format!(
            "lebi-kb-test-{}",
            uuid::Uuid::new_v4().simple()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("knowledge.db");
        let conn = hermes_knowledge::db::init_db(&path).unwrap();
        (dir, conn)
    }

    fn stub_draft(content: &str, selected: bool) -> PersistDraft {
        PersistDraft {
            entry_type: "rule".into(),
            title: "测试短卡".into(),
            content: content.into(),
            summary: "摘要".into(),
            source_ref: "测试来源#rule-1".into(),
            tags: vec!["测试".into()],
            selected,
            already_exists: false,
        }
    }

    #[test]
    fn commit_writes_short_cards_and_updates_same_source() {
        let (dir, conn) = temp_kb();
        let (_cn, drafts) = build_persist_drafts(&sample_report_with_ammo()).expect("drafts");
        assert_eq!(drafts.len(), 5);
        let r = write_selected_drafts(&conn, drafts.clone()).unwrap();
        assert!(
            r.message.contains("办案经验") && r.message.contains("5"),
            "{}",
            r.message
        );
        assert!(!r.updated_existing);
        let n: i32 = conn
            .query_row(
                "SELECT COUNT(*) FROM kb_entries WHERE is_active = 1",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(n, 5);

        let r2 = write_selected_drafts(&conn, drafts).unwrap();
        assert!(r2.updated_existing);
        assert!(r2.message.contains("更新"), "{}", r2.message);
        let n2: i32 = conn
            .query_row(
                "SELECT COUNT(*) FROM kb_entries WHERE is_active = 1",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(n2, 5);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn commit_skips_unselected_and_rejects_dump() {
        let (dir, conn) = temp_kb();
        let empty = write_selected_drafts(&conn, vec![stub_draft("可复用要点写在这里。", false)]);
        assert!(empty.unwrap_err().to_string().contains("至少勾选"));

        let dump = stub_draft("完整分析见会话。请看上文长报告。", true);
        let err = write_selected_drafts(&conn, vec![dump])
            .unwrap_err()
            .to_string();
        assert!(err.contains("完整分析见会话"), "{err}");

        let long = stub_draft(&"甲".repeat(MAX_COMMIT_CHARS + 1), true);
        let err = write_selected_drafts(&conn, vec![long])
            .unwrap_err()
            .to_string();
        assert!(err.contains("短卡") || err.contains("过"), "{err}");
        let _ = std::fs::remove_dir_all(dir);
    }
}
