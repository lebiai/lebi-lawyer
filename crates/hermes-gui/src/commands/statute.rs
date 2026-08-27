//! GUI commands for 法规库 (read-only national corpus). Separate from knowledge_*.

use hermes_law_corpus::SearchOpts;
use serde::Serialize;
use tauri::State;

use crate::error::GuiError;
use crate::state::AppState;

fn corpus<'a>(
    state: &'a State<'_, AppState>,
) -> Result<&'a std::sync::Arc<hermes_law_corpus::LawCorpus>, GuiError> {
    state.law_corpus.as_ref().ok_or_else(|| {
        GuiError::NotFound(
            "法规库未加载。请确认安装包含语料，或开发环境已运行 python3 scripts/build-law-corpus.py"
                .into(),
        )
    })
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct StatuteStatus {
    pub available: bool,
    pub pack_version: String,
    pub name: String,
    pub law_count: u64,
    pub article_count: u64,
    pub built_at: String,
    pub message: String,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct StatuteHitDto {
    pub article_id: String,
    pub law_id: String,
    pub law_title: String,
    pub category: String,
    pub article_label: String,
    pub snippet: String,
    pub char_count: i64,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct StatuteLawDto {
    pub law_id: String,
    pub title: String,
    pub category: String,
    pub doc_number: String,
    pub promulgate_date: String,
    pub article_count: i64,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct StatuteArticleBriefDto {
    pub article_id: String,
    pub law_id: String,
    pub article_label: String,
    pub seq: i64,
    pub char_count: i64,
    pub preview: String,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct StatuteArticleDto {
    pub article_id: String,
    pub law_id: String,
    pub law_title: String,
    pub category: String,
    pub article_label: String,
    pub content: String,
    pub doc_number: String,
    pub promulgate_date: String,
    pub seq: i64,
    pub cites: Vec<StatuteRelatedDto>,
    /// Ready-to-paste citation line for lawyers.
    pub cite_line: String,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct StatuteRelatedDto {
    pub law_id: String,
    pub title: String,
    pub category: String,
}

fn category_zh(c: &str) -> &'static str {
    match c {
        "law" => "法律",
        "interpretation" => "司法解释",
        "regulation" => "监管法规",
        _ => "规范",
    }
}

fn cite_line(law_title: &str, article_label: &str, content: &str) -> String {
    let preview: String = content.chars().take(80).collect();
    let ellipsis = if content.chars().count() > 80 { "…" } else { "" };
    format!(
        "【法规库】《{law_title}》{article_label}：{preview}{ellipsis}"
    )
}

#[tauri::command]
pub fn statute_status(state: State<'_, AppState>) -> Result<StatuteStatus, GuiError> {
    match state.law_corpus.as_ref() {
        None => Ok(StatuteStatus {
            available: false,
            pack_version: String::new(),
            name: "法规库".into(),
            law_count: 0,
            article_count: 0,
            built_at: String::new(),
            message: "法规库未加载".into(),
        }),
        Some(c) => {
            let m = c.meta().map_err(|e| GuiError::Internal(e.to_string()))?;
            Ok(StatuteStatus {
                available: true,
                pack_version: m.pack_version,
                name: m.name,
                law_count: m.law_count,
                article_count: m.article_count,
                built_at: m.built_at,
                message: format!(
                    "预装只读 · {} 部规范 · {} 条",
                    m.law_count, m.article_count
                ),
            })
        }
    }
}

#[tauri::command]
pub fn statute_ui_search(
    state: State<'_, AppState>,
    query: String,
    category: Option<String>,
    limit: Option<usize>,
) -> Result<Vec<StatuteHitDto>, GuiError> {
    let c = corpus(&state)?;
    let opts = SearchOpts {
        query,
        category,
        limit: limit.unwrap_or(20).clamp(1, 50),
    };
    let hits = c
        .search(&opts)
        .map_err(|e| GuiError::Internal(e.to_string()))?;
    Ok(hits
        .into_iter()
        .map(|h| StatuteHitDto {
            article_id: h.article_id,
            law_id: h.law_id,
            law_title: h.law_title,
            category: h.category,
            article_label: h.article_label,
            snippet: h.snippet,
            char_count: h.char_count,
        })
        .collect())
}

#[tauri::command]
pub fn statute_ui_get(
    state: State<'_, AppState>,
    article_id: Option<String>,
    law_title: Option<String>,
    article_label: Option<String>,
) -> Result<StatuteArticleDto, GuiError> {
    let c = corpus(&state)?;
    let detail = if let Some(id) = article_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        c.get_article_by_id(id)
    } else if let (Some(t), Some(l)) = (
        law_title
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty()),
        article_label
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty()),
    ) {
        c.get_article_by_ref(t, l)
    } else {
        return Err(GuiError::Internal(
            "请提供 articleId，或 lawTitle + articleLabel".into(),
        ));
    }
    .map_err(|e| GuiError::NotFound(e.to_string()))?;

    let cite = cite_line(&detail.law_title, &detail.article_label, &detail.content);
    Ok(StatuteArticleDto {
        article_id: detail.article_id,
        law_id: detail.law_id,
        law_title: detail.law_title,
        category: detail.category,
        article_label: detail.article_label,
        content: detail.content,
        doc_number: detail.doc_number,
        promulgate_date: detail.promulgate_date,
        seq: detail.seq,
        cites: detail
            .cites
            .into_iter()
            .map(|r| StatuteRelatedDto {
                law_id: r.law_id,
                title: r.title,
                category: r.category,
            })
            .collect(),
        cite_line: cite,
    })
}

#[tauri::command]
pub fn statute_ui_list_laws(
    state: State<'_, AppState>,
    category: Option<String>,
    title_query: Option<String>,
    limit: Option<usize>,
) -> Result<Vec<StatuteLawDto>, GuiError> {
    let c = corpus(&state)?;
    let laws = c
        .list_laws(
            category.as_deref(),
            title_query.as_deref(),
            limit.unwrap_or(40).clamp(1, 100),
        )
        .map_err(|e| GuiError::Internal(e.to_string()))?;
    Ok(laws
        .into_iter()
        .map(|l| StatuteLawDto {
            law_id: l.law_id,
            title: l.title,
            category: l.category,
            doc_number: l.doc_number,
            promulgate_date: l.promulgate_date,
            article_count: l.article_count,
        })
        .collect())
}

#[tauri::command]
pub fn statute_ui_list_articles(
    state: State<'_, AppState>,
    law_id: String,
    limit: Option<usize>,
    offset: Option<usize>,
) -> Result<Vec<StatuteArticleBriefDto>, GuiError> {
    let c = corpus(&state)?;
    let rows = c
        .list_articles(
            &law_id,
            limit.unwrap_or(200).clamp(1, 500),
            offset.unwrap_or(0),
        )
        .map_err(|e| GuiError::Internal(e.to_string()))?;
    Ok(rows
        .into_iter()
        .map(|a| StatuteArticleBriefDto {
            article_id: a.article_id,
            law_id: a.law_id,
            article_label: a.article_label,
            seq: a.seq,
            char_count: a.char_count,
            preview: a.preview,
        })
        .collect())
}

#[tauri::command]
pub fn statute_ui_get_law(
    state: State<'_, AppState>,
    law_id: String,
) -> Result<StatuteLawDto, GuiError> {
    let c = corpus(&state)?;
    let l = c
        .get_law(&law_id)
        .map_err(|e| GuiError::NotFound(e.to_string()))?;
    Ok(StatuteLawDto {
        law_id: l.law_id,
        title: l.title,
        category: l.category,
        doc_number: l.doc_number,
        promulgate_date: l.promulgate_date,
        article_count: l.article_count,
    })
}

/// Build a short lawyer-facing label for category (used by UI if needed).
#[allow(dead_code)]
pub fn category_label_zh(c: &str) -> &'static str {
    category_zh(c)
}
