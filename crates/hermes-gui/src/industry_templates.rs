//! 律师行业写作模板 — 编译期嵌入，启动时补齐到用户模板库。
//!
//! 与 `hermes-templates` 默认办公模板并存；按 frontmatter `name` 判重，已存在则不覆盖用户改稿。

use hermes_templates::{FsTemplateStore, Template, TemplateStore};

const LAW_TEMPLATES: &[(&str, &str)] = &[
    (
        "legal_memo",
        include_str!("../../../products/law-hermes/src/templates/legal_memo.md"),
    ),
    (
        "contract_review_report",
        include_str!("../../../products/law-hermes/src/templates/contract_review_report.md"),
    ),
    (
        "case_brief",
        include_str!("../../../products/law-hermes/src/templates/case_brief.md"),
    ),
];

/// Install missing lawyer templates into the user template store.
/// Returns number of newly written templates.
pub fn ensure_law_templates(store: &FsTemplateStore) -> usize {
    let mut n = 0;
    for (slug, content) in LAW_TEMPLATES {
        match install_one(store, slug, content) {
            Ok(true) => n += 1,
            Ok(false) => {}
            Err(e) => tracing::warn!(slug = %slug, error = %e, "律师模板安装失败"),
        }
    }
    n
}

fn install_one(store: &FsTemplateStore, slug: &str, content: &str) -> Result<bool, String> {
    let doc: hermes_store::FrontmatterDoc<hermes_templates::TemplateFrontmatter> =
        hermes_store::parse_doc_str(slug, content).map_err(|e| e.to_string())?;
    let name = doc.frontmatter.name.clone();
    if store
        .get(&name)
        .map_err(|e| e.to_string())?
        .is_some()
    {
        return Ok(false);
    }
    let template = Template {
        frontmatter: doc.frontmatter,
        body: doc.body,
        source: std::path::PathBuf::from(format!("{slug}.SKILL.md")),
    };
    store.put(&template).map_err(|e| e.to_string())?;
    tracing::info!(template = %name, "律师模板已安装");
    Ok(true)
}
