//! hermes-templates: Writing template engine.
//!
//! Provides:
//! - Template data model with YAML frontmatter and Markdown body
//! - Filesystem-backed template store (`FsTemplateStore`)
//! - Template validation (names, variables, select options)
//! - Variable substitution rendering with warnings
//! - Built-in default templates

pub mod error;
pub mod render;
pub mod store;
pub mod template;
pub mod validate;

pub use error::TemplateError;
pub use store::{FsTemplateStore, TemplateStore};
pub use template::{RenderedDoc, Template, TemplateFrontmatter, TemplateVariable, VarType};
pub use validate::validate;


/// Initialize the default template store with standard paths.
/// This is the main entry point for loading templates.
pub fn init_template_store() -> Result<FsTemplateStore, TemplateError> {
    let store = FsTemplateStore::standard()?;
    store.init_defaults()?;
    Ok(store)
}
