//! Template data types.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// A variable definition within a template.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TemplateVariable {
    pub name: String,
    pub label: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(rename = "type")]
    #[serde(default)]
    pub var_type: VarType,
    #[serde(default)]
    pub required: bool,
    #[serde(default)]
    pub default: Option<String>,
    #[serde(default)]
    pub options: Vec<String>,
    #[serde(default)]
    pub placeholder: Option<String>,
}

/// Supported variable types.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum VarType {
    String,
    Select,
    Markdown,
}

impl Default for VarType {
    fn default() -> Self {
        Self::String
    }
}

/// YAML frontmatter of a template file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemplateFrontmatter {
    pub name: String,
    pub description: String,
    pub category: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub variables: Vec<TemplateVariable>,
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub author: Option<String>,
    /// Compatibility with skill frontmatter
    #[serde(default)]
    pub always_active: bool,
    /// Catch-all for forward compatibility
    #[serde(flatten)]
    pub extra: serde_yaml::Mapping,
}

/// A fully-loaded template.
#[derive(Debug, Clone, Serialize)]
pub struct Template {
    pub frontmatter: TemplateFrontmatter,
    /// Markdown body with `{{variable}}` placeholders.
    pub body: String,
    /// Where this template was loaded from.
    pub source: PathBuf,
}

impl Template {
    pub fn name(&self) -> &str {
        &self.frontmatter.name
    }

    pub fn category(&self) -> &str {
        &self.frontmatter.category
    }
}

/// Result of rendering a template with variable values.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderedDoc {
    pub body: String,
    #[serde(default)]
    pub warnings: Vec<String>,
    pub filled_variables: std::collections::HashMap<String, String>,
}

impl RenderedDoc {
    pub fn is_empty(&self) -> bool {
        self.body.trim().is_empty()
    }
}

/// Template search result with match info.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TemplateSearchResult {
    pub template: Template,
    pub match_reason: String,
}
