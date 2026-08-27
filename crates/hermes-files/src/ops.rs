//! File operations: list, tree, copy, rename, delete, mkdir, info.

use std::path::{Path, PathBuf};

use crate::entry::{FileEntry, TreeNode};
use crate::error::FileError;

/// Resolve a workspace-relative or absolute path to an absolute path
/// and verify it stays within the workspace boundary.
/// Returns `(resolved_path, canonical_workspace_root)`.
fn resolve(workspace_root: &Path, user_path: &Path) -> Result<(PathBuf, PathBuf), FileError> {
    // Canonicalize workspace_root first for consistent comparison
    let ws_canon = std::fs::canonicalize(workspace_root).map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            FileError::NotFound(workspace_root.to_path_buf())
        } else {
            FileError::Io(e)
        }
    })?;

    let candidate = if user_path.is_absolute() {
        user_path.to_path_buf()
    } else {
        ws_canon.join(user_path)
    };

    // Normalize . and ..
    let normalized = normalize(&candidate);

    let resolved = if normalized.exists() {
        std::fs::canonicalize(&normalized).map_err(FileError::Io)?
    } else {
        normalized
    };

    if !resolved.starts_with(&ws_canon) {
        return Err(FileError::EscapeAttempt);
    }

    Ok((resolved, ws_canon))
}

/// Normalize . and .. components without touching the filesystem.
fn normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            std::path::Component::ParentDir => {
                out.pop();
            }
            std::path::Component::CurDir => {}
            other => out.push(other),
        }
    }
    out
}

/// Validate that a path component is a safe file name.
fn validate_name(name: &str) -> Result<(), FileError> {
    if name.is_empty()
        || name.contains('/')
        || name.contains('\\')
        || name == "."
        || name == ".."
    {
        return Err(FileError::InvalidFileName(name.to_string()));
    }
    Ok(())
}

/// List files and directories in `path`, sorted with directories first then alphabetically.
pub fn list(path: &Path, workspace_root: &Path) -> Result<Vec<FileEntry>, FileError> {
    let (resolved, ws) = resolve(workspace_root, path)?;

    if !resolved.is_dir() {
        return Err(FileError::NotADirectory(resolved));
    }

    let mut entries: Vec<FileEntry> = Vec::new();
    for entry in std::fs::read_dir(&resolved)? {
        let entry = entry?;
        match FileEntry::from_path(&entry.path(), &ws) {
            Ok(fe) => entries.push(fe),
            Err(e) => tracing::debug!(path = %entry.path().display(), error = %e, "skipping entry"),
        }
    }

    // Sort: directories first, then by name
    entries.sort_by(|a, b| {
        if a.is_dir != b.is_dir {
            b.is_dir.cmp(&a.is_dir)
        } else {
            a.name.to_lowercase().cmp(&b.name.to_lowercase())
        }
    });

    Ok(entries)
}

/// Build a directory tree.
pub fn tree(path: &Path, depth: usize, workspace_root: &Path) -> Result<TreeNode, FileError> {
    let (resolved, ws) = resolve(workspace_root, path)?;
    let max_depth = depth.min(10); // Safety cap
    TreeNode::build(&resolved, max_depth, &ws)
}

/// Copy a file. Fails if target already exists.
pub fn copy(src: &Path, dst: &Path, workspace_root: &Path) -> Result<(), FileError> {
    let (src_resolved, ws) = resolve(workspace_root, src)?;
    let (dst_resolved, _) = resolve(&ws, dst)?;

    if !src_resolved.exists() {
        return Err(FileError::NotFound(src_resolved));
    }
    if src_resolved.is_dir() {
        return Err(FileError::NotAFile(src_resolved));
    }
    if dst_resolved.exists() {
        return Err(FileError::CopyTargetExists(dst_resolved));
    }

    // Create parent directories
    if let Some(parent) = dst_resolved.parent() {
        std::fs::create_dir_all(parent)?;
    }

    std::fs::copy(&src_resolved, &dst_resolved)?;
    Ok(())
}

/// Rename/move a file or empty directory. Fails if target exists.
pub fn rename(src: &Path, dst: &Path, workspace_root: &Path) -> Result<(), FileError> {
    let (src_resolved, ws) = resolve(workspace_root, src)?;
    let (dst_resolved, _) = resolve(&ws, dst)?;

    if !src_resolved.exists() {
        return Err(FileError::NotFound(src_resolved));
    }
    if dst_resolved.exists() {
        return Err(FileError::AlreadyExists(dst_resolved));
    }

    if let Some(parent) = dst_resolved.parent() {
        std::fs::create_dir_all(parent)?;
    }

    std::fs::rename(&src_resolved, &dst_resolved)?;
    Ok(())
}

