//! Template rendering engine (variable substitution).

use std::collections::HashMap;

use crate::error::TemplateError;
use crate::template::{RenderedDoc, Template};
use crate::validate;

/// Render a template by substituting variable values.
///
/// # Process
/// 1. Validate all values against variable definitions
/// 2. Replace `{{variable_name}}` with provided values or defaults
/// 3. Collect warnings for unfilled placeholders
///
/// # Errors
/// - `Validation` if required variables are missing or select values are invalid
pub fn render(
    template: &Template,
    values: &HashMap<String, String>,
) -> Result<RenderedDoc, TemplateError> {
    validate::validate_values(template, values)?;

    let mut body = template.body.clone();
    let mut filled = HashMap::new();
    let mut warnings: Vec<String> = Vec::new();

    // First pass: fill provided values and defaults
    for var in &template.frontmatter.variables {
        let placeholder = format!("{{{{{}}}}}", var.name);

        let value = match values.get(&var.name) {
            Some(v) => {
                filled.insert(var.name.clone(), v.clone());
                v.clone()
            }
            None => match &var.default {
                Some(d) => {
                    filled.insert(var.name.clone(), d.clone());
                    d.clone()
                }
                None => {
                    if var.required {
                        warnings.push(format!(
                            "required variable '{}' ({}) has no value and no default",
                            var.name, var.label
                        ));
                    }
                    continue;
                }
            },
        };

        body = body.replace(&placeholder, &value);
    }

    // Second pass: collect any remaining {{...}} placeholders as warnings
    let re = regex_lite::Regex::new(r"\{\{[a-zA-Z_][a-zA-Z0-9_]*\}\}").unwrap();
    for cap in re.find_iter(&body) {
        warnings.push(format!("unfilled placeholder: {}", cap.as_str()));
    }

    Ok(RenderedDoc {
        body,
        warnings,
        filled_variables: filled,
    })
}

/// Analyze a Markdown document and propose template structure.
/// This is a heuristic scan (no LLM call) that identifies common patterns.
pub fn analyze_structure(markdown: &str) -> TemplateStructure {
    let lines: Vec<&str> = markdown.lines().collect();
    let mut headings = 0u32;
    let mut paragraphs = 0u32;
    let mut list_items = 0u32;
    let mut code_blocks = 0u32;
    let mut detected_sections: Vec<String> = Vec::new();

    for line in &lines {
        let trimmed = line.trim();
        if trimmed.starts_with("# ") || trimmed.starts_with("## ") || trimmed.starts_with("### ") {
            headings += 1;
            detected_sections.push(trimmed.trim_start_matches('#').trim().to_string());
        } else if trimmed.starts_with("- ") || trimmed.starts_with("* ") {
            list_items += 1;
        } else if trimmed.starts_with("```") {
            code_blocks += 1;
        } else if trimmed.is_empty() {
            paragraphs += 1;
        }
    }

    TemplateStructure {
        total_lines: lines.len() as u32,
        headings,
        paragraphs,
        list_items,
        code_blocks,
        detected_sections,
        has_frontmatter: markdown.starts_with("---"),
    }
}

/// Result of template structure analysis.
#[derive(Debug, Clone)]
pub struct TemplateStructure {
    pub total_lines: u32,
    pub headings: u32,
    pub paragraphs: u32,
    pub list_items: u32,
    pub code_blocks: u32,
    pub detected_sections: Vec<String>,
    pub has_frontmatter: bool,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_yaml::Mapping;
    use crate::template::{TemplateFrontmatter, TemplateVariable, VarType};

    fn template(name: &str, body: &str, vars: Vec<TemplateVariable>) -> Template {
        Template {
            frontmatter: TemplateFrontmatter {
                name: name.to_string(),
                description: "test".into(),
                category: "test".into(),
                tags: vec![],
                variables: vars,
                version: None,
                author: None,
                always_active: false,
                extra: Mapping::new(),
            },
            body: body.to_string(),
            source: std::path::PathBuf::new(),
        }
    }

