//! Knowledge base tools: search, save, and relate knowledge entries.
//! E2: search prioritizes experience path cards (strategy/rule) for lawyer daily use.

use std::sync::{Arc, Mutex};

use hermes_core::{Result, ToolCallOutcome, ToolSpec};
use hermes_knowledge::models::{EntryType, KnowledgeEntry};
use hermes_knowledge::query;
use hermes_knowledge::relations;
use rusqlite::Connection;
use serde::Deserialize;

// --- knowledge_search ---

#[derive(Deserialize)]
struct SearchArgs {
    query: String,
    entry_type: Option<String>,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default = "default_limit")]
    limit: usize,
}

fn default_limit() -> usize {
    6
}

fn body_budget(entry_type: &str) -> usize {
    match entry_type {
        "playbook" => 2000,
        "strategy" => 1600,
        "evidence" => 1200,
        "rule" => 1200,
        "case" => 900,
        _ => 600,
    }
}

fn type_label_zh(entry_type: &str) -> &'static str {
    match entry_type {
        "playbook" => "案型经验包",
        "strategy" => "办案路径",
        "evidence" => "采信教训",
        "rule" => "可引用规则",
        "case" => "判例索引",
        "risk" => "风险",
        _ => "经验条目",
    }
}

pub fn search_spec() -> ToolSpec {
    ToolSpec {
        name: "knowledge_search".into(),
        description: "检索本地「办案经验库」（用户确认沉淀的要旨/规则/办案路径/采信教训）。\
            默认优先 playbook → strategy → evidence → rule → case。\
            仅作策略参考，非本案事实；须标注【经验库·非本案原文】+案号。\
            样本不足时禁止说「法院通常」。"
            .into(),
        input_schema: serde_json::json!({
            "type": "object",
            "properties": {
                "query": {"type": "string", "description": "案由/关键词，如 遗嘱继承、夫妻共同债务、举证、采信"},
                "entry_type": {"type": "string", "description": "可选: playbook|strategy|evidence|rule|case|…；默认不填=路径优先混合检索", "default": null},
                "tags": {"type": "array", "items": {"type": "string"}, "description": "标签过滤"},
                "limit": {"type": "integer", "description": "最多条数，默认 6", "default": 6}
            },
            "required": ["query"]
        }),
        requires_confirmation: false,
    }
}

