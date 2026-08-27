//! `template_delete` — delete a template.

use std::sync::Arc;

use hermes_core::{Result, ToolCallOutcome, ToolSpec};
use hermes_templates::TemplateStore;
use serde::Deserialize;

#[derive(Deserialize)]
struct Args {
    name: String,
}

pub fn spec() -> ToolSpec {
    ToolSpec {
        name: "template_delete".into(),
        description: "Delete a template by name. This cannot be undone.".into(),
        input_schema: serde_json::json!({
            "type": "object",
            "properties": {
                "name": {"type": "string", "description": "Template name to delete"}
            },
            "required": ["name"]
        }),
        requires_confirmation: true,
    }
}

pub async fn run(store: &Arc<dyn TemplateStore>, args: serde_json::Value) -> Result<ToolCallOutcome> {
    let a: Args = serde_json::from_value(args)
        .map_err(|e| hermes_core::Error::ToolHost(format!("template_delete: bad args: {e}")))?;

    let deleted = store.delete(&a.name)
        .map_err(|e| hermes_core::Error::ToolHost(format!("template_delete: {e}")))?;

    if deleted {
        Ok(ToolCallOutcome {
            content: format!("模板 '{}' 已删除", a.name),
            is_error: false,
        })
    } else {
        Ok(ToolCallOutcome {
            content: format!("模板 '{}' 不存在", a.name),
            is_error: true,
        })
    }
}
