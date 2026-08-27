//! `file_list` — list files and directories with metadata.

use std::path::Path;

use hermes_core::{Result, ToolCallOutcome, ToolSpec};
use serde::Deserialize;

use crate::safety;

#[derive(Deserialize)]
struct Args {
    path: Option<String>,
}

pub fn spec() -> ToolSpec {
    ToolSpec {
        name: "file_list".into(),
        description: "List files and directories in a workspace path with metadata \
            (name, size, type, modified time). Directories are listed first, sorted by name. \
            Hidden files (starting with '.') are excluded. \
            Use this to explore the workspace before reading or editing files.".into(),
        input_schema: serde_json::json!({
            "type": "object",
            "properties": {
                "path": {"type": "string", "description": "Directory path relative to workspace root (default: root)"}
            }
        }),
        requires_confirmation: false,
    }
}

pub async fn run(workspace: &Path, args: serde_json::Value) -> Result<ToolCallOutcome> {
    let a: Args = serde_json::from_value(args)
        .unwrap_or(Args { path: None });

    let dir = match &a.path {
        Some(p) => safety::normalize_join(workspace, p),
        None => workspace.to_path_buf(),
    };

    match hermes_files::ops::list(&dir, workspace) {
        Ok(entries) => {
            if entries.is_empty() {
                return Ok(ToolCallOutcome {
                    content: "(目录为空)".into(),
                    is_error: false,
                });
            }
            let mut out = format!("找到 {} 个项目：\n\n", entries.len());
            for e in &entries {
                let icon = if e.is_dir { "📁" } else { "📄" };
                let size_str = if e.is_dir {
                    String::new()
                } else if e.size < 1024 {
                    format!("{} B", e.size)
                } else if e.size < 1024 * 1024 {
                    format!("{:.1} KB", e.size as f64 / 1024.0)
                } else {
                    format!("{:.1} MB", e.size as f64 / (1024.0 * 1024.0))
                };
                let time_str = e.modified_at.format("%Y-%m-%d %H:%M");
                out.push_str(&format!("{} {}  {:>8}  {}\n", icon, &e.name, size_str, time_str));
            }
            Ok(ToolCallOutcome { content: out, is_error: false })
        }
        Err(e) => Ok(ToolCallOutcome {
            content: format!("file_list: {e}"),
            is_error: true,
        }),
    }
}
