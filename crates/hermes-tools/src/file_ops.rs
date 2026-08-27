//! `file_move`, `file_copy`, `file_delete`, `file_mkdir` — file operations.

use std::path::Path;

use hermes_core::{Result, ToolCallOutcome, ToolSpec};
use serde::Deserialize;

use crate::safety;

#[derive(Deserialize)]
struct MoveArgs {
    source: String,
    target: String,
}

#[derive(Deserialize)]
struct PathArgs {
    path: String,
}

pub fn handles(name: &str) -> bool {
    matches!(name, "file_move" | "file_copy" | "file_delete" | "file_mkdir")
}

pub fn specs() -> Vec<ToolSpec> {
    vec![
        ToolSpec {
            name: "file_move".into(),
            description: "Move or rename a file or empty directory. \
                Fails if target already exists. Use this to organize files.".into(),
            input_schema: serde_json::json!({
                "type": "object",
                "properties": {
                    "source": {"type": "string", "description": "Source path relative to workspace"},
                    "target": {"type": "string", "description": "Target path relative to workspace"}
                },
                "required": ["source", "target"]
            }),
            requires_confirmation: true,
        },
        ToolSpec {
            name: "file_copy".into(),
            description: "Copy a file. Fails if target already exists.".into(),
            input_schema: serde_json::json!({
                "type": "object",
                "properties": {
                    "source": {"type": "string", "description": "Source path"},
                    "target": {"type": "string", "description": "Target path"}
                },
                "required": ["source", "target"]
            }),
            requires_confirmation: true,
        },
        ToolSpec {
            name: "file_delete".into(),
            description: "Delete a file or EMPTY directory. \
                Refuses to delete non-empty directories for safety.".into(),
            input_schema: serde_json::json!({
                "type": "object",
                "properties": {
                    "path": {"type": "string", "description": "Path to delete"}
                },
                "required": ["path"]
            }),
            requires_confirmation: true,
        },
        ToolSpec {
            name: "file_mkdir".into(),
            description: "Create a directory (including parent directories if needed).".into(),
            input_schema: serde_json::json!({
                "type": "object",
                "properties": {
                    "path": {"type": "string", "description": "Directory path to create"}
                },
                "required": ["path"]
            }),
            requires_confirmation: true,
        },
    ]
}

pub async fn run(workspace: &Path, name: &str, args: serde_json::Value) -> Result<ToolCallOutcome> {
    match name {
        "file_move" => {
            let a: MoveArgs = serde_json::from_value(args)
                .map_err(|e| hermes_core::Error::ToolHost(format!("file_move: bad args: {e}")))?;
            let src = safety::normalize_join(workspace, &a.source);
            let dst = safety::normalize_join(workspace, &a.target);
            hermes_files::ops::rename(&src, &dst, workspace)
                .map(|_| ToolCallOutcome {
                    content: format!("已移动: {} → {}", a.source, a.target),
                    is_error: false,
                })
                .or_else(|e| Ok(ToolCallOutcome {
                    content: format!("移动失败: {e}"),
                    is_error: true,
                }))
        }
        "file_copy" => {
            let a: MoveArgs = serde_json::from_value(args)
                .map_err(|e| hermes_core::Error::ToolHost(format!("file_copy: bad args: {e}")))?;
            let src = safety::normalize_join(workspace, &a.source);
            let dst = safety::normalize_join(workspace, &a.target);
            hermes_files::ops::copy(&src, &dst, workspace)
                .map(|_| ToolCallOutcome {
                    content: format!("已复制: {} → {}", a.source, a.target),
                    is_error: false,
                })
                .or_else(|e| Ok(ToolCallOutcome {
                    content: format!("复制失败: {e}"),
                    is_error: true,
                }))
        }
        "file_delete" => {
            let a: PathArgs = serde_json::from_value(args)
                .map_err(|e| hermes_core::Error::ToolHost(format!("file_delete: bad args: {e}")))?;
            let p = safety::normalize_join(workspace, &a.path);
            hermes_files::ops::delete(&p, workspace)
                .map(|_| ToolCallOutcome {
                    content: format!("已删除: {}", a.path),
                    is_error: false,
                })
                .or_else(|e| Ok(ToolCallOutcome {
                    content: format!("删除失败: {e}"),
                    is_error: true,
                }))
        }
        "file_mkdir" => {
            let a: PathArgs = serde_json::from_value(args)
                .map_err(|e| hermes_core::Error::ToolHost(format!("file_mkdir: bad args: {e}")))?;
            let p = safety::normalize_join(workspace, &a.path);
            hermes_files::ops::mkdir(&p, workspace)
                .map(|_| ToolCallOutcome {
                    content: format!("已创建目录: {}", a.path),
                    is_error: false,
                })
                .or_else(|e| Ok(ToolCallOutcome {
                    content: format!("创建目录失败: {e}"),
                    is_error: true,
                }))
        }
        _ => Err(hermes_core::Error::ToolHost(format!("unknown file_ops tool: {name}"))),
    }
}
