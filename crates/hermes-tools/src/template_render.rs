//! `template_render` — fill a template with variable values.

use std::collections::HashMap;
use std::sync::Arc;

use hermes_core::{Result, ToolCallOutcome, ToolSpec};
use hermes_templates::TemplateStore;
use serde::Deserialize;

#[derive(Deserialize)]
struct Args {
    name: String,
    values: HashMap<String, String>,
}

pub fn spec() -> ToolSpec {
    ToolSpec {
        name: "template_render".into(),
        description: "Fill a template with specific variable values and return the rendered document. \
            All required variables must be provided. Select-type values must be one of the defined options. \
            Returns the filled document text with any warnings (e.g., unfilled placeholders).".into(),
        input_schema: serde_json::json!({
            "type": "object",
            "properties": {
                "name": {"type": "string", "description": "Template name"},
                "values": {"type": "object", "description": "Variable values as key-value pairs",
                    "additionalProperties": {"type": "string"}}
            },
            "required": ["name", "values"]
        }),
        requires_confirmation: false,
    }
}

pub async fn run(store: &Arc<dyn TemplateStore>, args: serde_json::Value) -> Result<ToolCallOutcome> {
    let a: Args = serde_json::from_value(args)
        .map_err(|e| hermes_core::Error::ToolHost(format!("template_render: bad args: {e}")))?;

    let template = store.get(&a.name)
        .map_err(|e| hermes_core::Error::ToolHost(format!("template_render: {e}")))?
        .ok_or_else(|| hermes_core::Error::ToolHost(format!("template_render: template '{}' not found", a.name)))?;

    let rendered = hermes_templates::render::render(&template, &a.values)
        .map_err(|e| hermes_core::Error::ToolHost(format!("template_render: {e}")))?;

    let mut out = rendered.body;

    if !rendered.warnings.is_empty() {
        out.push_str("\n\n---\n⚠️ 警告:\n");
        for w in &rendered.warnings {
            out.push_str(&format!("- {}\n", w));
        }
    }

    Ok(ToolCallOutcome {
        content: out,
        is_error: !rendered.warnings.is_empty(),
    })
}