pub async fn search_run(
    db: &Arc<Mutex<Connection>>,
    args: serde_json::Value,
) -> Result<ToolCallOutcome> {
    let a: SearchArgs = serde_json::from_value(args)
        .map_err(|e| hermes_core::Error::ToolHost(format!("knowledge_search: bad args: {e}")))?;

    let conn = db.lock().map_err(|e| {
        hermes_core::Error::ToolHost(format!("knowledge_search: db lock: {e}"))
    })?;

    let entry_type = a.entry_type.as_deref();

    if let Some(et) = entry_type {
        if EntryType::from_str(et).is_none() {
            let valid_types: Vec<&str> = EntryType::all().iter().map(|t| t.as_str()).collect();
            return Ok(ToolCallOutcome {
                content: format!(
                    "无效 entry_type: {}。可用: {}",
                    et,
                    valid_types.join(", ")
                ),
                is_error: true,
            });
        }
    }

    let limit = a.limit.clamp(1, 12);

    match query::search_experience(&conn, entry_type, &a.query, &a.tags, limit) {
        Ok(entries) if entries.is_empty() => Ok(ToolCallOutcome {
            content: format!(
                "经验库未命中：{}。可换案由/关键词，或先完成分析并「记入办案经验」沉淀弹药。",
                a.query
            ),
            is_error: false,
        }),
        Ok(entries) => {
            let mut out = String::from(
                "【经验库检索】用户本地办案经验（**非本案事实**）。\n\
                 引用必须标注「【经验库·非本案原文】」+ 案号/source_ref。\n\
                 **禁止**用下列内容填补本案未写明的事实。\n\n\
                 若用户在问「这类案怎么应对/怎么举证/证据是否采信」，请**仅根据命中内容**按结构作答（无则写「库内暂无」）：\n\
                 1. 应对路径要点（来自 strategy / playbook）\n\
                 2. 举证路线（证明目标与建议证据；**主结构**）\n\
                 3. 采信教训计数（来自 evidence；放在举证目标下，不孤立评判证据好坏）\n\
                 4. 可引用规则句（来自 rule）\n\
                 5. 尺度线索（样本级金额/结果；无则不编）\n\
                 6. 样本案号\n\
                 样本不足（n<3）时禁止说「法院通常/一定/一般判」。\n\n\
                 --- 命中 ---\n\n",
            );
            for (i, e) in entries.iter().enumerate() {
                let tags_str = if e.tags.is_empty() {
                    String::new()
                } else {
                    format!(" [{}]", e.tags.join(", "))
                };
                let source = if e.source_ref.is_empty() {
                    String::new()
                } else {
                    format!(" 案号/ref={}", e.source_ref)
                };
                let summary = e.summary.lines().next().unwrap_or("").trim();
                let budget = body_budget(&e.entry_type);
                let body: String = e.content.chars().take(budget).collect();
                let body = if e.content.chars().count() > budget {
                    format!("{body}…")
                } else {
                    body
                };
                let zh = type_label_zh(&e.entry_type);
                out.push_str(&format!(
                    "{}. 【{zh}·{}】{}{}{}\n   摘要: {}\n   正文:\n{}\n\n",
                    i + 1,
                    e.entry_type,
                    e.title,
                    source,
                    tags_str,
                    if summary.is_empty() { "（无）" } else { summary },
                    body
                ));
            }

            Ok(ToolCallOutcome {
                content: out.trim().to_string(),
                is_error: false,
            })
        }
        Err(e) => Ok(ToolCallOutcome {
            content: format!("经验库检索失败: {e}"),
            is_error: true,
        }),
    }
}

// --- knowledge_save ---

#[derive(Deserialize)]
struct SaveArgs {
    title: String,
    content: String,
    entry_type: String,
    summary: Option<String>,
    source_ref: Option<String>,
    #[serde(default)]
    tags: Vec<String>,
    metadata: Option<serde_json::Value>,
    relate_to: Option<String>,
    relation_type: Option<String>,
}

pub fn save_spec() -> ToolSpec {
    ToolSpec {
        name: "knowledge_save".into(),
        description: "Save a short knowledge card to the local knowledge base. \
            For full 裁判文书 analysis reports, do NOT use this tool — tell the user to click \
            「记入办案经验」 in the UI (preview + confirm). \
            Prefer short rule/strategy/risk cards when the user explicitly asks to save. \
            If source_ref is set, updates existing entry of same type+source_ref instead of duplicating."
            .into(),
        input_schema: serde_json::json!({
            "type": "object",
            "properties": {
                "title": {"type": "string", "description": "Title/summary of the knowledge entry"},
                "content": {"type": "string", "description": "Full content of the knowledge entry"},
                "entry_type": {"type": "string", "description": "Type: case, statute, interpretation, rule, strategy, risk, preference, pattern"},
                "summary": {"type": "string", "description": "One-sentence summary for quick preview"},
                "source_ref": {"type": "string", "description": "Source reference (case number, article number, etc.)"},
                "tags": {"type": "array", "items": {"type": "string"}, "description": "Search tags"},
                "metadata": {"type": "object", "description": "Type-specific metadata (JSON)"},
                "relate_to": {"type": "string", "description": "ID of an existing entry to link to"},
                "relation_type": {"type": "string", "description": "Type of relation: cites, derived_from, applies_to, conflicts_with"}
            },
            "required": ["title", "content", "entry_type"]
        }),
        requires_confirmation: true,
    }
}

