//! `write` — create or overwrite a file.

use std::path::Path;

use hermes_core::{Result, ToolCallOutcome, ToolSpec};
use serde::Deserialize;

use crate::safety;

#[derive(Deserialize)]
struct Args {
    path: String,
    content: String,
}

pub fn spec() -> ToolSpec {
    ToolSpec {
        name: "write".into(),
        description: "Create a new file or completely overwrite an existing file. \
            Parent directories are created automatically. WARNING: this replaces \
            the entire file — use `edit` instead to modify parts of an existing file. \
            **Keep content SHORT in one call** (prefer <120 lines / ~4k chars). \
            Larger docs: write a skeleton first, then `edit` to append sections — \
            huge content in tool arguments will be truncated and fail.".into(),
        input_schema: serde_json::json!({
            "type": "object",
            "properties": {
                "path": {"type": "string", "description": "File path relative to workspace"},
                "content": {"type": "string", "description": "File body — keep short; use edit for long text"}
            },
            "required": ["path", "content"]
        }),
        requires_confirmation: true,
    }
}

pub async fn run(workspace: &Path, args: serde_json::Value) -> Result<ToolCallOutcome> {
    let a: Args = serde_json::from_value(args)
        .map_err(|e| hermes_core::Error::ToolHost(format!("write: bad args: {e}")))?;

    // safety::resolve handles both existing and non-existent paths:
    // - Existing files → canonical form
    // - Non-existent files → normalized path with workspace-prefix check
    let path = safety::resolve(workspace, &a.path)?;

    if let Some(parent) = path.parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(|e| hermes_core::Error::ToolHost(format!("write mkdir: {e}")))?;
    }
    tokio::fs::write(&path, &a.content)
        .await
        .map_err(|e| hermes_core::Error::ToolHost(format!("write {}: {e}", path.display())))?;

    Ok(ToolCallOutcome {
        content: format!("wrote {} bytes to {}", a.content.len(), path.display()),
        is_error: false,
    })
}
