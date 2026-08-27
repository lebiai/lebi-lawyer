//! Template store error types.

use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum TemplateError {
    #[error("invalid template name: {0}")]
    InvalidName(String),

    #[error("template not found: {0}")]
    NotFound(String),

    #[error("template already exists: {0}")]
    AlreadyExists(String),

    #[error("validation error: {0}")]
    Validation(String),

    #[error("frontmatter error: {0}")]
    Frontmatter(#[from] hermes_store::FrontmatterError),

    #[error("io error at {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error(transparent)]
    Yaml(#[from] serde_yaml::Error),

    #[error("render error: {0}")]
    Render(String),
}