/// Delete a file or empty directory. Refuses to delete non-empty directories.
pub fn delete(path: &Path, workspace_root: &Path) -> Result<(), FileError> {
    let (resolved, _) = resolve(workspace_root, path)?;

    if !resolved.exists() {
        return Err(FileError::NotFound(resolved));
    }

    if resolved.is_dir() {
        let is_empty = std::fs::read_dir(&resolved)
            .map(|mut it| it.next().is_none())
            .unwrap_or(false);
        if !is_empty {
            return Err(FileError::DirectoryNotEmpty(resolved));
        }
        std::fs::remove_dir(&resolved)?;
    } else {
        std::fs::remove_file(&resolved)?;
    }

    Ok(())
}

/// Create a directory, including parent directories if needed.
/// Fails if the path already exists as a file.
pub fn mkdir(path: &Path, workspace_root: &Path) -> Result<(), FileError> {
    let ws_canon = std::fs::canonicalize(workspace_root)?;
    let target = if path.is_absolute() {
        path.to_path_buf()
    } else {
        ws_canon.join(path)
    };
    let target = normalize(&target);

    if !target.starts_with(&ws_canon) {
        return Err(FileError::EscapeAttempt);
    }

    if target.exists() {
        if target.is_dir() {
            Ok(())
        } else {
            return Err(FileError::AlreadyExists(target));
        }
    } else {
        std::fs::create_dir_all(&target)?;
        Ok(())
    }
}

