//! Filesystem-backed template store.
//!
//! Layout:
//! ```text
//! <root>/
//!   <template-name>.SKILL.md
//! ```
//!
//! Uses the same YAML frontmatter format as skills (`hermes-store`).
//! Templates are `.SKILL.md` files so they can reuse the existing
//! frontmatter parsing infrastructure.

use std::path::{Path, PathBuf};

use hermes_store::{FrontmatterDoc, read_doc, write_doc_atomic};

use crate::error::TemplateError;
use crate::template::{Template, TemplateFrontmatter};
use crate::validate::validate_name;

const TEMPLATE_EXT: &str = ".SKILL.md";

/// Persistent template store trait.
pub trait TemplateStore: Send + Sync {
    fn list(&self, category: Option<&str>) -> Result<Vec<Template>, TemplateError>;
    fn search(&self, keyword: &str) -> Result<Vec<Template>, TemplateError>;
    fn get(&self, name: &str) -> Result<Option<Template>, TemplateError>;
    fn put(&self, template: &Template) -> Result<PathBuf, TemplateError>;
    fn delete(&self, name: &str) -> Result<bool, TemplateError>;
}

/// Filesystem implementation.
pub struct FsTemplateStore {
    user_root: PathBuf,
    project_root: Option<PathBuf>,
}

impl FsTemplateStore {
    /// Create a new store with the given user root.
    pub fn new(user_root: PathBuf, project_root: Option<PathBuf>) -> Self {
        Self {
            user_root,
            project_root,
        }
    }

    /// Standard locations: `~/.small-rust-hermes/templates` (user).
    pub fn standard() -> Result<Self, TemplateError> {
        let home = dirs::home_dir()
            .ok_or_else(|| TemplateError::Io {
                path: PathBuf::from("~"),
                source: std::io::Error::new(std::io::ErrorKind::NotFound, "cannot resolve $HOME"),
            })?;
        Ok(Self::new(
            hermes_core::data_path("templates"),
            None,
        ))
    }

    /// Initialize default templates if the store is empty.
    pub fn init_defaults(&self) -> Result<(), TemplateError> {
        if !self.user_root.exists() || self.list(None)?.is_empty() {
            std::fs::create_dir_all(&self.user_root).map_err(|e| TemplateError::Io {
                path: self.user_root.clone(),
                source: e,
            })?;
            let defaults: &[(&str, &str)] = &[
                ("weekly_report", include_str!("./defaults/weekly_report.md")),
                ("meeting_notes", include_str!("./defaults/meeting_notes.md")),
                ("project_summary", include_str!("./defaults/project_summary.md")),
            ];
            for (name, content) in defaults {
                let doc: FrontmatterDoc<TemplateFrontmatter> =
                    hermes_store::parse_doc_str::<TemplateFrontmatter>(name, content).map_err(|e| {
                        TemplateError::Validation(format!("default template {name}: {e}"))
                    })?;
                let template = Template {
                    frontmatter: doc.frontmatter,
                    body: doc.body,
                    source: self.user_root.join(format!("{}{}", name, TEMPLATE_EXT)),
                };
                self.put(&template)?;
            }
        }
        Ok(())
    }

    fn path_for(&self, name: &str) -> Result<PathBuf, TemplateError> {
        validate_name(name)?;
        Ok(self.user_root.join(format!("{}{}", name, TEMPLATE_EXT)))
    }

    fn project_path_for(&self, name: &str) -> Option<PathBuf> {
        self.project_root
            .as_ref()
            .map(|r| r.join(format!("{}{}", name, TEMPLATE_EXT)))
    }

    fn load_one(path: &Path) -> Result<Template, TemplateError> {
        let doc: FrontmatterDoc<TemplateFrontmatter> = read_doc(path)?;
        Ok(Template {
            frontmatter: doc.frontmatter,
            body: doc.body,
            source: path.to_path_buf(),
        })
    }

    fn list_dir(root: &Path) -> Result<Vec<Template>, TemplateError> {
        if !root.exists() {
            return Ok(Vec::new());
        }
        let mut out = Vec::new();
        let entries = std::fs::read_dir(root).map_err(|e| TemplateError::Io {
            path: root.to_path_buf(),
            source: e,
        })?;
        for entry in entries {
            let entry = entry.map_err(|e| TemplateError::Io {
                path: root.to_path_buf(),
                source: e,
            })?;
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) != Some("md")
                && !path.to_string_lossy().ends_with(TEMPLATE_EXT)
            {
                continue;
            }
            match Self::load_one(&path) {
                Ok(t) => out.push(t),
                Err(e) => tracing::warn!(path = %path.display(), error = %e, "skipping malformed template"),
            }
        }
        Ok(out)
    }
}

impl TemplateStore for FsTemplateStore {
    fn list(&self, category: Option<&str>) -> Result<Vec<Template>, TemplateError> {
        let mut templates = Self::list_dir(&self.user_root)?;

        // Add project-scoped templates (override user with same name)
        if let Some(proj_root) = &self.project_root {
            let proj = Self::list_dir(proj_root)?;
            let proj_names: std::collections::HashSet<String> =
                proj.iter().map(|t| t.name().to_string()).collect();
            templates.retain(|t| !proj_names.contains(t.name()));
            templates.extend(proj);
        }

        if let Some(cat) = category {
            let cat_lower = cat.to_lowercase();
            templates.retain(|t| {
                t.category().to_lowercase() == cat_lower
                    || t.frontmatter.tags.iter().any(|tag| tag.to_lowercase() == cat_lower)
                    || t.name().to_lowercase().contains(&cat_lower)
            });
        }

        templates.sort_by(|a, b| a.name().cmp(b.name()));
        Ok(templates)
    }

