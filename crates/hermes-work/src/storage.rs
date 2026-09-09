//! Storage contract (document item 24): Truth / Derived / Index / Cache.
//!
//! Layout under the product data root (`~/.lebi-superlawyer/`):
//! ```text
//! lebi.db                 # domain source of truth (legacy filename work.db is renamed on open)
//! knowledge.db            # reusable knowledge — physically separate
//! law-corpus/             # legal infrastructure — physically separate
//! materials/original|extracted|derived|thumbnails
//! indexes/fts|vector
//! cache/context|case|legal
//! ```

use std::path::{Path, PathBuf};

use crate::db::Result;

pub const LAYER_SOT: &str = "sot";
pub const LAYER_DERIVED: &str = "derived";
pub const LAYER_INDEX: &str = "index";
pub const LAYER_CACHE: &str = "cache";

#[derive(Debug, Clone)]
pub struct StorageLayout {
    pub root: PathBuf,
}

/// Domain SQLite path. Spec name is `lebi.db`; older installs used `work.db`.
pub fn resolve_domain_db_path(data_root: impl AsRef<Path>) -> PathBuf {
    let root = data_root.as_ref();
    let lebi = root.join("lebi.db");
    if lebi.exists() {
        return lebi;
    }
    let old = root.join("work.db");
    if old.exists() {
        if std::fs::rename(&old, &lebi).is_ok() {
            for suf in ["-wal", "-shm"] {
                let from = root.join(format!("work.db{suf}"));
                if from.exists() {
                    let _ = std::fs::rename(&from, root.join(format!("lebi.db{suf}")));
                }
            }
        } else {
            return old;
        }
    }
    lebi
}

impl StorageLayout {
    pub fn from_data_root(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    pub fn from_db_path(db: &Path) -> Self {
        Self {
            root: db
                .parent()
                .map(Path::to_path_buf)
                .unwrap_or_else(|| PathBuf::from(".")),
        }
    }

    pub fn ensure(&self) -> Result<()> {
        for p in [
            self.materials_original(),
            self.materials_extracted(),
            self.materials_derived(),
            self.materials_thumbnails(),
            self.indexes_fts(),
            self.indexes_vector(),
            self.cache_context(),
            self.cache_case(),
            self.cache_legal(),
            self.root.join("exports"),
        ] {
            std::fs::create_dir_all(&p)?;
        }
        Ok(())
    }

    pub fn materials_original(&self) -> PathBuf {
        self.root.join("materials").join("original")
    }
    pub fn materials_extracted(&self) -> PathBuf {
        self.root.join("materials").join("extracted")
    }
    pub fn materials_derived(&self) -> PathBuf {
        self.root.join("materials").join("derived")
    }
    pub fn materials_thumbnails(&self) -> PathBuf {
        self.root.join("materials").join("thumbnails")
    }
    pub fn indexes_fts(&self) -> PathBuf {
        self.root.join("indexes").join("fts")
    }
    pub fn indexes_vector(&self) -> PathBuf {
        self.root.join("indexes").join("vector")
    }
    pub fn cache_context(&self) -> PathBuf {
        self.root.join("cache").join("context")
    }
    pub fn cache_case(&self) -> PathBuf {
        self.root.join("cache").join("case")
    }
    pub fn cache_legal(&self) -> PathBuf {
        self.root.join("cache").join("legal")
    }

    pub fn original_file(&self, material_id: &str, ext: &str) -> PathBuf {
        let ext = ext.trim_start_matches('.');
        if ext.is_empty() {
            self.materials_original().join(material_id)
        } else {
            self.materials_original()
                .join(format!("{material_id}.{ext}"))
        }
    }

    pub fn original_rel(material_id: &str, ext: &str) -> String {
        let ext = ext.trim_start_matches('.');
        if ext.is_empty() {
            format!("materials/original/{material_id}")
        } else {
            format!("materials/original/{material_id}.{ext}")
        }
    }

    pub fn extracted_rel(material_id: &str) -> String {
        format!("materials/extracted/{material_id}.txt")
    }

    pub fn extracted_file(&self, material_id: &str) -> PathBuf {
        self.materials_extracted()
            .join(format!("{material_id}.txt"))
    }

    pub fn vector_rel(id: &str) -> String {
        format!("indexes/vector/{id}.bin")
    }

    pub fn write_original(&self, material_id: &str, ext: &str, bytes: &[u8]) -> Result<PathBuf> {
        self.ensure()?;
        let dest = self.original_file(material_id, ext);
        if let Some(parent) = dest.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&dest, bytes)?;
        Ok(dest)
    }

    pub fn write_extracted(&self, material_id: &str, text: &str) -> Result<PathBuf> {
        self.ensure()?;
        let dest = self.extracted_file(material_id);
        std::fs::write(&dest, text)?;
        Ok(dest)
    }

    /// Mirror a SoT blob into the lawyer workspace so convert/read still work.
    pub fn mirror_to_workspace(&self, workspace: &Path, rel: &str, bytes: &[u8]) -> Result<PathBuf> {
        let dest = workspace.join(rel);
        if let Some(parent) = dest.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&dest, bytes)?;
        Ok(dest)
    }
}

pub fn ext_of(name: &str) -> String {
    Path::new(name)
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_creates_contract_dirs() {
        let dir = tempfile::tempdir().unwrap();
        let lay = StorageLayout::from_data_root(dir.path());
        lay.ensure().unwrap();
        assert!(lay.materials_original().is_dir());
        assert!(lay.materials_extracted().is_dir());
        assert!(lay.indexes_fts().is_dir());
        assert!(lay.indexes_vector().is_dir());
        assert!(lay.cache_context().is_dir());
        assert!(lay.cache_case().is_dir());
        assert!(lay.cache_legal().is_dir());
        let p = lay.write_original("mat_x", "pdf", b"%PDF").unwrap();
        assert!(p.ends_with("materials/original/mat_x.pdf"));
        assert_eq!(
            StorageLayout::original_rel("mat_x", "pdf"),
            "materials/original/mat_x.pdf"
        );
    }

    #[test]
    fn work_db_renames_to_lebi_db() {
        let dir = tempfile::tempdir().unwrap();
        let old = dir.path().join("work.db");
        std::fs::write(&old, b"sqlite").unwrap();
        let got = resolve_domain_db_path(dir.path());
        assert_eq!(got.file_name().unwrap(), "lebi.db");
        assert!(got.exists());
        assert!(!old.exists());
        let again = resolve_domain_db_path(dir.path());
        assert_eq!(again, got);
    }
}