    #[test]
    fn test_basic_substitution() {
        let t = template("test", "Hello {{name}}!", vec![
            TemplateVariable {
                name: "name".into(),
                label: "Name".into(),
                description: None,
                var_type: VarType::String,
                required: false,
                default: None,
                options: vec![],
                placeholder: None,
            },
        ]);
        let mut values = HashMap::new();
        values.insert("name".into(), "World".into());
        let result = render(&t, &values).unwrap();
        assert_eq!(result.body, "Hello World!");
        assert!(result.warnings.is_empty());
    }

    #[test]
    fn test_default_value() {
        let t = template("test", "{{greeting}}", vec![
            TemplateVariable {
                name: "greeting".into(),
                label: "Greeting".into(),
                description: None,
                var_type: VarType::String,
                required: false,
                default: Some("Hello".into()),
                options: vec![],
                placeholder: None,
            },
        ]);
        let values = HashMap::new();
        let result = render(&t, &values).unwrap();
        assert_eq!(result.body, "Hello");
    }

    #[test]
    fn test_multiple_variables() {
        let t = template("test", "{{a}} + {{b}} = {{result}}", vec![
            TemplateVariable {
                name: "a".into(), label: "A".into(), description: None,
                var_type: VarType::String, required: false,
                default: None, options: vec![], placeholder: None,
            },
            TemplateVariable {
                name: "b".into(), label: "B".into(), description: None,
                var_type: VarType::String, required: false,
                default: None, options: vec![], placeholder: None,
            },
            TemplateVariable {
                name: "result".into(), label: "Result".into(), description: None,
                var_type: VarType::String, required: false,
                default: None, options: vec![], placeholder: None,
            },
        ]);
        let mut v = HashMap::new();
        v.insert("a".into(), "1".into());
        v.insert("b".into(), "2".into());
        v.insert("result".into(), "3".into());
        let result = render(&t, &v).unwrap();
        assert_eq!(result.body, "1 + 2 = 3");
    }

    #[test]
    fn test_required_variable_missing() {
        let t = template("test", "{{x}}", vec![
            TemplateVariable {
                name: "x".into(), label: "X".into(), description: None,
                var_type: VarType::String, required: true,
                default: None, options: vec![], placeholder: None,
            },
        ]);
        let values = HashMap::new();
        let err = render(&t, &values).unwrap_err();
        assert!(err.to_string().contains("required"));
    }

    #[test]
    fn test_unfilled_placeholder_warning() {
        let t = template("test", "Hello {{name}}! {{unused}}", vec![
            TemplateVariable {
                name: "name".into(), label: "Name".into(), description: None,
                var_type: VarType::String, required: false,
                default: None, options: vec![], placeholder: None,
            },
        ]);
        let mut v = HashMap::new();
        v.insert("name".into(), "World".into());
        let result = render(&t, &v).unwrap();
        assert_eq!(result.body, "Hello World! {{unused}}");
        assert!(!result.warnings.is_empty());
        assert!(result.warnings[0].contains("unused"));
    }

    #[test]
    fn test_select_validation() {
        let t = template("test", "{{x}}", vec![
            TemplateVariable {
                name: "x".into(), label: "X".into(), description: None,
                var_type: VarType::Select, required: false,
                default: None, options: vec!["a".into(), "b".into()], placeholder: None,
            },
        ]);
        let mut v = HashMap::new();
        v.insert("x".into(), "c".into());
        let err = render(&t, &v).unwrap_err();
        assert!(err.to_string().contains("invalid value"));
    }

    #[test]
    fn test_analyze_structure() {
        let md = "# Title\n\nParagraph.\n\n- item 1\n- item 2\n\n## Section 2\n\n```\ncode\n```";
        let s = analyze_structure(md);
        assert!(s.headings >= 2);
        assert!(s.list_items >= 2);
        assert!(s.code_blocks >= 1);
        assert!(s.detected_sections[0].contains("Title"));
    }
}
