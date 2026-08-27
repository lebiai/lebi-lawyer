//! Template validation.

use crate::error::TemplateError;
use crate::template::{Template, TemplateVariable, VarType};

/// Allowed characters in template names.
/// Chinese chars, ASCII letters, digits, underscore, hyphen.
pub fn validate_name(name: &str) -> Result<(), TemplateError> {
    if name.is_empty() {
        return Err(TemplateError::InvalidName("empty name".into()));
    }
    if name.contains('/') || name.contains('\\') || name.contains("..") {
        return Err(TemplateError::InvalidName(name.to_string()));
    }
    if name.starts_with('.') {
        return Err(TemplateError::InvalidName(name.to_string()));
    }
    if name.contains(' ') {
        return Err(TemplateError::InvalidName(format!("name contains whitespace: {name}")));
    }
    Ok(())
}

/// Validate a complete template before persisting.
pub fn validate(template: &Template) -> Result<(), TemplateError> {
    validate_name(template.name())?;

    if template.frontmatter.description.is_empty() {
        return Err(TemplateError::Validation("description is required".into()));
    }
    if template.frontmatter.category.is_empty() {
        return Err(TemplateError::Validation("category is required".into()));
    }
    if template.body.trim().is_empty() {
        return Err(TemplateError::Validation("body is required".into()));
    }

    // Check for duplicate variable names
    let mut seen = std::collections::HashSet::new();
    for var in &template.frontmatter.variables {
        if var.name.is_empty() {
            return Err(TemplateError::Validation("variable name cannot be empty".into()));
        }
        if !seen.insert(var.name.as_str()) {
            return Err(TemplateError::Validation(format!(
                "duplicate variable name: {}",
                var.name
            )));
        }

        // Select type must have options
        if var.var_type == VarType::Select && var.options.is_empty() {
            return Err(TemplateError::Validation(format!(
                "select variable '{}' must have at least one option",
                var.name
            )));
        }
    }

    // Check that all {{placeholders}} have a matching variable definition
    // and that all defined variables appear in the body
    for var in &template.frontmatter.variables {
        let placeholder = format!("{{{{{}}}}}", var.name);
        if !template.body.contains(&placeholder) {
            tracing::warn!(
                "template '{}': variable '{}' defined but not used in body",
                template.name(),
                var.name
            );
        }
    }

    // Check for undefined placeholders
    let re = regex_lite::Regex::new(r"\{\{[a-zA-Z_][a-zA-Z0-9_]*\}\}").unwrap();
    for cap in re.find_iter(&template.body) {
        let placeholder = cap.as_str();
        let var_name = &placeholder[2..placeholder.len() - 2];
        if !template.frontmatter.variables.iter().any(|v| v.name == var_name) {
            return Err(TemplateError::Validation(format!(
                "placeholder '{placeholder}' has no matching variable definition"
            )));
        }
    }

    Ok(())
}

