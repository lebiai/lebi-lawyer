use std::path::PathBuf;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum CorpusError {
    #[error("法规库数据库错误: {0}")]
    Database(#[from] rusqlite::Error),

    #[error("法规库未找到: {0}")]
    NotFound(String),

    #[error("法规库不可用: {0}")]
    Unavailable(String),

    #[error("IO 错误: {0}")]
    Io(#[from] std::io::Error),

    #[error("路径无效: {0}")]
    InvalidPath(PathBuf),
}

pub type Result<T> = std::result::Result<T, CorpusError>;
