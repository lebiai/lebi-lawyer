use std::path::Path;
use hermes_core::{Result, ToolCallOutcome, ToolSpec};
use serde::Deserialize;

#[derive(Deserialize)]
struct Args {
    category: Option<String>,
}

pub fn spec() -> ToolSpec {
    ToolSpec {
        name: "doc_list".into(),
        description: "List files in the document library, grouped by category."
            .into(),
        input_schema: serde_json::json!({
            "type": "object",
            "properties": {
                "category": {
                    "type": "string",
                    "description": "Optional: filter by category name"
                }
            }
        }),
        requires_confirmation: false,
    }
}

pub async fn run(workspace: &Path, args: serde_json::Value) -> Result<ToolCallOutcome> {
    let a: Args = serde_json::from_value(args)
        .unwrap_or(Args { category: None });

    let doc_root = workspace.join("documents");
    if !doc_root.exists() {
        return Ok(ToolCallOutcome { content: "(文档库为空)".into(), is_error: false });
    }

    let mut output = String::new();
    let mut cat_dir = tokio::fs::read_dir(&doc_root).await
        .map_err(|e| hermes_core::Error::ToolHost(format!("read dir: {e}")))?;

    let mut has_any = false;
    while let Ok(Some(entry)) = cat_dir.next_entry().await {
        if !entry.file_type().await.map(|t| t.is_dir()).unwrap_or(false) {
            continue;
        }
        let cat_name = entry.file_name().to_string_lossy().to_string();

        if let Some(ref filter) = a.category {
            if !cat_name.contains(filter) {
                continue;
            }
        }

        has_any = true;
        output.push_str(&format!("### {}\n", cat_name));
        let mut sub_dir = tokio::fs::read_dir(entry.path()).await
            .map_err(|e| hermes_core::Error::ToolHost(format!("read subdir: {e}")))?;

        while let Ok(Some(file)) = sub_dir.next_entry().await {
            if file.file_type().await.map(|t| t.is_file()).unwrap_or(false) {
                output.push_str(&format!("- {}\n", file.file_name().to_string_lossy()));
            }
        }
        output.push('\n');
    }

    if !has_any {
        output = "(文档库为空)".into();
    }

    Ok(ToolCallOutcome { content: output, is_error: false })
}
