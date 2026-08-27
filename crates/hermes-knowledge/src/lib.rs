//! hermes-knowledge: SQLite-backed knowledge base for legal knowledge.
//!
//! Three-layer knowledge architecture:
//! 1. Identity — user profile loaded every turn (YAML)
//! 2. Knowledge Base — persistent structured knowledge (SQLite)
//! 3. Context — short-term episodic memories (existing hermes-memory)

pub mod db;
pub mod evidence;
pub mod identity;
pub mod models;
pub mod playbook;
pub mod query;
pub mod relations;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum KnowledgeError {
    #[error("数据库错误: {0}")]
    Database(#[from] rusqlite::Error),

    #[error("序列化错误: {0}")]
    Serialization(String),

    #[error("条目未找到: {0}")]
    NotFound(String),

    #[error("IO错误: {0}")]
    Io(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, KnowledgeError>;
