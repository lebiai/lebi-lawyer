//! Deploy prebuilt corpus into the user data directory (versioned, never overwrites user KB).
//!
//! Packaged apps (Phase C) ship `law-corpus.sqlite` in Tauri `$RESOURCE`
//! (macOS `Contents/Resources/`, Windows next to the exe). First launch copies
//! into `~/.small-rust-hermes/law-corpus/{pack_version}/`.

use std::fs;
use std::path::{Path, PathBuf};

use rusqlite::{Connection, OpenFlags};

use crate::error::{CorpusError, Result};

/// `~/.small-rust-hermes/law-corpus`
pub fn user_corpus_root(hermes_home: &Path) -> PathBuf {
    hermes_home.join("law-corpus")
}

/// Path baked in at compile time when the monorepo corpus exists (dev builds).
pub fn bundled_sqlite_path() -> Option<PathBuf> {
    option_env!("LAW_CORPUS_SQLITE").map(PathBuf::from)
}

/// Ensure a usable corpus file under `hermes_home/law-corpus/{version}/law-corpus.sqlite`.
///
/// Source resolution order (see [`resolve_source`]):
/// 1. Already-deployed version (upgrade if bundled source is newer)
/// 2. `HERMES_LAW_CORPUS` env
/// 3. Extra paths passed by host (e.g. Tauri `resource_dir`)
/// 4. Compile-time monorepo path (`LAW_CORPUS_SQLITE`)
/// 5. Paths relative to current executable (Tauri bundle layouts)
///
/// Returns the absolute path to the SQLite file to open.
pub fn ensure_deployed(hermes_home: &Path) -> Result<PathBuf> {
    ensure_deployed_with_extra(hermes_home, &[])
}

/// Same as [`ensure_deployed`], but also considers `extra_sources` (first existing file wins
/// among extras, after env override).
pub fn ensure_deployed_with_extra(hermes_home: &Path, extra_sources: &[PathBuf]) -> Result<PathBuf> {
    let root = user_corpus_root(hermes_home);
    fs::create_dir_all(&root)?;

    // Prefer newest already-deployed version directory.
    if let Some(existing) = find_newest_deployed(&root)? {
        // If a newer bundled source exists, upgrade.
        if let Some(src) = resolve_source(extra_sources)? {
            if let Ok(src_ver) = read_pack_version(&src) {
                if let Ok(dst_ver) = read_pack_version(&existing) {
                    if src_ver != dst_ver && version_rank(&src_ver) > version_rank(&dst_ver) {
                        let dest = deploy_copy(&src, &root, &src_ver)?;
                        write_current_pointer(&root, &src_ver)?;
                        tracing::info!(
                            from = %src.display(),
                            to = %dest.display(),
                            version = %src_ver,
                            "upgraded law corpus"
                        );
                        return Ok(dest);
                    }
                }
            }
        }
        return Ok(existing);
    }

    let src = resolve_source(extra_sources)?.ok_or_else(|| {
        CorpusError::Unavailable(
            "未找到法规库语料文件。开发环境请先运行 python3 scripts/build-law-corpus.py；\
             安装包应附带 law-corpus.sqlite（Tauri Resources）。"
                .into(),
        )
    })?;
    let ver = read_pack_version(&src).unwrap_or_else(|_| "unknown".into());
    let dest = deploy_copy(&src, &root, &ver)?;
    write_current_pointer(&root, &ver)?;
    tracing::info!(
        from = %src.display(),
        to = %dest.display(),
        version = %ver,
        "deployed law corpus"
    );
    Ok(dest)
}

/// Resolve the best available **source** corpus file (not the user deploy path).
pub fn resolve_source(extra_sources: &[PathBuf]) -> Result<Option<PathBuf>> {
    if let Ok(p) = std::env::var("HERMES_LAW_CORPUS") {
        let pb = PathBuf::from(p.trim());
        if pb.is_file() {
            return Ok(Some(pb));
        }
        tracing::warn!(
            path = %pb.display(),
            "HERMES_LAW_CORPUS set but file missing"
        );
    }

    for p in extra_sources {
        if p.is_file() {
            return Ok(Some(p.clone()));
        }
    }

    if let Some(p) = bundled_sqlite_path() {
        if p.is_file() {
            return Ok(Some(p));
        }
    }

    for cand in exe_relative_candidates() {
        if cand.is_file() {
            return Ok(Some(cand));
        }
    }

    Ok(None)
}