/// Validate variable values before rendering.
pub fn validate_values(
    template: &Template,
    values: &std::collections::HashMap<String, String>,
) -> Result<(), TemplateError> {
    for var in &template.frontmatter.variables {
        if var.required {
            match values.get(&var.name) {
                Some(v) if v.trim().is_empty() => {
                    return Err(TemplateError::Validation(format!(
                        "required variable '{}' ({}) is empty",
                        var.name, var.label
                    )));
                }
                Some(_) => {}
                None => {
                    if var.default.is_none() {
                        return Err(TemplateError::Validation(format!(
                            "required variable '{}' ({}) is missing",
                            var.name, var.label
                        )));
                    }
                }
            }
        }

        // Validate select values
        if var.var_type == VarType::Select {
            if let Some(val) = values.get(&var.name) {
                if !var.options.iter().any(|o| o == val) {
                    // Check if it matches default
                    if var.default.as_deref() != Some(val.as_str()) {
                        return Err(TemplateError::Validation(format!(
                            "invalid value '{}' for select variable '{}'. Options: {:?}",
                            val, var.name, var.options
                        )));
                    }
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_yaml::Mapping;

    fn t(name: &str, category: &str, body: &str, vars: Vec<TemplateVariable>) -> Template {
        Template {
            frontmatter: crate::template::TemplateFrontmatter {
                name: name.to_string(),
                description: "desc".into(),
                category: category.to_string(),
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
    fn test_valid_name() {
        assert!(validate_name("周报").is_ok());
        assert!(validate_name("weekly-report").is_ok());
        assert!(validate_name("test_123").is_ok());
    }

    #[test]
    fn test_invalid_name() {
        assert!(validate_name("").is_err());
        assert!(validate_name("../etc").is_err());
        assert!(validate_name("a/b").is_err());
        assert!(validate_name(".hidden").is_err());
    }

    #[test]
    fn test_valid_template() {
        let t = t("test", "article", "Hello {{name}}!", vec![
            TemplateVariable {
                name: "name".into(),
                label: "Name".into(),
                description: None,
                var_type: VarType::String,
                required: true,
                default: None,
                options: vec![],
                placeholder: None,
            },
        ]);
        assert!(validate(&t).is_ok());
    }

    #[test]
    fn test_empty_body_rejected() {
        let t = t("test", "article", "", vec![]);
        assert!(validate(&t).is_err());
    }

    #[test]
    fn test_duplicate_variable() {
        let t = t("test", "article", "{{a}}{{a}}", vec![
            TemplateVariable {
                name: "a".into(),
                label: "A".into(),
                description: None,
                var_type: VarType::String,
                required: false,
                default: None,
                options: vec![],
                placeholder: None,
            },
            TemplateVariable {
                name: "a".into(),
                label: "A again".into(),
                description: None,
                var_type: VarType::String,
                required: false,
                default: None,
                options: vec![],
                placeholder: None,
            },
        ]);
        assert!(validate(&t).is_err());
    }

    #[test]
    fn test_undefined_placeholder() {
        let t = t("test", "article", "Hello {{undefined_var}}!", vec![]);
        assert!(validate(&t).is_err());
    }

    #[test]
    fn test_select_without_options() {
        let t = t("test", "article", "{{x}}", vec![
            TemplateVariable {
                name: "x".into(),
                label: "X".into(),
                description: None,
                var_type: VarType::Select,
                required: false,
                default: None,
                options: vec![],
                placeholder: None,
            },
        ]);
        assert!(validate(&t).is_err());
    }

    #[test]
    fn test_validate_values_required_missing() {
        let t = t("test", "article", "{{x}}", vec![
            TemplateVariable {
                name: "x".into(),
                label: "X".into(),
                description: None,
                var_type: VarType::String,
                required: true,
                default: None,
                options: vec![],
                placeholder: None,
            },
        ]);
        let values = std::collections::HashMap::new();
        assert!(validate_values(&t, &values).is_err());
    }

    #[test]
    fn test_validate_values_bad_select() {
        let t = t("test", "article", "{{x}}", vec![
            TemplateVariable {
                name: "x".into(),
                label: "X".into(),
                description: None,
                var_type: VarType::Select,
                required: false,
                default: None,
                options: vec!["a".into(), "b".into()],
                placeholder: None,
            },
        ]);
        let mut values = std::collections::HashMap::new();
        values.insert("x".into(), "c".into());
        assert!(validate_values(&t, &values).is_err());
    }

    #[test]
    fn test_validate_values_ok() {
        let t = t("test", "article", "{{x}}", vec![
            TemplateVariable {
                name: "x".into(),
                label: "X".into(),
                description: None,
                var_type: VarType::String,
                required: false,
                default: Some("default".into()),
                options: vec![],
                placeholder: None,
            },
        ]);
        let mut values = std::collections::HashMap::new();
        values.insert("x".into(), "hello".into());
        assert!(validate_values(&t, &values).is_ok());
    }
}
