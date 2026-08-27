//! File search: by name and by content.

use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};

use serde::Serialize;

use crate::entry::FileEntry;
use crate::error::FileError;

const MAX_SCANNED: usize = 5000;
const MAX_RESULTS: usize = 50;
const MAX_CONTENT_BYTES: u64 = 1_048_576; // 1 MB

#[derive(Debug, Clone, Serialize, PartialEq)]
pub enum MatchType {
    FileName,
    Content,
    Both,
}

#[derive(Debug, Clone, Serialize)]
pub struct SearchResult {
    pub entry: FileEntry,
    pub match_context: Option<String>,
    pub match_type: MatchType,
}

/// Search files by name and/or content.
///
/// `mode.0` = search by name, `mode.1` = search by content.
pub fn search(
    root: &Path,
    keyword: &str,
    workspace_root: &Path,
    search_name: bool,
    search_content: bool,
) -> Result<Vec<SearchResult>, FileError> {
    let kw = keyword.to_lowercase();
    let mut results: Vec<SearchResult> = Vec::new();
    let scanned = AtomicUsize::new(0);

    scan_dir(root, workspace_root, &kw, search_name, search_content, &scanned, &mut results)?;

    Ok(results)
}

fn scan_dir(
    dir: &Path,
    workspace_root: &Path,
    keyword: &str,
    search_name: bool,
    search_content: bool,
    scanned: &AtomicUsize,
    results: &mut Vec<SearchResult>,
) -> Result<(), FileError> {
    if scanned.load(Ordering::Relaxed) >= MAX_SCANNED {
        return Err(FileError::SearchTooBroad(dir.to_path_buf(), MAX_SCANNED));
    }
    if results.len() >= MAX_RESULTS {
        return Ok(());
    }

    let read_dir = match std::fs::read_dir(dir) {
        Ok(r) => r,
        Err(e) => {
            tracing::debug!(path = %dir.display(), error = %e, "skipping unreadable dir");
            return Ok(());
        }
    };

    for entry in read_dir {
        if results.len() >= MAX_RESULTS {
            break;
        }
        if scanned.fetch_add(1, Ordering::Relaxed) >= MAX_SCANNED {
            return Err(FileError::SearchTooBroad(dir.to_path_buf(), MAX_SCANNED));
        }

        let entry = match entry {
            Ok(e) => e,
            Err(_) => continue,
        };

        let path = entry.path();
        let fe = match FileEntry::from_path(&path, workspace_root) {
            Ok(f) => f,
            Err(_) => continue,
        };

        let name_match = search_name && fe.name.to_lowercase().contains(keyword);

        if fe.is_dir {
            // Recurse into subdirectories
            if let Err(e) = scan_dir(&path, workspace_root, keyword, search_name, search_content, scanned, results) {
                if matches!(e, FileError::SearchTooBroad(_, _)) {
                    return Err(e);
                }
                // Skip unreadable dirs
            }
            if name_match {
                results.push(SearchResult {
                    entry: fe,
                    match_context: None,
                    match_type: MatchType::FileName,
                });
            }
            continue;
        }

        if name_match && !search_content {
            results.push(SearchResult {
                entry: fe,
                match_context: None,
                match_type: MatchType::FileName,
            });
            continue;
        }

        if search_content {
            let is_text = fe.mime_type.starts_with("text/")
                || fe.extension == "md"
                || fe.extension == "rs"
                || fe.extension == "py"
                || fe.extension == "js"
                || fe.extension == "ts"
                || fe.extension == "json"
                || fe.extension == "yaml"
                || fe.extension == "yml"
                || fe.extension == "toml"
                || fe.extension == "xml"
                || fe.extension == "html"
                || fe.extension == "css"
                || fe.extension == "sh"
                || fe.extension == "txt";

            if is_text && fe.size <= MAX_CONTENT_BYTES {
                if let Ok(content) = std::fs::read_to_string(&path) {
                    let lower = content.to_lowercase();
                    if lower.contains(keyword) {
                        let snippet = extract_snippet(&content, keyword, 80);
                        let match_type = if name_match {
                            MatchType::Both
                        } else {
                            MatchType::Content
                        };
                        results.push(SearchResult {
                            entry: fe,
                            match_context: Some(snippet),
                            match_type,
                        });
                        continue;
                    }
                }
            }
        }

        // If we get here and name matched but content search was on
        // (and didn't match content), still include filename match
        if name_match {
            results.push(SearchResult {
                entry: fe,
                match_context: None,
                match_type: MatchType::FileName,
            });
        }
    }

    Ok(())
}

