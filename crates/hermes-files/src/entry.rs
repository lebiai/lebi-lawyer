//! File entry data types.

use std::path::{Path, PathBuf};

use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};

use crate::error::FileError;

/// A file or directory entry with metadata.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileEntry {
    pub name: String,
    pub path: PathBuf,
    pub relative_path: String,
    pub is_dir: bool,
    pub is_symlink: bool,
    pub size: u64,
    pub modified_at: DateTime<Local>,
    pub mime_type: String,
    pub extension: String,
}

impl FileEntry {
    /// Build a `FileEntry` from a disk path, computing relative path from `workspace_root`.
    ///
    /// # Errors
    /// - `NotFound` if `path` does not exist.
    /// - `OutsideWorkspace` if `path` does not start with `workspace_root`.
    /// - `Io` if metadata cannot be read.
    pub fn from_path(path: &Path, workspace_root: &Path) -> Result<Self, FileError> {
        if !path.exists() {
            return Err(FileError::NotFound(path.to_path_buf()));
        }

        let rel = path
            .strip_prefix(workspace_root)
            .map_err(|_| FileError::OutsideWorkspace(path.to_path_buf()))?;

        let rel_str = rel.to_string_lossy().to_string();
        let name = path
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();

        let meta = std::fs::symlink_metadata(path)?;
        let is_symlink = meta.file_type().is_symlink();
        let is_dir = meta.file_type().is_dir();
        let size = if is_dir { 0 } else { meta.len() };

        // Convert SystemTime to DateTime<Local>
        let modified_at: DateTime<Local> = meta
            .modified()
            .ok()
            .and_then(|t| {
                let duration = t
                    .duration_since(std::time::UNIX_EPOCH)
                    .ok()?;
                let secs = duration.as_secs() as i64;
                let nsecs = duration.subsec_nanos();
                DateTime::from_timestamp(secs, nsecs)
                    .map(|dt| dt.with_timezone(&Local))
            })
            .unwrap_or_default();

        let ext = Path::new(&name)
            .extension()
            .map(|s| s.to_string_lossy().to_lowercase())
            .unwrap_or_default();

        let mime_type = mime_guess::from_ext(&ext)
            .first_or_octet_stream()
            .to_string();

        Ok(Self {
            name,
            path: path.to_path_buf(),
            relative_path: rel_str,
            is_dir,
            is_symlink,
            size,
            modified_at,
            mime_type,
            extension: ext,
        })
    }
}

/// A directory tree node.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TreeNode {
    pub entry: FileEntry,
    #[serde(default)]
    pub children: Vec<TreeNode>,
    pub depth: usize,
}

