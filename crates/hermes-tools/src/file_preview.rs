//! `file_preview` — preview a file's content or metadata.

use std::path::Path;

use hermes_core::{Result, ToolCallOutcome, ToolSpec};
use serde::Deserialize;

use crate::safety;

#[derive(Deserialize)]
struct Args {
    path: String,
}

pub fn spec() -> ToolSpec {
    ToolSpec {
        name: "file_preview".into(),
        description: "Preview a file's content (text files: first 200 lines) or metadata \
            (images: dimensions; binary: size & type). Use this to get a quick overview \
            of a file before deciding to read or edit it.".into(),
        input_schema: serde_json::json!({
            "type": "object",
            "properties": {
                "path": {"type": "string", "description": "File path relative to workspace"}
            },
            "required": ["path"]
        }),
        requires_confirmation: false,
    }
}

pub async fn run(workspace: &Path, args: serde_json::Value) -> Result<ToolCallOutcome> {
    let a: Args = serde_json::from_value(args)
        .map_err(|e| hermes_core::Error::ToolHost(format!("file_preview: bad args: {e}")))?;

    let file_path = safety::normalize_join(workspace, &a.path);

    match hermes_files::preview::preview(&file_path, workspace) {
        Ok(p) => {
            let preview_type = match p.preview_type {
                hermes_files::PreviewType::Text => "文本文件",
                hermes_files::PreviewType::ImageMetadata => "图片文件",
                hermes_files::PreviewType::BinaryMetadata => "二进制文件",
                hermes_files::PreviewType::Unsupported => "不支持的文件类型",
            };
            let truncated = if p.truncated { " (已截断)" } else { "" };
            let out = format!("文件: {}\n类型: {}{}\n\n{}", p.entry.relative_path, preview_type, truncated, p.content);
            Ok(ToolCallOutcome { content: out, is_error: false })
        }
        Err(e) => Ok(ToolCallOutcome {
            content: format!("file_preview: {e}"),
            is_error: true,
        }),
    }
}
