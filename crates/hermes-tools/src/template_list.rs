//! `template_list` — search the template library by keyword.

use std::sync::Arc;

use hermes_core::{Result, ToolCallOutcome, ToolSpec};
use hermes_templates::TemplateStore;
use serde::Deserialize;

#[derive(Deserialize)]
struct Args {
    keyword: String,
    category: Option<String>,
}

pub fn spec() -> ToolSpec {
    ToolSpec {
        name: "template_list".into(),
        description: "Search the template library for writing templates. \
            Use this when the user wants to write something (report, article, memo, weekly, etc.) \
            to check if there's a matching template. \
            Matches against template name, category, tags, and description. \
            Returns template name, category, description, and tags.\n\
            If the user says something like '写周报', '写总结', '写文档', \
            try searching with different granularities of the keyword.".into(),
        input_schema: serde_json::json!({
            "type": "object",
            "properties": {
                "keyword": {
                    "type": "string",
                    "description": "Search keyword. For Chinese try different granularities: '周报', '周', '汇报', 'report'"
                },
                "category": {
                    "type": "string",
                    "description": "Filter by category: 'report', 'article', 'memo', 'legal', etc."
                }
            },
            "required": ["keyword"]
        }),
        requires_confirmation: false,
    }
}

pub async fn run(store: &Arc<dyn TemplateStore>, args: serde_json::Value) -> Result<ToolCallOutcome> {
    let a: Args = serde_json::from_value(args)
        .map_err(|e| hermes_core::Error::ToolHost(format!("template_list: bad args: {e}")))?;

    let results = if let Some(cat) = &a.category {
        // If category is specified, list in that category and also search
        let mut by_cat = store.list(Some(cat))
            .map_err(|e| hermes_core::Error::ToolHost(format!("template_list: {e}")))?;
        let by_kw = store.search(&a.keyword)
            .map_err(|e| hermes_core::Error::ToolHost(format!("template_list: {e}")))?;
        // Merge - prefer category match
        let kw_names: std::collections::HashSet<String> = by_kw.iter().map(|t| t.name().to_string()).collect();
        for t in by_kw {
            if !by_cat.iter().any(|ct| ct.name() == t.name()) {
                by_cat.push(t);
            }
        }
        by_cat
    } else {
        store.search(&a.keyword)
            .map_err(|e| hermes_core::Error::ToolHost(format!("template_list: {e}")))?
    };

    if results.is_empty() {
        return Ok(ToolCallOutcome {
            content: format!("没有找到与 '{}' 相关的模板。你可以提供模板格式，或者我直接帮你写。", a.keyword),
            is_error: false,
        });
    }

    let mut out = format!("找到 {} 个相关模板：\n\n", results.len());
    for t in results.iter().take(10) {
        out.push_str(&format!(
            "- **{}** — {} (分类: {}, 标签: {:?})\n",
            t.name(),
            t.frontmatter.description,
            t.category(),
            t.frontmatter.tags,
        ));
    }
    if results.len() > 10 {
        out.push_str(&format!("\n...还有 {} 个其它匹配。请用更精确的关键词筛选。", results.len() - 10));
    }

    Ok(ToolCallOutcome {
        content: out,
        is_error: false,
    })
}