pub async fn save_run(
    db: &Arc<Mutex<Connection>>,
    args: serde_json::Value,
) -> Result<ToolCallOutcome> {
    let a: SaveArgs = serde_json::from_value(args)
        .map_err(|e| hermes_core::Error::ToolHost(format!("knowledge_save: bad args: {e}")))?;

    let et = match EntryType::from_str(&a.entry_type) {
        Some(t) => t,
        None => {
            let valid_types: Vec<&str> = EntryType::all().iter().map(|t| t.as_str()).collect();
            return Ok(ToolCallOutcome {
                content: format!(
                    "Invalid entry_type: {}. Valid types: {}",
                    a.entry_type,
                    valid_types.join(", ")
                ),
                is_error: true,
            });
        }
    };

    if a.content.trim().is_empty() {
        return Ok(ToolCallOutcome {
            content: "knowledge_save: content must not be empty".into(),
            is_error: true,
        });
    }

    // Block long case-analysis dumps via tool (product: UI confirm path only)
    if a.content.chars().count() > 4000 && matches!(et, EntryType::Case) {
        return Ok(ToolCallOutcome {
            content: "长篇裁判文书分析请让用户点击界面「记入办案经验」预览确认，勿用 knowledge_save 整篇入库。"
                .into(),
            is_error: true,
        });
    }

    let conn = db.lock().map_err(|e| {
        hermes_core::Error::ToolHost(format!("knowledge_save: db lock: {e}"))
    })?;

    let source = a.source_ref.clone().unwrap_or_default();
    let mut entry = KnowledgeEntry::new(et, &a.title, &a.content);
    if let Some(s) = &a.summary {
        entry = entry.with_summary(s);
    }
    if !source.is_empty() {
        entry = entry.with_source(&source);
    }
    if !a.tags.is_empty() {
        entry = entry.with_tags(a.tags.clone());
    }
    if let Some(m) = a.metadata {
        entry.metadata = m;
    }

    // Upsert by type+source_ref when source set
    if !source.is_empty() {
        if let Ok(Some(existing)) = query::query_by_source(&conn, et.as_str(), &source) {
            entry.id = existing.id;
        }
    }

    let id = query::save_entry(&conn, &entry)
        .map_err(|e| hermes_core::Error::ToolHost(format!("knowledge_save: {e}")))?;

    if let (Some(to), Some(rel)) = (&a.relate_to, &a.relation_type) {
        let _ = relations::add_relation(&conn, &id, to, rel);
    }

    Ok(ToolCallOutcome {
        content: format!("已保存知识条目 id={id} type={}", et.as_str()),
        is_error: false,
    })
}

// --- knowledge_relate ---

#[derive(Deserialize)]
struct RelateArgs {
    source_id: String,
    target_id: String,
    relation_type: String,
}

pub fn relate_spec() -> ToolSpec {
    ToolSpec {
        name: "knowledge_relate".into(),
        description: "Create a relation between two knowledge entries.".into(),
        input_schema: serde_json::json!({
            "type": "object",
            "properties": {
                "source_id": {"type": "string"},
                "target_id": {"type": "string"},
                "relation_type": {"type": "string", "description": "cites, derived_from, applies_to, conflicts_with"}
            },
            "required": ["source_id", "target_id", "relation_type"]
        }),
        requires_confirmation: true,
    }
}

pub async fn relate_run(
    db: &Arc<Mutex<Connection>>,
    args: serde_json::Value,
) -> Result<ToolCallOutcome> {
    let a: RelateArgs = serde_json::from_value(args)
        .map_err(|e| hermes_core::Error::ToolHost(format!("knowledge_relate: bad args: {e}")))?;

    let conn = db.lock().map_err(|e| {
        hermes_core::Error::ToolHost(format!("knowledge_relate: db lock: {e}"))
    })?;

    relations::add_relation(&conn, &a.source_id, &a.target_id, &a.relation_type)
        .map_err(|e| hermes_core::Error::ToolHost(format!("knowledge_relate: {e}")))?;

    Ok(ToolCallOutcome {
        content: format!(
            "已关联 {} -[{}]-> {}",
            a.source_id, a.relation_type, a.target_id
        ),
        is_error: false,
    })
}
