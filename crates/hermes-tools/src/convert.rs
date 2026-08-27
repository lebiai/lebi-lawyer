use std::path::Path;
use hermes_core::{Result, ToolCallOutcome, ToolSpec};
use serde::Deserialize;
use crate::safety;


#[derive(Deserialize)]
struct Args {
    path: String,
    category: Option<String>,
}

pub fn spec() -> ToolSpec {
    ToolSpec {
        name: "convert".into(),
        description: "Convert a file (PDF, DOCX, or legacy .doc) to Markdown text."
            .into(),
        input_schema: serde_json::json!({
            "type": "object",
            "properties": {
                "path": {
                    "type": "string",
                    "description": "File path to convert (PDF, DOCX, or legacy .doc)"
                },
                "category": {
                    "type": "string",
                    "description": "Optional: save to documents library under this category"
                }
            },
            "required": ["path"]
        }),
        // User-initiated conversion of already-local files; no side effects beyond workspace.
        requires_confirmation: false,
    }
}

pub async fn run(workspace: &Path, args: serde_json::Value) -> Result<ToolCallOutcome> {
    let a: Args = serde_json::from_value(args)
        .map_err(|e| hermes_core::Error::ToolHost(format!("invalid args: {e}")))?;

    let input_path = safety::resolve(workspace, &a.path)?;
    if !input_path.exists() {
        return Err(hermes_core::Error::ToolHost(format!(
            "file not found: {}", a.path
        )));
    }

    let doc = hermes_convert::convert(&input_path)
        .await
        .map_err(|e| hermes_core::Error::ToolHost(e.to_string()))?;

    let mut content = format!(
        "## File: {}\n\nFormat: {:?}\nChars: {}\n\n---\n\n{}",
        doc.original_name, doc.format, doc.char_count, doc.text
    );

    if let Some(category) = &a.category {
        let doc_dir = workspace.join("documents").join(category);
        tokio::fs::create_dir_all(&doc_dir).await
            .map_err(|e| hermes_core::Error::ToolHost(format!("cannot create dir: {e}")))?;

        let safe_name = doc.original_name.replace('.', "_");
        let out_path = doc_dir.join(format!("{}.md", safe_name));
        tokio::fs::write(&out_path, &doc.text).await
            .map_err(|e| hermes_core::Error::ToolHost(format!("cannot write: {e}")))?;

        content.push_str(&format!("\n\n---\nSaved to: {}", out_path.display()));
    }

    Ok(ToolCallOutcome { content, is_error: false })
}
