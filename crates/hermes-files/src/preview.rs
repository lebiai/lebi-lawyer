//! File preview: text content, image metadata, binary summary.

use std::path::Path;

use serde::Serialize;

use crate::entry::FileEntry;
use crate::error::FileError;

const DEFAULT_MAX_LINES: usize = 200;
const DEFAULT_MAX_BYTES: u64 = 1_048_576; // 1 MB

#[derive(Debug, Clone, Serialize, PartialEq)]
pub enum PreviewType {
    Text,
    ImageMetadata,
    BinaryMetadata,
    Unsupported,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FilePreview {
    pub entry: FileEntry,
    pub preview_type: PreviewType,
    pub content: String,
    pub truncated: bool,
}

/// Generate a preview for a file.
///
/// - Text files (MIME text/*, .md, .rs, .py, etc.): return first N lines.
/// - Image files (.png, .jpg, .gif, .svg): return image metadata.
/// - Other binary files: return file metadata summary.
/// - Non-existent files: NotFound error.
pub fn preview(path: &Path, workspace_root: &Path) -> Result<FilePreview, FileError> {
    let ws_canon = std::fs::canonicalize(workspace_root).map_err(FileError::Io)?;
    let resolved = if path.is_absolute() {
        path.to_path_buf()
    } else {
        ws_canon.join(path)
    };
    let normalized = normalize_path(&resolved);

    if !normalized.exists() {
        return Err(FileError::NotFound(normalized));
    }

    // Verify workspace boundary
    let resolved_canon = if normalized.is_symlink() {
        normalized.clone()
    } else {
        std::fs::canonicalize(&normalized).unwrap_or(normalized.clone())
    };
    if !resolved_canon.starts_with(&ws_canon) {
        return Err(FileError::EscapeAttempt);
    }

    let entry = FileEntry::from_path(&normalized, &ws_canon)?;

    if entry.is_dir {
        // Directory preview: list contents summary
        let entries = std::fs::read_dir(&normalized)
            .map_err(FileError::Io)?;
        let mut count = 0u32;
        let mut dirs = 0u32;
        for e in entries {
            if let Ok(e) = e {
                count += 1;
                if e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                    dirs += 1;
                }
            }
        }
        return Ok(FilePreview {
            entry,
            preview_type: PreviewType::Text,
            content: format!("Directory with {} items ({} directories, {} files)", count, dirs, count - dirs),
            truncated: false,
        });
    }

    if is_image_file(&entry.extension) {
        let size_kb = entry.size as f64 / 1024.0;
        let dims = format!("{:.1} KB image ({})", size_kb, entry.mime_type);
        return Ok(FilePreview {
            entry,
            preview_type: PreviewType::ImageMetadata,
            content: dims,
            truncated: false,
        });
    }

    if is_text_file(&entry.mime_type, &entry.extension) {
        let metadata = std::fs::metadata(&normalized).map_err(FileError::Io)?;
        if metadata.len() > DEFAULT_MAX_BYTES {
            // For large text files, just show size
            let size_kb = entry.size as f64 / 1024.0;
            return Ok(FilePreview {
                entry,
                preview_type: PreviewType::Text,
                content: format!("File too large to preview ({:.1} KB). Use search or read with offset/limit.", size_kb),
                truncated: true,
            });
        }

        let content = std::fs::read_to_string(&normalized).map_err(FileError::Io)?;
        let lines: Vec<&str> = content.lines().collect();
        let truncated = lines.len() > DEFAULT_MAX_LINES;

        let preview_content = if truncated {
            let mut out = String::new();
            for line in lines.iter().take(DEFAULT_MAX_LINES) {
                out.push_str(line);
                out.push('\n');
            }
            out.push_str(&format!(
                "\n... ({} more lines, {} total)\n",
                lines.len() - DEFAULT_MAX_LINES,
                lines.len()
            ));
            out
        } else {
            content
        };

        return Ok(FilePreview {
            entry,
            preview_type: PreviewType::Text,
            content: preview_content,
            truncated,
        });
    }

    // Fallback: binary metadata
    let size_kb = entry.size as f64 / 1024.0;
    let name = entry.name.clone();
    let mime = entry.mime_type.clone();
    Ok(FilePreview {
        entry,
        preview_type: PreviewType::BinaryMetadata,
        content: format!(
            "Binary file: {}\nSize: {:.1} KB\nMIME: {}",
            name, size_kb, mime
        ),
        truncated: false,
    })
}