impl TreeNode {
    /// Recursively build a tree from `path`. Stops recursion at `max_depth`.
    /// Does NOT follow symlinks into directories to avoid cycles.
    pub fn build(path: &Path, max_depth: usize, workspace_root: &Path) -> Result<Self, FileError> {
        let entry = FileEntry::from_path(path, workspace_root)?;

        // Determine current depth relative to workspace_root
        let depth = path
            .strip_prefix(workspace_root)
            .ok()
            .map(|r| r.components().count())
            .unwrap_or(0);

        let mut children = Vec::new();

        if entry.is_dir && depth < max_depth && !entry.is_symlink {
            let dir = std::fs::read_dir(path)?;
            for entry_result in dir {
                let dir_entry = entry_result?;
                let child_path = dir_entry.path();

                // Skip hidden files
                if child_path
                    .file_name()
                    .and_then(|s| s.to_str())
                    .map(|s| s.starts_with('.'))
                    .unwrap_or(false)
                {
                    continue;
                }

                match Self::build(&child_path, max_depth, workspace_root) {
                    Ok(node) => children.push(node),
                    Err(e) => {
                        tracing::debug!(path = %child_path.display(), error = %e, "skipping tree entry");
                    }
                }
            }
            // Sort children: directories first, then by name
            children.sort_by(|a, b| {
                if a.entry.is_dir != b.entry.is_dir {
                    b.entry.is_dir.cmp(&a.entry.is_dir)
                } else {
                    a.entry.name.cmp(&b.entry.name)
                }
            });
        }

        Ok(Self {
            entry,
            children,
            depth,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_file_entry_basic() {
        let dir = tempfile::tempdir().unwrap();
        let ws = std::fs::canonicalize(dir.path()).unwrap();
        let file_path = ws.join("test.txt");
        std::fs::write(&file_path, b"hello").unwrap();

        let entry = FileEntry::from_path(&file_path, &ws).unwrap();
        assert_eq!(entry.name, "test.txt");
        assert!(!entry.is_dir);
        assert_eq!(entry.size, 5);
        assert_eq!(entry.extension, "txt");
        assert!(entry.mime_type.contains("text"));
    }

    #[test]
    fn test_file_entry_directory() {
        let dir = tempfile::tempdir().unwrap();
        let ws = std::fs::canonicalize(dir.path()).unwrap();
        let sub = ws.join("subdir");
        std::fs::create_dir(&sub).unwrap();

        let entry = FileEntry::from_path(&sub, &ws).unwrap();
        assert!(entry.is_dir);
        assert_eq!(entry.size, 0);
    }

    #[test]
    fn test_file_entry_not_found() {
        let dir = tempfile::tempdir().unwrap();
        let ws = std::fs::canonicalize(dir.path()).unwrap();
        let err = FileEntry::from_path(&ws.join("nonexistent"), &ws).unwrap_err();
        assert!(matches!(err, FileError::NotFound(_)));
    }

    #[test]
    fn test_file_entry_outside_workspace() {
        let dir = tempfile::tempdir().unwrap();
        let ws = std::fs::canonicalize(dir.path()).unwrap();
        let outside = std::env::temp_dir().join("some_file.txt");
        // Create the file so it exists
        std::fs::write(&outside, b"data").unwrap();
        let err = FileEntry::from_path(&outside, &ws).unwrap_err();
        assert!(matches!(err, FileError::OutsideWorkspace(_)));
        let _ = std::fs::remove_file(&outside);
    }

    #[test]
    fn test_tree_basic() {
        let dir = tempfile::tempdir().unwrap();
        let ws = std::fs::canonicalize(dir.path()).unwrap();
        let sub = ws.join("sub");
        std::fs::create_dir(&sub).unwrap();
        std::fs::write(sub.join("a.txt"), b"a").unwrap();
        std::fs::write(ws.join("root.txt"), b"root").unwrap();

        let tree = TreeNode::build(&ws, 3, &ws).unwrap();
        assert_eq!(tree.children.len(), 2); // sub + root.txt
        // root.txt should be after sub (dirs first)
        assert!(tree.children[0].entry.is_dir);
        assert_eq!(tree.children[0].entry.name, "sub");
        assert!(!tree.children[1].entry.is_dir);
    }

    #[test]
    fn test_tree_max_depth() {
        let dir = tempfile::tempdir().unwrap();
        let ws = std::fs::canonicalize(dir.path()).unwrap();
        let a = ws.join("a");
        let b = a.join("b");
        let c = b.join("c");
        std::fs::create_dir_all(&c).unwrap();
        std::fs::write(c.join("f.txt"), b"f").unwrap();

        // depth 1: only first level
        let tree = TreeNode::build(&ws, 1, &ws).unwrap();
        assert_eq!(tree.children.len(), 1);
        assert_eq!(tree.children[0].entry.name, "a");
        // should not have recursed into a's children
        assert!(tree.children[0].children.is_empty());
    }

    #[test]
    fn test_tree_empty_dir() {
        let dir = tempfile::tempdir().unwrap();
        let ws = std::fs::canonicalize(dir.path()).unwrap();
        let tree = TreeNode::build(&ws, 3, &ws).unwrap();
        assert!(tree.children.is_empty());
    }
}
