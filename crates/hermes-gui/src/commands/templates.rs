//! Template library commands for 材料「文件模板」and chat generation.

use serde::Serialize;
use tauri::State;

use crate::error::GuiError;
use crate::state::AppState;

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TemplateItem {
    pub name: String,
    pub description: String,
    pub category: String,
    pub tags: Vec<String>,
    pub variable_labels: Vec<String>,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TemplateDetail {
    pub name: String,
    pub description: String,
    pub category: String,
    pub tags: Vec<String>,
    pub body: String,
    pub variables: Vec<TemplateVarDto>,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TemplateVarDto {
    pub name: String,
    pub label: String,
    pub required: bool,
    pub description: Option<String>,
}

#[tauri::command]
pub fn templates_list(state: State<'_, AppState>) -> Result<Vec<TemplateItem>, GuiError> {
    let list = state
        .template_store
        .list(None)
        .map_err(|e| GuiError::Internal(e.to_string()))?;
    Ok(list
        .into_iter()
        .map(|t| TemplateItem {
            name: t.name().to_string(),
            description: t.frontmatter.description.clone(),
            category: t.category().to_string(),
            tags: t.frontmatter.tags.clone(),
            variable_labels: t
                .frontmatter
                .variables
                .iter()
                .map(|v| v.label.clone())
                .collect(),
        })
        .collect())
}

#[tauri::command]
pub fn templates_get(
    state: State<'_, AppState>,
    name: String,
) -> Result<Option<TemplateDetail>, GuiError> {
    let t = state
        .template_store
        .get(&name)
        .map_err(|e| GuiError::Internal(e.to_string()))?;
    Ok(t.map(|t| TemplateDetail {
        name: t.name().to_string(),
        description: t.frontmatter.description.clone(),
        category: t.category().to_string(),
        tags: t.frontmatter.tags.clone(),
        body: t.body.clone(),
        variables: t
            .frontmatter
            .variables
            .iter()
            .map(|v| TemplateVarDto {
                name: v.name.clone(),
                label: v.label.clone(),
                required: v.required,
                description: v.description.clone(),
            })
            .collect(),
    }))
}
