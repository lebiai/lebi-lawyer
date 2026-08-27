//! Workspace path safety: resolve + validate that a path stays inside the
//! workspace root.

use std::path::{Path, PathBuf};

use hermes_core::{Error, Result};

/// Resolve `user_path` relative to `workspace`, then verify it stays
/// inside the workspace boundary.
///
/// Returns the **canonical** absolute path when the file exists, or a
/// **normalized** absolute path when it doesn't — callers should canonicalize
/// again after creating the file if they need the true resolved path.
///
/// # Safety
///
/// Callers must **not** interleave syscalls between calling `resolve` and
/// performing the actual file operation. Always call `resolve` immediately
/// before `write`/`read`/`edit` to minimise the TOCTOU window.
pub fn resolve(workspace: &Path, user_path: &str) -> Result<PathBuf> {
    let candidate = if Path::new(user_path).is_absolute() {
        PathBuf::from(user_path)
    } else {
        workspace.join(user_path)
    };

    // Step 1: Normalize without touching the filesystem (resolve .. / .).
    let normalized = normalize_path(&candidate);

    // Step 2: Get the workspace canonical root.
    let ws_canon = dunce_canonicalize(workspace)?;

    // Step 3: If the file exists, return the canonical form for
    // unambiguous identity.
    if normalized.exists() {
        let norm_canon = dunce_canonicalize(&normalized)?;
        if !norm_canon.starts_with(&ws_canon) {
            return Err(Error::ToolHost(format!(
                "path escapes workspace: {user_path} resolves to {} which is outside {}",
                norm_canon.display(),
                workspace.display()
            )));
        }
        return Ok(norm_canon);
    }

    // Step 4: File doesn't exist yet. Canonicalize the deepest existing
    // ancestor and verify it stays inside the workspace.
    let parent = normalized
        .parent()
        .ok_or_else(|| Error::ToolHost("path has no parent".into()))?;
    let anchor = if parent.exists() {
        dunce_canonicalize(parent)?
    } else {
        // Walk up until we find something that exists.
        let mut ancestor = parent.to_path_buf();
        while !ancestor.exists() {
            ancestor = ancestor
                .parent()
                .map(|p| p.to_path_buf())
                .unwrap_or_else(|| PathBuf::from("/"));
        }
        dunce_canonicalize(&ancestor)?
    };

    if !anchor.starts_with(&ws_canon) {
        return Err(Error::ToolHost(format!(
            "path escapes workspace: {user_path} is outside {}",
            workspace.display()
        )));
    }
    Ok(normalized)
}

/// Like `std::fs::canonicalize` but doesn't fail on macOS `/tmp` → `/private/tmp`.
fn dunce_canonicalize(p: &Path) -> Result<PathBuf> {
    std::fs::canonicalize(p).map_err(|e| {
        Error::ToolHost(format!("cannot canonicalize {}: {e}", p.display()))
    })
}

/// Normalize `..` and `.` components without touching the filesystem.
fn normalize_path(path: &Path) -> PathBuf {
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

/// Join workspace + user_path and normalize.
pub fn normalize_join(workspace: &Path, user_path: &str) -> PathBuf {
    normalize_path(&workspace.join(user_path))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relative_path_resolves_inside() {
        let ws = tempfile::tempdir().unwrap();
        std::fs::write(ws.path().join("a.txt"), b"").unwrap();
        let p = resolve(ws.path(), "a.txt").unwrap();
        assert!(p.starts_with(std::fs::canonicalize(ws.path()).unwrap()));
    }

    #[test]
    fn dotdot_escape_rejected() {
        let ws = tempfile::tempdir().unwrap();
        let err = resolve(ws.path(), "../../../etc/passwd").unwrap_err();
        assert!(err.to_string().contains("escapes workspace"));
    }

    #[test]
    fn absolute_inside_workspace_ok() {
        let ws = tempfile::tempdir().unwrap();
        std::fs::write(ws.path().join("b.txt"), b"").unwrap();
        let abs = ws.path().join("b.txt").to_string_lossy().to_string();
        let p = resolve(ws.path(), &abs).unwrap();
        assert!(p.exists());
    }

    #[test]
    fn absolute_outside_workspace_rejected() {
        let ws = tempfile::tempdir().unwrap();
        let err = resolve(ws.path(), "/etc/passwd").unwrap_err();
        assert!(err.to_string().contains("escapes workspace"));
    }
}