    fn search(&self, keyword: &str) -> Result<Vec<Template>, TemplateError> {
        let all = self.list(None)?;
        let kw = keyword.to_lowercase();

        let mut results: Vec<Template> = Vec::new();

        for t in all {
            let name = t.name().to_lowercase();
            let category = t.category().to_lowercase();
            let desc = t.frontmatter.description.to_lowercase();

            if name == kw || name.contains(&kw)
                || category.contains(&kw) || kw.contains(&category)
                || desc.contains(&kw)
                || t.frontmatter.tags.iter().any(|tag| tag.to_lowercase().contains(&kw))
            {
                results.push(t);
            }
        }

        Ok(results)
    }

    fn get(&self, name: &str) -> Result<Option<Template>, TemplateError> {
        // Check project first (override)
        if let Some(proj_path) = self.project_path_for(name) {
            if proj_path.exists() {
                return Ok(Some(Self::load_one(&proj_path)?));
            }
        }
        let path = self.path_for(name)?;
        if path.exists() {
            Ok(Some(Self::load_one(&path)?))
        } else {
            Ok(None)
        }
    }

    fn put(&self, template: &Template) -> Result<PathBuf, TemplateError> {
        let path = self.path_for(template.name())?;

        // Validate before writing
        crate::validate::validate(&template)?;

        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| TemplateError::Io {
                path: parent.to_path_buf(),
                source: e,
            })?;
        }

        let doc = FrontmatterDoc {
            frontmatter: template.frontmatter.clone(),
            body: template.body.clone(),
        };
        write_doc_atomic(&path, &doc)?;
        Ok(path)
    }

    fn delete(&self, name: &str) -> Result<bool, TemplateError> {
        let path = self.path_for(name)?;
        if path.exists() {
            std::fs::remove_file(&path).map_err(|e| TemplateError::Io {
                path: path.clone(),
                source: e,
            })?;
            Ok(true)
        } else {
            Ok(false)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_yaml::Mapping;

    fn make_template(name: &str, category: &str, body: &str) -> Template {
        Template {
            frontmatter: TemplateFrontmatter {
                name: name.to_string(),
                description: format!("Template {name}"),
                category: category.to_string(),
                tags: vec![],
                variables: vec![],
                version: None,
                author: None,
                always_active: false,
                extra: Mapping::new(),
            },
            body: body.to_string(),
            source: PathBuf::new(),
        }
    }

    #[test]
    fn test_put_get_delete() {
        let dir = tempfile::tempdir().unwrap();
        let store = FsTemplateStore::new(dir.path().to_path_buf(), None);

        let t = make_template("test-template", "article", "Hello world!");
        let path = store.put(&t).unwrap();
        assert!(path.exists());
        assert!(path.to_string_lossy().ends_with("test-template.SKILL.md"));

        let loaded = store.get("test-template").unwrap().expect("should exist");
        assert_eq!(loaded.name(), "test-template");
        assert_eq!(loaded.body, "Hello world!");

        assert!(store.delete("test-template").unwrap());
        assert!(store.get("test-template").unwrap().is_none());
        assert!(!store.delete("test-template").unwrap());
    }

    #[test]
    fn test_list_by_category() {
        let dir = tempfile::tempdir().unwrap();
        let store = FsTemplateStore::new(dir.path().to_path_buf(), None);

        store.put(&make_template("weekly", "report", "body")).unwrap();
        store.put(&make_template("blog", "article", "body")).unwrap();
        store.put(&make_template("memo", "report", "body")).unwrap();

        let all = store.list(None).unwrap();
        assert_eq!(all.len(), 3);

        let reports = store.list(Some("report")).unwrap();
        assert_eq!(reports.len(), 2);
    }

    #[test]
    fn test_search() {
        let dir = tempfile::tempdir().unwrap();
        let store = FsTemplateStore::new(dir.path().to_path_buf(), None);

        store.put(&make_template("weekly-report", "report", "body")).unwrap();
        store.put(&make_template("blog-post", "article", "body")).unwrap();

        let results = store.search("weekly").unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].name(), "weekly-report");
    }

    #[test]
    fn test_rejects_bad_names() {
        let dir = tempfile::tempdir().unwrap();
        let store = FsTemplateStore::new(dir.path().to_path_buf(), None);

        for bad in &["../etc", "a/b", "", ".hidden", "with space"] {
            let t = make_template(bad, "test", "body");
            let err = store.put(&t).unwrap_err();
            assert!(
                matches!(&err, TemplateError::InvalidName(_)),
                "name {bad:?} should be rejected, got {err:?}"
            );
        }
    }

    #[test]
    fn test_empty_store_returns_empty_list() {
        let dir = tempfile::tempdir().unwrap();
        let store = FsTemplateStore::new(dir.path().join("nonexistent"), None);
        assert!(store.list(None).unwrap().is_empty());
    }

    #[test]
    fn test_get_nonexistent() {
        let dir = tempfile::tempdir().unwrap();
        let store = FsTemplateStore::new(dir.path().to_path_buf(), None);
        assert!(store.get("nonexistent").unwrap().is_none());
    }

    #[test]
    fn test_delete_nonexistent() {
        let dir = tempfile::tempdir().unwrap();
        let store = FsTemplateStore::new(dir.path().to_path_buf(), None);
        assert!(!store.delete("nonexistent").unwrap());
    }
}
