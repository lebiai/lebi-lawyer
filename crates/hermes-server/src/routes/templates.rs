//! Template REST API — CRUD + render + export to DOCX.

use std::collections::HashMap;
use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::Json;
use hermes_templates::{Template, TemplateFrontmatter, TemplateStore, TemplateVariable, VarType};
use serde::{Deserialize, Serialize};

use chrono::Local;
use crate::error::ApiError;
use crate::state::AppState;

// ---- DTOs -----------------------------------------------------------------

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TemplateItem {
    pub name: String,
    pub description: String,
    pub category: String,
    pub tags: Vec<String>,
    pub variables: Vec<VariableItem>,
    pub body: String,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct VariableItem {
    pub name: String,
    pub label: String,
    pub var_type: String,
    pub required: bool,
    pub default: Option<String>,
    pub options: Vec<String>,
    pub description: Option<String>,
}

fn to_item(t: &Template) -> TemplateItem {
    TemplateItem {
        name: t.frontmatter.name.clone(),
        description: t.frontmatter.description.clone(),
        category: t.frontmatter.category.clone(),
        tags: t.frontmatter.tags.clone(),
        variables: t.frontmatter.variables.iter().map(|v| VariableItem {
            name: v.name.clone(),
            label: v.label.clone(),
            var_type: match v.var_type {
                VarType::String => "string".into(),
                VarType::Select => "select".into(),
                VarType::Markdown => "markdown".into(),
            },
            required: v.required,
            default: v.default.clone(),
            options: v.options.clone(),
            description: v.description.clone(),
        }).collect(),
        body: t.body.clone(),
    }
}

#[derive(Deserialize)]
pub struct ListQuery {
    pub category: Option<String>,
    pub keyword: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateTemplateBody {
    pub name: String,
    pub description: String,
    pub category: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub variables: Vec<CreateVariableDef>,
    pub body: String,
}

#[derive(Deserialize)]
pub struct CreateVariableDef {
    pub name: String,
    pub label: String,
    #[serde(rename = "type", default)]
    pub var_type: String,
    #[serde(default)]
    pub required: bool,
    #[serde(default)]
    pub default: Option<String>,
    #[serde(default)]
    pub options: Vec<String>,
    #[serde(default)]
    pub description: Option<String>,
}

#[derive(Deserialize)]
pub struct RenderBody {
    pub values: HashMap<String, String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderResult {
    pub body: String,
    pub warnings: Vec<String>,
}

// ---- Handlers -------------------------------------------------------------

pub async fn list_templates(
    State(state): State<Arc<AppState>>,
    Query(q): Query<ListQuery>,
) -> Result<Json<Vec<TemplateItem>>, ApiError> {
    let store = &*state.template_store;
    let templates = if let Some(kw) = &q.keyword {
        store.search(kw)
    } else {
        store.list(q.category.as_deref())
    }
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(Json(templates.iter().map(to_item).collect()))
}

pub async fn get_template(
    State(state): State<Arc<AppState>>,
    Path(name): Path<String>,
) -> Result<Json<Option<TemplateItem>>, ApiError> {
    let template = state.template_store
        .get(&name)
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    Ok(Json(template.as_ref().map(to_item)))
}

pub async fn create_template(
    State(state): State<Arc<AppState>>,
    Json(b): Json<CreateTemplateBody>,
) -> Result<Json<()>, ApiError> {
    let variables: Vec<TemplateVariable> = b.variables.into_iter().map(|v| {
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
            name: b.name,
            description: b.description,
            category: b.category,
            tags: b.tags,
            variables,
            version: None,
            author: None,
            always_active: false,
            extra: Default::default(),
        },
        body: b.body,
        source: Default::default(),
    };

    state.template_store
        .put(&template)
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(Json(()))
}

pub async fn delete_template(
    State(state): State<Arc<AppState>>,
    Path(name): Path<String>,
) -> Result<Json<bool>, ApiError> {
    state.template_store
        .delete(&name)
        .map_err(|e| ApiError::Internal(e.to_string()))
        .map(Json)
}

pub async fn render_template(
    State(state): State<Arc<AppState>>,
    Path(name): Path<String>,
    Json(b): Json<RenderBody>,
) -> Result<Json<RenderResult>, ApiError> {
    let template = state.template_store
        .get(&name)
        .map_err(|e| ApiError::Internal(e.to_string()))?
        .ok_or_else(|| ApiError::NotFound(format!("template '{}' not found", name)))?;

    let rendered = hermes_templates::render::render(&template, &b.values)
        .map_err(|e| ApiError::BadRequest(e.to_string()))?;

    Ok(Json(RenderResult {
        body: rendered.body,
        warnings: rendered.warnings,
    }))
}

pub async fn export_docx(
    State(state): State<Arc<AppState>>,
    Path(name): Path<String>,
    Json(b): Json<RenderBody>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let store = &*state.template_store;
    let template = store
        .get(&name)
        .map_err(|e| ApiError::Internal(e.to_string()))?
        .ok_or_else(|| ApiError::NotFound(format!("template '{}' not found", name)))?;

    let rendered = hermes_templates::render::render(&template, &b.values)
        .map_err(|e| ApiError::BadRequest(e.to_string()))?;

    // Write to a temp file
    let output_name = format!("{}_{}.docx", name, chrono::Local::now().format("%Y%m%d_%H%M%S"));
    let output_path = state.config.workspace.root.join("projects").join(&output_name);

    // Create parent
    if let Some(parent) = output_path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| ApiError::Internal(format!("cannot create dir: {e}")))?;
    }

    hermes_convert::render_to_docx(&rendered.body, &output_path)
        .map_err(|e| ApiError::Internal(format!("docx export failed: {e}")))?;

    Ok(Json(serde_json::json!({
        "path": output_path.to_string_lossy(),
        "name": output_name,
        "warnings": rendered.warnings,
    })))
}
