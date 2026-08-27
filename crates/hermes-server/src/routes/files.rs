//! File management REST API.

use std::sync::Arc;

use axum::extract::{Query, State};
use axum::Json;
use hermes_files::{FileEntry, FilePreview, SearchResult};
use serde::Deserialize;

use crate::error::ApiError;
use crate::state::AppState;

#[derive(Deserialize)]
pub struct PathQuery {
    pub path: Option<String>,
}

#[derive(Deserialize)]
pub struct ListQuery {
    pub path: Option<String>,
}

#[derive(Deserialize)]
pub struct TreeQuery {
    pub path: Option<String>,
    pub depth: Option<usize>,
}

#[derive(Deserialize)]
pub struct SearchQuery {
    pub keyword: String,
    pub path: Option<String>,
}

#[derive(Deserialize)]
pub struct MoveBody {
    pub source: String,
    pub target: String,
}

#[derive(Deserialize)]
pub struct CopyBody {
    pub source: String,
    pub target: String,
}

#[derive(Deserialize)]
pub struct DeleteBody {
    pub path: String,
}

#[derive(Deserialize)]
pub struct MkdirBody {
    pub path: String,
}

// ---- Handlers ------------------------------------------------------------

pub async fn list_files(
    State(state): State<Arc<AppState>>,
    Query(q): Query<ListQuery>,
) -> Result<Json<Vec<FileEntry>>, ApiError> {
    let ws = &state.config.workspace.root;
    let dir = match &q.path {
        Some(p) => ws.join(p),
        None => ws.clone(),
    };
    hermes_files::ops::list(&dir, ws)
        .map(Json)
        .map_err(|e| ApiError::Internal(e.to_string()))
}

pub async fn file_tree(
    State(state): State<Arc<AppState>>,
    Query(q): Query<TreeQuery>,
) -> Result<Json<hermes_files::TreeNode>, ApiError> {
    let ws = &state.config.workspace.root;
    let dir = match &q.path {
        Some(p) => ws.join(p),
        None => ws.clone(),
    };
    let depth = q.depth.unwrap_or(3);
    hermes_files::ops::tree(&dir, depth, ws)
        .map(Json)
        .map_err(|e| ApiError::Internal(e.to_string()))
}

pub async fn file_info(
    State(state): State<Arc<AppState>>,
    Query(q): Query<PathQuery>,
) -> Result<Json<FileEntry>, ApiError> {
    let ws = &state.config.workspace.root;
    let path = q.path.as_deref().unwrap_or("");
    hermes_files::ops::info(&ws.join(path), ws)
        .map(Json)
        .map_err(|e| ApiError::Internal(e.to_string()))
}

pub async fn file_preview(
    State(state): State<Arc<AppState>>,
    Query(q): Query<PathQuery>,
) -> Result<Json<FilePreview>, ApiError> {
    let ws = &state.config.workspace.root;
    let path = q.path.as_deref().ok_or_else(|| ApiError::BadRequest("path required".into()))?;
    hermes_files::preview::preview(&ws.join(path), ws)
        .map(Json)
        .map_err(|e| ApiError::Internal(e.to_string()))
}

pub async fn search_files(
    State(state): State<Arc<AppState>>,
    Query(q): Query<SearchQuery>,
) -> Result<Json<Vec<SearchResult>>, ApiError> {
    let ws = &state.config.workspace.root;
    let root = match &q.path {
        Some(p) => ws.join(p),
        None => ws.clone(),
    };
    hermes_files::search::search(&root, &q.keyword, ws, true, true)
        .map(Json)
        .map_err(|e| ApiError::Internal(e.to_string()))
}

pub async fn move_file(
    State(state): State<Arc<AppState>>,
    Json(b): Json<MoveBody>,
) -> Result<Json<()>, ApiError> {
    let ws = &state.config.workspace.root;
    hermes_files::ops::rename(&ws.join(&b.source), &ws.join(&b.target), ws)
        .map(Json)
        .map_err(|e| ApiError::Internal(e.to_string()))
}

pub async fn copy_file(
    State(state): State<Arc<AppState>>,
    Json(b): Json<CopyBody>,
) -> Result<Json<()>, ApiError> {
    let ws = &state.config.workspace.root;
    hermes_files::ops::copy(&ws.join(&b.source), &ws.join(&b.target), ws)
        .map(Json)
        .map_err(|e| ApiError::Internal(e.to_string()))
}

pub async fn delete_file(
    State(state): State<Arc<AppState>>,
    Json(b): Json<DeleteBody>,
) -> Result<Json<()>, ApiError> {
    let ws = &state.config.workspace.root;
    hermes_files::ops::delete(&ws.join(&b.path), ws)
        .map(Json)
        .map_err(|e| ApiError::Internal(e.to_string()))
}

pub async fn mkdir(
    State(state): State<Arc<AppState>>,
    Json(b): Json<MkdirBody>,
) -> Result<Json<()>, ApiError> {
    let ws = &state.config.workspace.root;
    hermes_files::ops::mkdir(&ws.join(&b.path), ws)
        .map(Json)
        .map_err(|e| ApiError::Internal(e.to_string()))
}
