//! File operation error types.

use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum FileError {
    #[error("path not found: {0}")]
    NotFound(PathBuf),

    #[error("path already exists: {0}")]
    AlreadyExists(PathBuf),

    #[error("permission denied: {0}")]
    PermissionDenied(PathBuf),

    #[error("expected a directory: {0}")]
    NotADirectory(PathBuf),

    #[error("expected a file: {0}")]
    NotAFile(PathBuf),

    #[error("path escapes workspace boundary")]
    EscapeAttempt,

    #[error("path is outside workspace root: {0}")]
    OutsideWorkspace(PathBuf),

    #[error("io error: {0}")]
    Io(#[from] std::io::Error),

    #[error("invalid file name: {0}")]
    InvalidFileName(String),

    #[error("search scope too large: scanned {1} files at {0}")]
    SearchTooBroad(PathBuf, usize),

    #[error("copy target already exists: {0}")]
    CopyTargetExists(PathBuf),

    #[error("cannot delete non-empty directory: {0}")]
    DirectoryNotEmpty(PathBuf),

    #[error("path does not contain valid unicode: {0}")]
    NonUnicodePath(PathBuf),
}
