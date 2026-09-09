//! Product data directory — **乐彼AI-超级律师** (LEBI-superlawyer).
//!
//! Default: `~/.lebi-superlawyer` (isolated from generic Hermes `~/.small-rust-hermes`).
//! Override: `HERMES_DATA_DIR`.
//!
//! One-time migration: copy from previous product dir `~/.lebi-law` and from
//! lawyer-looking data in the legacy shared dir, rewrite `config.toml`
//! workspace paths, then **strip lawyer-only artefacts from the legacy dir**
//! so generic Hermes no longer lists lawyer skills/KB.

use std::path::{Path, PathBuf};

/// User-facing Chinese product name (window, export folder, identity).
pub const PRODUCT_NAME_ZH: &str = "乐彼AI-超级律师";
/// User-facing English product name.
pub const PRODUCT_NAME_EN: &str = "LEBI-superlawyer";

pub const ENV_DATA_DIR: &str = "HERMES_DATA_DIR";
pub const DEFAULT_DATA_DIRNAME: &str = ".lebi-superlawyer";
/// Previous product data dir (2026 律师版 slug). Migrated once into DEFAULT.
pub const PREVIOUS_DATA_DIRNAME: &str = ".lebi-law";
pub const LEGACY_DATA_DIRNAME: &str = ".small-rust-hermes";

/// Skill directory names that belong to the lawyer product pack (not generic Hermes).
pub const LAWYER_SKILL_NAMES: &[&str] = &[
    "case-analysis",
    "contract-review",
    "legal-memo",
    "litigation-strategy",
    "regulation-check",
];

/// Top-level entries under the data root that are lawyer-product specific.
pub const LAWYER_TOP_LEVEL: &[&str] = &[
    "law-corpus",
    "knowledge.db",
    "knowledge.db-shm",
    "knowledge.db-wal",
    "work.db",
    "work.db-shm",
    "work.db-wal",
    "lebi.db",
    "lebi.db-shm",
    "lebi.db-wal",
    "identity.yaml",
    "file-templates",
    "templates",
    "industry-skills",
];

pub fn project_data_dirname() -> &'static str {
    DEFAULT_DATA_DIRNAME
}

pub fn data_root() -> PathBuf {
    if let Ok(raw) = std::env::var(ENV_DATA_DIR) {
        let trimmed = raw.trim();
        if !trimmed.is_empty() {
            return PathBuf::from(trimmed);
        }
    }
    dirs::home_dir()
        .map(|h| h.join(DEFAULT_DATA_DIRNAME))
        .unwrap_or_else(|| PathBuf::from(DEFAULT_DATA_DIRNAME))
}

pub fn data_path(component: impl AsRef<Path>) -> PathBuf {
    data_root().join(component)
}

pub fn ensure_data_root() -> std::io::Result<PathBuf> {
    let root = data_root();
    std::fs::create_dir_all(&root)?;
    Ok(root)
}

fn using_default_data_root() -> bool {
    std::env::var(ENV_DATA_DIR)
        .ok()
        .map(|s| s.trim().is_empty())
        .unwrap_or(true)
}

fn dest_already_has_data(root: &Path) -> bool {
    root.join("config.toml").is_file() || root.join("knowledge.db").is_file()
}

/// Copy `from` → `root` once. Does not overwrite an already-populated dest.
fn migrate_copy_once(from: &Path, root: &Path, marker_name: &str, ok_msg: &str) {
    let marker = root.join(marker_name);
    if marker.exists() {
        return;
    }
    if !from.is_dir() {
        return;
    }
    if dest_already_has_data(root) {
        let _ = std::fs::write(
            &marker,
            format!(
                "skipped copy from {} at {}: dest already has data\n",
                from.display(),
                chrono::Utc::now().to_rfc3339()
            ),
        );
        eprintln!(
            "[lebi] 发现 {}，但 {} 已有数据，未覆盖。需要时可手动合并。",
            from.display(),
            root.display()
        );
        return;
    }
    if let Err(e) = copy_dir_recursive(from, root) {
        eprintln!(
            "[lebi] 警告：无法从 {} 迁移到 {}: {e}",
            from.display(),
            root.display()
        );
        return;
    }
    let _ = std::fs::write(
        &marker,
        format!(
            "copied from {} at {}\n",
            from.display(),
            chrono::Utc::now().to_rfc3339()
        ),
    );
    eprintln!("[lebi] {ok_msg}");
}

