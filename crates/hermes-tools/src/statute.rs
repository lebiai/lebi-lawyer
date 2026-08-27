//! 法规库 tools: statute_search / statute_get (read-only national corpus).
//! Distinct from knowledge_* (user case KB).

use std::sync::Arc;

use hermes_core::{Result, ToolCallOutcome, ToolSpec};
use hermes_law_corpus::{LawCorpus, SearchOpts};
use serde::Deserialize;

fn default_limit() -> usize {
    8
}

// --- statute_search ---

#[derive(Deserialize)]
struct SearchArgs {
    query: String,
    /// law | interpretation | regulation
    category: Option<String>,
    #[serde(default = "default_limit")]
    limit: usize,
}

pub fn search_spec() -> ToolSpec {
    ToolSpec {
        name: "statute_search".into(),
        description: "检索预装「法规库」（法律/司法解释/监管法规全文条索引）。\
            返回命中列表（法名、条号、摘要、article_id）。\
            引用条文前须再调 statute_get 取该条完整正文；禁止凭记忆编造条号。\
            与 knowledge_search（用户办案知识库）不同。"
            .into(),
        input_schema: serde_json::json!({
            "type": "object",
            "properties": {
                "query": {
                    "type": "string",
                    "description": "关键词，如「违约责任」「公司法 第一条」「劳动合同 解除」"
                },
                "category": {
                    "type": "string",
                    "description": "可选过滤: law | interpretation | regulation"
                },
                "limit": {
                    "type": "integer",
                    "description": "最多条数，默认 8，上限 20",
                    "default": 8
                }
            },
            "required": ["query"]
        }),
        requires_confirmation: false,
    }
}

pub async fn search_run(corpus: &Arc<LawCorpus>, args: serde_json::Value) -> Result<ToolCallOutcome> {
    let a: SearchArgs = serde_json::from_value(args)
        .map_err(|e| hermes_core::Error::ToolHost(format!("statute_search: bad args: {e}")))?;

    if a.query.trim().is_empty() {
        return Ok(ToolCallOutcome {
            content: "statute_search: query 不能为空".into(),
            is_error: true,
        });
    }

    if let Some(ref cat) = a.category {
        let ok = matches!(cat.as_str(), "law" | "interpretation" | "regulation");
        if !ok {
            return Ok(ToolCallOutcome {
                content: format!(
                    "无效 category: {cat}。可用: law, interpretation, regulation"
                ),
                is_error: true,
            });
        }
    }

    let limit = a.limit.clamp(1, 20);
    let opts = SearchOpts {
        query: a.query.clone(),
        category: a.category.clone(),
        limit,
    };

    match corpus.search(&opts) {
        Ok(hits) if hits.is_empty() => Ok(ToolCallOutcome {
            content: format!(
                "法规库未命中：{}。可换关键词、法名+条号，或放宽 category。",
                a.query
            ),
            is_error: false,
        }),
        Ok(hits) => {
            let mut out = String::from(
                "【法规库检索】以下为预装国家规范语料命中（非用户知识库）。\
                 引用前请用 statute_get(article_id=…) 取完整条文。\n\n",
            );
            for (i, h) in hits.iter().enumerate() {
                let cat_zh = category_zh(&h.category);
                let snip = h.snippet.replace('\n', " ");
                let snip: String = snip.chars().take(120).collect();
                out.push_str(&format!(
                    "{}. [{}] 《{}》 {}\n   article_id={}\n   摘要: {}{}\n\n",
                    i + 1,
                    cat_zh,
                    h.law_title,
                    h.article_label,
                    h.article_id,
                    snip,
                    if h.char_count > 120 { "…" } else { "" }
                ));
            }
            Ok(ToolCallOutcome {
                content: out.trim().to_string(),
                is_error: false,
            })
        }
        Err(e) => Ok(ToolCallOutcome {
            content: format!("法规库检索失败: {e}"),
            is_error: true,
        }),
    }
}

// --- statute_get ---

#[derive(Deserialize)]
struct GetArgs {
    /// Preferred: id from statute_search
    article_id: Option<String>,
    /// Alternative: law title substring, e.g. 公司法 / 中华人民共和国民法典
    law_title: Option<String>,
    /// With law_title: 第一条 / 第五百七十七条
    article_label: Option<String>,
}

pub fn get_spec() -> ToolSpec {
    ToolSpec {
        name: "statute_get".into(),
        description: "从预装「法规库」取某一条的完整正文（不截断）。\
            优先用 statute_search 返回的 article_id；\
            或传 law_title + article_label（如 law_title=公司法, article_label=第一条）。\
            输出含法名全称、条号、正文；若有引用关系会附相关法律标题。"
            .into(),
        input_schema: serde_json::json!({
            "type": "object",
            "properties": {
                "article_id": {
                    "type": "string",
                    "description": "statute_search 返回的 article_id"
                },
                "law_title": {
                    "type": "string",
                    "description": "法律/司法解释名称或简称（与 article_label 联用）"
                },
                "article_label": {
                    "type": "string",
                    "description": "条号，如「第一条」「第五百七十七条」"
                }
            }
        }),
        requires_confirmation: false,
    }
}

pub async fn get_run(corpus: &Arc<LawCorpus>, args: serde_json::Value) -> Result<ToolCallOutcome> {
    let a: GetArgs = serde_json::from_value(args)
        .map_err(|e| hermes_core::Error::ToolHost(format!("statute_get: bad args: {e}")))?;

    let detail = if let Some(id) = a.article_id.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        corpus.get_article_by_id(id)
    } else if let (Some(title), Some(label)) = (
        a.law_title.as_deref().map(str::trim).filter(|s| !s.is_empty()),
        a.article_label
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty()),
    ) {
        corpus.get_article_by_ref(title, label)
    } else {
        return Ok(ToolCallOutcome {
            content: "statute_get: 请提供 article_id，或同时提供 law_title + article_label"
                .into(),
            is_error: true,
        });
    };

    match detail {
        Ok(d) => {
            let cat_zh = category_zh(&d.category);
            let mut out = format!(
                "【法规库·完整条文】\n\
                 名称：《{}》\n\
                 类型：{}\n\
                 条号：{}\n\
                 article_id：{}\n",
                d.law_title, cat_zh, d.article_label, d.article_id
            );
            if !d.doc_number.is_empty() {
                out.push_str(&format!("文号：{}\n", d.doc_number));
            }
            if !d.promulgate_date.is_empty() {
                out.push_str(&format!("公布日期：{}\n", d.promulgate_date));
            }
            out.push_str("\n正文：\n");
            out.push_str(&d.content);
            out.push('\n');
            if !d.cites.is_empty() {
                out.push_str("\n相关引用法律（本篇 cites）：\n");
                for c in d.cites.iter().take(12) {
                    out.push_str(&format!("- 《{}》 ({})\n", c.title, category_zh(&c.category)));
                }
            }
            out.push_str("\n（引用请写全称+条号；本库为安装包预装语料，请注意时效。）\n");
            Ok(ToolCallOutcome {
                content: out,
                is_error: false,
            })
        }
        Err(e) => Ok(ToolCallOutcome {
            content: format!("法规库未找到该条: {e}"),
            is_error: true,
        }),
    }
}

fn category_zh(c: &str) -> &'static str {
    match c {
        "law" => "法律",
        "interpretation" => "司法解释",
        "regulation" => "监管法规",
        _ => "规范",
    }
}

pub fn handles(name: &str) -> bool {
    matches!(name, "statute_search" | "statute_get")
}
