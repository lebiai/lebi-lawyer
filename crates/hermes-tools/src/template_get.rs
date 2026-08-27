//! `template_get` — get full template details.

use std::sync::Arc;

use hermes_core::{Result, ToolCallOutcome, ToolSpec};
use hermes_templates::{TemplateStore, VarType};
use serde::Deserialize;

#[derive(Deserialize)]
struct Args {
    name: String,
}

pub fn spec() -> ToolSpec {
    ToolSpec {
        name: "template_get".into(),
        description: "Get full details of a template by name, including its variable definitions. \
            Use this before applying a template to understand what variables need to be filled.".into(),
        input_schema: serde_json::json!({
            "type": "object",
            "properties": {
                "name": {"type": "string", "description": "Template name"}
            },
            "required": ["name"]
        }),
        requires_confirmation: false,
    }
}

pub async fn run(store: &Arc<dyn TemplateStore>, args: serde_json::Value) -> Result<ToolCallOutcome> {
    let a: Args = serde_json::from_value(args)
        .map_err(|e| hermes_core::Error::ToolHost(format!("template_get: bad args: {e}")))?;

    let template = store.get(&a.name)
        .map_err(|e| hermes_core::Error::ToolHost(format!("template_get: {e}")))?
        .ok_or_else(|| hermes_core::Error::ToolHost(format!("template '{}' not found", a.name)))?;

    let mut out = format!(
        "# 模板: {}\n\n**{}**\n\n分类: {} | 标签: {:?}\n\n",
        template.name(),
        template.frontmatter.description,
        template.category(),
        template.frontmatter.tags,
    );

    if !template.frontmatter.variables.is_empty() {
        out.push_str("## 变量定义\n\n");
        out.push_str("| 变量名 | 标签 | 类型 | 必填 | 默认值 | 说明 |\n");
        out.push_str("|--------|------|------|------|--------|------|\n");
        for var in &template.frontmatter.variables {
            let var_type = match var.var_type {
                VarType::String => "文本",
                VarType::Select => {
                    let opts = var.options.join(", ");
                    &format!("选择 [{}]", opts)
                }
                VarType::Markdown => "多行文本",
            };
            let required = if var.required { "是" } else { "否" };
            let default = var.default.as_deref().unwrap_or("-");
            let desc = var.description.as_deref().unwrap_or("");
            out.push_str(&format!("| {} | {} | {} | {} | {} | {} |\n", var.name, var.label, var_type, required, default, desc));
        }
        out.push('\n');
    }

    out.push_str("## 模板正文\n\n```markdown\n");
    out.push_str(&template.body);
    if !template.body.ends_with('\n') {
        out.push('\n');
    }
    out.push_str("```\n");

    Ok(ToolCallOutcome {
        content: out,
        is_error: false,
    })
}
