//! `file_search` — search files by name and content.

use std::path::Path;

use hermes_core::{Result, ToolCallOutcome, ToolSpec};
use serde::Deserialize;

use crate::safety;

#[derive(Deserialize)]
struct Args {
    keyword: String,
    path: Option<String>,
    mode: Option<String>,
}

pub fn spec() -> ToolSpec {
    ToolSpec {
        name: "file_search".into(),
        description: "Search for files by name or content in the workspace. \
            Returns matching files with their paths. \
            Use this when you need to find a specific file quickly.".into(),
        input_schema: serde_json::json!({
            "type": "object",
            "properties": {
                "keyword": {"type": "string", "description": "Keyword to search for"},
                "path": {"type": "string", "description": "Start directory (default: workspace root)"},
                "mode": {"type": "string", "enum": ["name", "content", "both"], "description": "Search mode (default: both)"}
            },
            "required": ["keyword"]
        }),
        requires_confirmation: false,
    }
}

pub async fn run(workspace: &Path, args: serde_json::Value) -> Result<ToolCallOutcome> {
    let a: Args = serde_json::from_value(args)
        .map_err(|e| hermes_core::Error::ToolHost(format!("file_search: bad args: {e}")))?;

    let root = match &a.path {
        Some(p) => safety::normalize_join(workspace, p),
        None => workspace.to_path_buf(),
    };

    let search_name = a.mode.as_deref().map_or(true, |m| m == "name" || m == "both");
    let search_content = a.mode.as_deref().map_or(true, |m| m == "content" || m == "both");

    match hermes_files::search::search(&root, &a.keyword, workspace, search_name, search_content) {
        Ok(results) => {
            if results.is_empty() {
                return Ok(ToolCallOutcome {
                    content: format!("未找到包含 '{}' 的文件", a.keyword),
                    is_error: false,
                });
            }
            let mut out = format!("找到 {} 个匹配项：\n\n", results.len());
            for r in &results {
                match &r.match_context {
                    Some(ctx) => out.push_str(&format!("- {} (内容匹配)\n  > {}\n", r.entry.relative_path, ctx)),
                    None => out.push_str(&format!("- {} (文件名匹配)\n", r.entry.relative_path)),
                }
            }
            Ok(ToolCallOutcome { content: out, is_error: false })
        }
        Err(e) => Ok(ToolCallOutcome {
            content: format!("file_search: {e}"),
            is_error: true,
        }),
    }
}