/// Extract a context snippet around the first occurrence of `keyword`.
///
/// Uses char-based slicing to safely handle multi-byte UTF-8 characters
/// (e.g. Chinese, emoji), avoiding the byte-index panic that occurred when
/// slicing in the middle of a multi-byte character.
fn extract_snippet(content: &str, keyword: &str, context_chars: usize) -> String {
    let lower_content = content.to_lowercase();
    let lower_kw = keyword.to_lowercase();

    if lower_kw.is_empty() {
        return String::new();
    }

    // Collect chars for safe Unicode slicing
    let content_chars: Vec<char> = content.chars().collect();
    let kw_chars: Vec<char> = lower_kw.chars().collect();

    if content_chars.len() < kw_chars.len() {
        return String::new();
    }

    // Find keyword case-insensitively using char windows
    let pos = content_chars.windows(kw_chars.len()).position(|window| {
        window.iter().zip(kw_chars.iter()).all(|(c, kw)| {
            c.to_lowercase().next() == Some(*kw)
        })
    });

    if let Some(char_pos) = pos {
        let start_char = char_pos.saturating_sub(context_chars);
        let end_char = (char_pos + kw_chars.len() + context_chars).min(content_chars.len());

        let mut snippet = String::new();
        if start_char > 0 {
            snippet.push_str("...");
        }
        snippet.extend(&content_chars[start_char..end_char]);
        if end_char < content_chars.len() {
            snippet.push_str("...");
        }
        snippet
    } else {
        String::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn test_search_by_name() {
        let dir = tempfile::tempdir().unwrap();
        let ws = std::fs::canonicalize(dir.path()).unwrap();
        fs::write(ws.join("hello_world.txt"), b"content").unwrap();
        fs::write(ws.join("goodbye.txt"), b"other").unwrap();

        let results = search(&ws, "hello", &ws, true, false).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].entry.name, "hello_world.txt");
    }

    #[test]
    fn test_search_by_content() {
        let dir = tempfile::tempdir().unwrap();
        let ws = std::fs::canonicalize(dir.path()).unwrap();
        fs::write(ws.join("a.txt"), b"the secret password is foobar").unwrap();
        fs::write(ws.join("b.txt"), b"nothing here").unwrap();

        let results = search(&ws, "foobar", &ws, false, true).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].entry.name, "a.txt");
        assert!(results[0].match_context.is_some());
        let ctx = results[0].match_context.as_ref().unwrap();
        assert!(ctx.contains("foobar"));
    }

    #[test]
    fn test_search_both() {
        let dir = tempfile::tempdir().unwrap();
        let ws = std::fs::canonicalize(dir.path()).unwrap();
        fs::write(ws.join("foobar.txt"), b"the key is secret").unwrap();
        fs::write(ws.join("other.txt"), b"nothing about foobar here either").unwrap();

        let results = search(&ws, "foobar", &ws, true, true).unwrap();
        assert_eq!(results.len(), 2);
        // foobar.txt should match by name (Both or FileName)
        // other.txt should match by Content
    }

    #[test]
    fn test_search_recursive() {
        let dir = tempfile::tempdir().unwrap();
        let ws = std::fs::canonicalize(dir.path()).unwrap();
        let sub = ws.join("sub");
        fs::create_dir(&sub).unwrap();
        fs::write(sub.join("deep.txt"), b"findme").unwrap();

        let results = search(&ws, "findme", &ws, true, true).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].entry.name, "deep.txt");
    }

    #[test]
    fn test_search_case_insensitive() {
        let dir = tempfile::tempdir().unwrap();
        let ws = std::fs::canonicalize(dir.path()).unwrap();
        fs::write(ws.join("UPPERCASE.txt"), b"HELLO WORLD").unwrap();

        let results = search(&ws, "hello", &ws, false, true).unwrap();
        assert_eq!(results.len(), 1);

        let results2 = search(&ws, "uppercase", &ws, true, false).unwrap();
        assert_eq!(results2.len(), 1);
    }

    #[test]
    fn test_search_empty() {
        let dir = tempfile::tempdir().unwrap();
        let ws = std::fs::canonicalize(dir.path()).unwrap();
        fs::write(ws.join("a.txt"), b"hello").unwrap();

        let results = search(&ws, "nonexistent", &ws, true, true).unwrap();
        assert!(results.is_empty());
    }

    #[test]
    fn test_snippet_extraction() {
        let content = "This is a long text that contains the keyword secret somewhere in the middle of the paragraph.";
        let snippet = extract_snippet(content, "secret", 20);
        assert!(snippet.contains("secret"));
        assert!(snippet.len() <= content.len());
    }
}