/// Candidate paths for a packaged / side-by-side corpus next to the running binary.
pub fn exe_relative_candidates() -> Vec<PathBuf> {
    let mut out = Vec::new();
    let Ok(exe) = std::env::current_exe() else {
        return out;
    };
    let Some(exe_dir) = exe.parent() else {
        return out;
    };

    // Windows / flat: next to exe (Tauri resource_dir ≈ exe dir)
    out.push(exe_dir.join("law-corpus.sqlite"));
    out.push(exe_dir.join("resources").join("law-corpus.sqlite"));

    // macOS app bundle: Contents/MacOS/<bin> → Contents/Resources/
    if let Some(contents) = exe_dir.parent() {
        out.push(contents.join("Resources").join("law-corpus.sqlite"));
        out.push(
            contents
                .join("Resources")
                .join("resources")
                .join("law-corpus.sqlite"),
        );
    }
    // Relative from MacOS/
    out.push(exe_dir.join("../Resources/law-corpus.sqlite"));
    out.push(exe_dir.join("../Resources/resources/law-corpus.sqlite"));

    // Linux AppImage-ish: usr/lib/<name>/ next to bin
    if let Some(usr) = exe_dir.parent() {
        if let Some(name) = exe.file_name() {
            out.push(usr.join("lib").join(name).join("law-corpus.sqlite"));
        }
    }

    // Canonicalize existing only when listing for logs; keep raw for is_file checks
    out
}

fn find_newest_deployed(root: &Path) -> Result<Option<PathBuf>> {
    // Prefer current pointer
    let current = root.join("CURRENT");
    if current.is_file() {
        if let Ok(ver) = fs::read_to_string(&current) {
            let ver = ver.trim();
            let p = root.join(ver).join("law-corpus.sqlite");
            if p.is_file() {
                return Ok(Some(p));
            }
        }
    }
    let mut best: Option<(String, PathBuf)> = None;
    if let Ok(rd) = fs::read_dir(root) {
        for ent in rd.flatten() {
            let name = ent.file_name().to_string_lossy().into_owned();
            if name == "CURRENT" {
                continue;
            }
            let p = ent.path().join("law-corpus.sqlite");
            if p.is_file() {
                match &best {
                    None => best = Some((name, p)),
                    Some((prev, _)) => {
                        if version_rank(&name) > version_rank(prev) {
                            best = Some((name, p));
                        }
                    }
                }
            }
        }
    }
    Ok(best.map(|(_, p)| p))
}

fn deploy_copy(src: &Path, root: &Path, version: &str) -> Result<PathBuf> {
    let dir = root.join(version);
    fs::create_dir_all(&dir)?;
    let dest = dir.join("law-corpus.sqlite");
    if dest.is_file() {
        // Same version already present
        return Ok(dest);
    }
    // Copy to temp then rename for atomicity
    let tmp = dir.join("law-corpus.sqlite.partial");
    if tmp.exists() {
        let _ = fs::remove_file(&tmp);
    }
    fs::copy(src, &tmp)?;
    fs::rename(&tmp, &dest)?;
    // Optional: copy MANIFEST alongside if next to source
    if let Some(parent) = src.parent() {
        for name in ["MANIFEST.json", "law-corpus-MANIFEST.json"] {
            let m = parent.join(name);
            if m.is_file() {
                let _ = fs::copy(&m, dir.join("MANIFEST.json"));
                break;
            }
        }
    }
    Ok(dest)
}

fn write_current_pointer(root: &Path, version: &str) -> Result<()> {
    fs::write(root.join("CURRENT"), version)?;
    Ok(())
}

fn read_pack_version(sqlite_path: &Path) -> Result<String> {
    let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    let conn = Connection::open_with_flags(sqlite_path, flags)?;
    let v: String = conn
        .query_row(
            "SELECT value FROM meta WHERE key = 'pack_version' LIMIT 1",
            [],
            |r| r.get(0),
        )
        .unwrap_or_else(|_| "unknown".into());
    Ok(v)
}

/// Crude version ordering: `v20260725` > `v20260701` > `unknown`.
fn version_rank(v: &str) -> u64 {
    let digits: String = v.chars().filter(|c| c.is_ascii_digit()).collect();
    digits.parse().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_rank_orders() {
        assert!(version_rank("v20260725") > version_rank("v20260101"));
        assert_eq!(version_rank("unknown"), 0);
    }

    #[test]
    fn exe_candidates_non_empty() {
        // At least one candidate path is generated when we have an exe.
        let c = exe_relative_candidates();
        assert!(!c.is_empty());
        assert!(c.iter().any(|p| p.ends_with("law-corpus.sqlite")));
    }
}