/// Get file info.
pub fn info(path: &Path, workspace_root: &Path) -> Result<FileEntry, FileError> {
    let (resolved, ws) = resolve(workspace_root, path)?;
    FileEntry::from_path(&resolved, &ws)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn test_list_basic() {
        let dir = tempfile::tempdir().unwrap();
        let ws = std::fs::canonicalize(dir.path()).unwrap();
        fs::write(ws.join("b.txt"), b"").unwrap();
        fs::write(ws.join("a.txt"), b"").unwrap();
        let sub = ws.join("sub");
        fs::create_dir(&sub).unwrap();

        let entries = list(&ws, &ws).unwrap();
        assert_eq!(entries.len(), 3);
        // sub should be first (dir), then a.txt, b.txt alphabetically
        assert!(entries[0].is_dir);
        assert_eq!(entries[0].name, "sub");
        assert!(!entries[1].is_dir);
        assert_eq!(entries[1].name, "a.txt");
    }

    #[test]
    fn test_list_not_a_directory() {
        let dir = tempfile::tempdir().unwrap();
        let ws = std::fs::canonicalize(dir.path()).unwrap();
        fs::write(ws.join("f.txt"), b"").unwrap();
        let err = list(&ws.join("f.txt"), &ws).unwrap_err();
        assert!(matches!(err, FileError::NotADirectory(_)));
    }

    #[test]
    fn test_copy_basic() {
        let dir = tempfile::tempdir().unwrap();
        let ws = std::fs::canonicalize(dir.path()).unwrap();
        fs::write(ws.join("src.txt"), b"hello").unwrap();
        copy(&ws.join("src.txt"), &ws.join("dst.txt"), &ws).unwrap();
        assert!(ws.join("dst.txt").exists());
        assert_eq!(fs::read_to_string(ws.join("dst.txt")).unwrap(), "hello");
    }

    #[test]
    fn test_copy_target_exists() {
        let dir = tempfile::tempdir().unwrap();
        let ws = std::fs::canonicalize(dir.path()).unwrap();
        fs::write(ws.join("src.txt"), b"hello").unwrap();
        fs::write(ws.join("dst.txt"), b"existing").unwrap();
        let err = copy(&ws.join("src.txt"), &ws.join("dst.txt"), &ws).unwrap_err();
        assert!(matches!(err, FileError::CopyTargetExists(_)));
    }

    #[test]
    fn test_rename_basic() {
        let dir = tempfile::tempdir().unwrap();
        let ws = std::fs::canonicalize(dir.path()).unwrap();
        fs::write(ws.join("old.txt"), b"data").unwrap();
        rename(&ws.join("old.txt"), &ws.join("new.txt"), &ws).unwrap();
        assert!(!ws.join("old.txt").exists());
        assert!(ws.join("new.txt").exists());
    }

    #[test]
    fn test_delete_file() {
        let dir = tempfile::tempdir().unwrap();
        let ws = std::fs::canonicalize(dir.path()).unwrap();
        fs::write(ws.join("f.txt"), b"data").unwrap();
        delete(&ws.join("f.txt"), &ws).unwrap();
        assert!(!ws.join("f.txt").exists());
    }

    #[test]
    fn test_delete_non_empty_dir() {
        let dir = tempfile::tempdir().unwrap();
        let ws = std::fs::canonicalize(dir.path()).unwrap();
        let sub = ws.join("sub");
        fs::create_dir(&sub).unwrap();
        fs::write(sub.join("f.txt"), b"data").unwrap();
        let err = delete(&sub, &ws).unwrap_err();
        assert!(matches!(err, FileError::DirectoryNotEmpty(_)));
    }

    #[test]
    fn test_delete_empty_dir() {
        let dir = tempfile::tempdir().unwrap();
        let ws = std::fs::canonicalize(dir.path()).unwrap();
        let sub = ws.join("sub");
        fs::create_dir(&sub).unwrap();
        delete(&sub, &ws).unwrap();
        assert!(!sub.exists());
    }

    #[test]
    fn test_delete_not_found() {
        let dir = tempfile::tempdir().unwrap();
        let ws = std::fs::canonicalize(dir.path()).unwrap();
        let err = delete(&ws.join("nonexistent"), &ws).unwrap_err();
        assert!(matches!(err, FileError::NotFound(_)));
    }

    #[test]
    fn test_mkdir_basic() {
        let dir = tempfile::tempdir().unwrap();
        let ws = std::fs::canonicalize(dir.path()).unwrap();
        mkdir(&ws.join("new_dir"), &ws).unwrap();
        assert!(ws.join("new_dir").is_dir());
    }

    #[test]
    fn test_mkdir_with_parents() {
        let dir = tempfile::tempdir().unwrap();
        let ws = std::fs::canonicalize(dir.path()).unwrap();
        mkdir(&ws.join("a").join("b").join("c"), &ws).unwrap();
        assert!(ws.join("a").join("b").join("c").is_dir());
    }

    #[test]
    fn test_mkdir_already_exists() {
        let dir = tempfile::tempdir().unwrap();
        let ws = std::fs::canonicalize(dir.path()).unwrap();
        let sub = ws.join("sub");
        fs::create_dir(&sub).unwrap();
        // Should succeed (no-op) since it already exists as a directory
        mkdir(&sub, &ws).unwrap();
    }

    #[test]
    fn test_info_basic() {
        let dir = tempfile::tempdir().unwrap();
        let ws = std::fs::canonicalize(dir.path()).unwrap();
        fs::write(ws.join("f.txt"), b"info").unwrap();
        let entry = info(&ws.join("f.txt"), &ws).unwrap();
        assert_eq!(entry.name, "f.txt");
        assert_eq!(entry.size, 4);
    }

    #[test]
    fn test_info_not_found() {
        let dir = tempfile::tempdir().unwrap();
        let ws = std::fs::canonicalize(dir.path()).unwrap();
        let err = info(&ws.join("nonexistent"), &ws).unwrap_err();
        assert!(matches!(err, FileError::NotFound(_)));
    }

    #[test]
    fn test_resolve_escape_attempt() {
        let dir = tempfile::tempdir().unwrap();
        let ws = std::fs::canonicalize(dir.path()).unwrap();
        let err = list(&PathBuf::from("../../../etc"), &ws).unwrap_err();
        assert!(matches!(err, FileError::EscapeAttempt));
    }

    #[test]
    fn test_tree_with_depth() {
        let dir = tempfile::tempdir().unwrap();
        let ws = std::fs::canonicalize(dir.path()).unwrap();
        let a = ws.join("a");
        let b = a.join("b");
        fs::create_dir_all(&b).unwrap();
        fs::write(b.join("f.txt"), b"x").unwrap();

        let t = tree(&ws, 1, &ws).unwrap();
        assert_eq!(t.children.len(), 1);
        assert!(t.children[0].children.is_empty());

        let t2 = tree(&ws, 3, &ws).unwrap();
        assert_eq!(t2.children.len(), 1);
        assert_eq!(t2.children[0].children.len(), 1);
    }
}
