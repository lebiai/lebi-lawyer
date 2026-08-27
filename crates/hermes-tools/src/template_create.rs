//! `template_create` — create a new template.

use std::sync::Arc;

use hermes_core::{Result, ToolCallOutcome, ToolSpec};
use hermes_templates::{Template, TemplateFrontmatter, TemplateStore, TemplateVariable, VarType};
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
struct Args {
    name: String,
    description: String,
    category: String,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    variables: Vec<VariableDef>,
    body: String,
}

#[derive(Deserialize)]
struct VariableDef {
    name: String,
    label: String,
    #[serde(rename = "type", default)]
    var_type: String,
    #[serde(default)]
    required: bool,
    #[serde(default)]
    default: Option<String>,
    #[serde(default)]
    options: Vec<String>,
    #[serde(default)]
    description: Option<String>,
}

pub fn spec() -> ToolSpec {
    ToolSpec {
        name: "template_create".into(),
        description: "Create a new writing template. \
            The template body uses {{variable_name}} as placeholders. \
            Before calling this, analyze the source content and identify which parts \
            should be variables. All variables defined must appear at least once in 'body'. \
            Select-type variables must have non-empty 'options'. \
            If a template with the same name already exists, it will be OVERWRITTEN.".into(),
        input_schema: serde_json::json!({
            "type": "object",
            "properties": {
                "name": {"type": "string", "description": "Template name"},
                "description": {"type": "string", "description": "Brief description"},
                "category": {"type": "string", "description": "Category: report, article, memo, legal, etc."},
                "tags": {"type": "array", "items": {"type": "string"}},
                "variables": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "properties": {
                            "name": {"type": "string"},
                            "label": {"type": "string"},
                            "type": {"type": "string", "enum": ["string", "select", "markdown"]},
                            "required": {"type": "boolean"},
                            "default": {"type": "string"},
                            "options": {"type": "array", "items": {"type": "string"}},
                            "description": {"type": "string"}
                        },
                        "required": ["name", "label"]
                    }
                },
                "body": {"type": "string", "description": "Template body with {{variable}} placeholders"}
            },
            "required": ["name", "description", "category", "body"]
        }),
        requires_confirmation: true,
    }
}

pub async fn run(store: &Arc<dyn TemplateStore>, args: serde_json::Value) -> Result<ToolCallOutcome> {
    let a: Args = serde_json::from_value(args)
        .map_err(|e| hermes_core::Error::ToolHost(format!("template_create: bad args: {e}")))?;

    let variables: Vec<TemplateVariable> = a.variables.into_iter().map(|v| {
        let var_type = match v.var_type.as_str() {
            "select" => VarType::Select,
            "markdown" => VarType::Markdown,
            _ => VarType::String,
        };
        TemplateVariable {
            name: v.name,
            label: v.label,
            description: v.description,
            var_type,
            required: v.required,
            default: v.default,
            options: v.options,
            placeholder: None,
        }
    }).collect();

    let template = Template {
        frontmatter: TemplateFrontmatter {
            name: a.name,
            description: a.description,
            category: a.category,
            tags: a.tags,
            variables,
            version: None,
            author: None,
            always_active: false,
            extra: serde_yaml::Mapping::new(),
        },
        body: a.body,
        source: std::path::PathBuf::new(),
    };

    // validate
    hermes_templates::validate::validate(&template)
        .map_err(|e| hermes_core::Error::ToolHost(format!("template_create: validation failed: {e}")))?;

    let path = store.put(&template)
        .map_err(|e| hermes_core::Error::ToolHost(format!("template_create: {e}")))?;

    Ok(ToolCallOutcome {
        content: format!("模板已创建: {} ({} 个变量)", template.name(), template.frontmatter.variables.len()),
        is_error: false,
    })
}
