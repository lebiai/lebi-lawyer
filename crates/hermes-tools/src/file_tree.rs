//! `file_tree` — show directory tree structure.

use std::path::Path;

use hermes_core::{Result, ToolCallOutcome, ToolSpec};
use serde::Deserialize;

use crate::safety;

#[derive(Deserialize)]
struct Args {
    path: Option<String>,
    depth: Option<usize>,
}

pub fn spec() -> ToolSpec {
    ToolSpec {
        name: "file_tree".into(),
        description: "Show the directory tree structure. Useful for understanding \
            the overall workspace layout. Max depth is 3 by default.".into(),
        input_schema: serde_json::json!({
            "type": "object",
            "properties": {
                "path": {"type": "string", "description": "Directory path relative to workspace"},
                "depth": {"type": "integer", "description": "Max depth (1-5, default 3)"}
            }
        }),
        requires_confirmation: false,
    }
}

fn format_tree(node: &hermes_files::TreeNode, prefix: &str, is_last: bool) -> String {
    let connector = if is_last { "└── " } else { "├── " };
    let icon = if node.entry.is_dir { "📁" } else { "📄" };
    let mut out = format!("{}{}{} {}\n", prefix, connector, icon, node.entry.name);

    let child_prefix = if is_last { "    " } else { "│   " };
    for (i, child) in node.children.iter().enumerate() {
        let last = i == node.children.len() - 1;
        out.push_str(&format_tree(child, &format!("{}{}", prefix, child_prefix), last));
    }
    out
}

pub async fn run(workspace: &Path, args: serde_json::Value) -> Result<ToolCallOutcome> {
    let a: Args = serde_json::from_value(args)
        .unwrap_or(Args { path: None, depth: None });

    let dir = match &a.path {
        Some(p) => safety::normalize_join(workspace, p),
        None => workspace.to_path_buf(),
    };
    let depth = a.depth.unwrap_or(3).min(5).max(1);

    match hermes_files::ops::tree(&dir, depth, workspace) {
        Ok(tree) => {
            let out = format!("📁 目录树 (最大深度: {depth})\n\n{}", format_tree(&tree, "", true));
            Ok(ToolCallOutcome { content: out, is_error: false })
        }
        Err(e) => Ok(ToolCallOutcome {
            content: format!("file_tree: {e}"),
            is_error: true,
        }),
    }
}