fn normalize_path(path: &Path) -> std::path::PathBuf {
    let mut out = std::path::PathBuf::new();
    for component in path.components() {
        match component {
            std::path::Component::ParentDir => { out.pop(); }
            std::path::Component::CurDir => {}
            other => out.push(other),
        }
    }
    out
}

fn is_image_file(ext: &str) -> bool {
    matches!(ext, "png" | "jpg" | "jpeg" | "gif" | "bmp" | "webp" | "svg" | "ico" | "tiff" | "tif")
}

fn is_text_file(mime: &str, ext: &str) -> bool {
    if mime.starts_with("text/") {
        return true;
    }
    matches!(
        ext,
        "md"
            | "rs"
            | "py"
            | "js"
            | "ts"
            | "json"
            | "yaml"
            | "yml"
            | "toml"
            | "xml"
            | "html"
            | "htm"
            | "css"
            | "scss"
            | "less"
            | "sh"
            | "bash"
            | "zsh"
            | "txt"
            | "csv"
            | "tsv"
            | "env"
            | "ini"
            | "cfg"
            | "conf"
            | "log"
            | "sql"
            | "go"
            | "java"
            | "kt"
            | "swift"
            | "c"
            | "h"
            | "cpp"
            | "hpp"
            | "rust"
            | "lock"
            | "gradle"
            | "properties"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn test_preview_text_file() {
        let dir = tempfile::tempdir().unwrap();
        let ws = std::fs::canonicalize(dir.path()).unwrap();
        let content = "line1\nline2\nline3\n";
        fs::write(ws.join("test.txt"), content).unwrap();
        let p = preview(&ws.join("test.txt"), &ws).unwrap();
        assert_eq!(p.preview_type, PreviewType::Text);
        assert_eq!(p.content, content);
        assert!(!p.truncated);
    }

    #[test]
    fn test_preview_text_file_truncated() {
        let dir = tempfile::tempdir().unwrap();
        let ws = std::fs::canonicalize(dir.path()).unwrap();
        let mut content = String::new();
        for i in 0..300 {
            content.push_str(&format!("line {}\n", i));
        }
        fs::write(ws.join("long.txt"), content).unwrap();
        let p = preview(&ws.join("long.txt"), &ws).unwrap();
        assert_eq!(p.preview_type, PreviewType::Text);
        assert!(p.truncated);
        assert!(p.content.contains("more lines"));
    }

    #[test]
    fn test_preview_image() {
        let dir = tempfile::tempdir().unwrap();
        let ws = std::fs::canonicalize(dir.path()).unwrap();
        fs::write(ws.join("photo.png"), b"fake png data").unwrap();
        let p = preview(&ws.join("photo.png"), &ws).unwrap();
        assert_eq!(p.preview_type, PreviewType::ImageMetadata);
    }

    #[test]
    fn test_preview_binary() {
        let dir = tempfile::tempdir().unwrap();
        let ws = std::fs::canonicalize(dir.path()).unwrap();
        fs::write(ws.join("data.bin"), vec![0u8; 100]).unwrap();
        let p = preview(&ws.join("data.bin"), &ws).unwrap();
        assert_eq!(p.preview_type, PreviewType::BinaryMetadata);
    }

    #[test]
    fn test_preview_not_found() {
        let dir = tempfile::tempdir().unwrap();
        let ws = std::fs::canonicalize(dir.path()).unwrap();
        let err = preview(&ws.join("nonexistent"), &ws).unwrap_err();
        assert!(matches!(err, FileError::NotFound(_)));
    }

    #[test]
    fn test_preview_directory() {
        let dir = tempfile::tempdir().unwrap();
        let ws = std::fs::canonicalize(dir.path()).unwrap();
        let sub = ws.join("subdir");
        fs::create_dir(&sub).unwrap();
        fs::write(sub.join("a.txt"), b"a").unwrap();
        let p = preview(&sub, &ws).unwrap();
        assert_eq!(p.preview_type, PreviewType::Text);
        assert!(p.content.contains("items"));
    }
}