/// Full isolation pass: migrate previous product dir + legacy Hermes,
/// fix config, strip lawyer leftovers from generic Hermes.
/// Safe to call on every startup (no-ops when already done).
pub fn maybe_migrate_from_legacy() {
    let root = data_root();
    let Some(home) = dirs::home_dir() else {
        return;
    };

    if using_default_data_root() {
        migrate_copy_once(
            &home.join(PREVIOUS_DATA_DIRNAME),
            &root,
            ".migrated-from-lebi-law",
            "已将数据从 ~/.lebi-law 复制到 ~/.lebi-superlawyer",
        );
    }

    let legacy = home.join(LEGACY_DATA_DIRNAME);
    let hermes_marker = root.join(".migrated-from-small-rust-hermes");
    if !hermes_marker.exists() && legacy.is_dir() {
        let looks_lawyer = legacy.join("law-corpus").exists()
            || legacy.join("knowledge.db").exists()
            || legacy.join("skills").join("case-analysis").exists()
            || legacy.join("identity.yaml").exists();
        if looks_lawyer {
            migrate_copy_once(
                &legacy,
                &root,
                ".migrated-from-small-rust-hermes",
                "已将律师数据从 ~/.small-rust-hermes 复制到当前数据目录",
            );
        }
    }

    rewrite_config_workspace(&root);

    if legacy.is_dir() {
        match strip_lawyer_from_legacy(&legacy) {
            Ok(0) => {}
            Ok(n) => eprintln!(
                "[lebi] 已从通用数据目录移走 {n} 项律师专属内容 → {}",
                legacy.join("_quarantine_lawyer").display()
            ),
            Err(e) => eprintln!("[lebi] 清理通用目录律师内容时警告: {e}"),
        }
    }
}

/// Point `config.toml` `[workspace].root` at `{data_root}/workspace`.
fn rewrite_config_workspace(root: &Path) {
    let cfg_path = root.join("config.toml");
    if !cfg_path.exists() {
        return;
    }
    let Ok(raw) = std::fs::read_to_string(&cfg_path) else {
        return;
    };
    let ws = root.join("workspace");
    let _ = std::fs::create_dir_all(&ws);
    let ws_str = ws.to_string_lossy().replace('\\', "\\\\");

    // Prefer toml_edit if available — keep it simple with line-oriented rewrite
    // for the common generated config shape.
    let mut out = String::new();
    let mut in_workspace = false;
    let mut replaced_root = false;
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            in_workspace = trimmed == "[workspace]";
        }
        if in_workspace && trimmed.starts_with("root") && trimmed.contains('=') {
            out.push_str(&format!("root = \"{ws_str}\"\n"));
            replaced_root = true;
            continue;
        }
        out.push_str(line);
        out.push('\n');
    }
    if !replaced_root {
        // Append workspace section
        if !raw.contains("[workspace]") {
            out.push_str("\n[workspace]\n");
            out.push_str(&format!("root = \"{ws_str}\"\n"));
        }
    }
    let _ = std::fs::write(&cfg_path, out);
}

/// Move lawyer-only skills/files out of the legacy (generic) data dir.
fn strip_lawyer_from_legacy(legacy: &Path) -> std::io::Result<usize> {
    let quarantine = legacy.join("_quarantine_lawyer");
    let mut n = 0usize;

    for name in LAWYER_TOP_LEVEL {
        let from = legacy.join(name);
        if from.exists() {
            let to = quarantine.join(name);
            move_path(&from, &to)?;
            n += 1;
        }
    }

    let skills = legacy.join("skills");
    if skills.is_dir() {
        for name in LAWYER_SKILL_NAMES {
            let from = skills.join(name);
            if from.exists() {
                let to = quarantine.join("skills").join(name);
                move_path(&from, &to)?;
                n += 1;
            }
        }
    }

    // Lawyer chat history is hard to filter by content; leave sessions in place
    // unless a full sessions dir was only used for law — user can delete later.
    // Moving entire sessions would also wipe any non-law chats.

    if n > 0 {
        let _ = std::fs::write(
            quarantine.join("README.txt"),
            "Lawyer-only data moved out of ~/.small-rust-hermes so generic Hermes stays clean.\n\
             Canonical product data lives in ~/.lebi-superlawyer.\n\
             Safe to delete this folder after confirming 乐彼AI-超级律师 works.\n",
        );
    }
    Ok(n)
}

fn move_path(from: &Path, to: &Path) -> std::io::Result<()> {
    if let Some(parent) = to.parent() {
        std::fs::create_dir_all(parent)?;
    }
    if to.exists() {
        if to.is_dir() {
            std::fs::remove_dir_all(to)?;
        } else {
            std::fs::remove_file(to)?;
        }
    }
    match std::fs::rename(from, to) {
        Ok(()) => Ok(()),
        Err(_) => {
            // Cross-device fallback: copy then remove
            if from.is_dir() {
                copy_dir_recursive(from, to)?;
                std::fs::remove_dir_all(from)?;
            } else {
                std::fs::copy(from, to)?;
                std::fs::remove_file(from)?;
            }
            Ok(())
        }
    }
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dst)?;
    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        let from = entry.path();
        let to = dst.join(entry.file_name());
        if ty.is_dir() {
            copy_dir_recursive(&from, &to)?;
        } else if ty.is_file() {
            if let Some(parent) = to.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::copy(&from, &to)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;
    static ENV_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn default_is_lebi_superlawyer() {
        let _g = ENV_LOCK.lock().unwrap();
        std::env::remove_var(ENV_DATA_DIR);
        assert!(data_root().ends_with(DEFAULT_DATA_DIRNAME));
        assert_eq!(DEFAULT_DATA_DIRNAME, ".lebi-superlawyer");
        assert_eq!(PRODUCT_NAME_ZH, "乐彼AI-超级律师");
        assert_eq!(PRODUCT_NAME_EN, "LEBI-superlawyer");
    }
}
