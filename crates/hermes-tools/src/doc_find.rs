use std::path::Path;
use hermes_core::{Result, ToolCallOutcome, ToolSpec};
use serde::Deserialize;

#[derive(Deserialize)]
struct Args {
    keyword: String,
}

pub fn spec() -> ToolSpec {
    ToolSpec {
        name: "doc_find".into(),
        description: "Search for documents in the library by keyword in filename or content."
            .into(),
        input_schema: serde_json::json!({
            "type": "object",
            "properties": {
                "keyword": {
                    "type": "string",
                    "description": "Keyword to search for"
                }
            },
            "required": ["keyword"]
        }),
        requires_confirmation: false,
    }
}

pub async fn run(workspace: &Path, args: serde_json::Value) -> Result<ToolCallOutcome> {
    let a: Args = serde_json::from_value(args)
        .map_err(|e| hermes_core::Error::ToolHost(format!("invalid args: {e}")))?;

    let doc_root = workspace.join("documents");
    if !doc_root.exists() {
        return Ok(ToolCallOutcome { content: "(文档库为空)".into(), is_error: false });
    }

    let keyword = a.keyword.to_lowercase();
    let mut results = Vec::new();

    if let Ok(mut cat_dir) = tokio::fs::read_dir(&doc_root).await {
        while let Ok(Some(cat)) = cat_dir.next_entry().await {
            if !cat.file_type().await.map(|t| t.is_dir()).unwrap_or(false) {
                continue;
            }
            let cat_name = cat.file_name().to_string_lossy().to_string();

            if let Ok(mut files) = tokio::fs::read_dir(cat.path()).await {
                while let Ok(Some(file)) = files.next_entry().await {
                    let fname = file.file_name().to_string_lossy().to_string();
                    if fname.to_lowercase().contains(&keyword) {
                        results.push(format!("{}/{}", cat_name, fname));
                        continue;
                    }
                    if let Ok(content) = tokio::fs::read_to_string(file.path()).await {
                        if content.to_lowercase().contains(&keyword) {
                            results.push(format!("{}/{} (content match)", cat_name, fname));
                        }
                    }
                }
            }
        }
    }

    let content = if results.is_empty() {
        format!("未找到包含 '{}' 的文档", a.keyword)
    } else {
        let mut s = format!("找到 {} 个匹配项：\n\n", results.len());
        for r in &results {
            s.push_str(&format!("- {}\n", r));
        }
        s
    };

    Ok(ToolCallOutcome { content, is_error: false })
}
