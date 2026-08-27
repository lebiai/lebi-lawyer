use serde::{Deserialize, Serialize};

/// Pack metadata from `meta` table / MANIFEST.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackMeta {
    pub pack_version: String,
    pub name: String,
    pub law_count: u64,
    pub article_count: u64,
    pub built_at: String,
}

/// Compact FTS / search hit (tool layer may truncate snippet further).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArticleHit {
    pub article_id: String,
    pub law_id: String,
    pub law_title: String,
    pub category: String,
    pub article_label: String,
    /// Full article body is available via get; search returns a short snippet.
    pub snippet: String,
    pub char_count: i64,
}

/// Full article + parent law metadata (R1: no truncation at storage/API).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArticleDetail {
    pub article_id: String,
    pub law_id: String,
    pub law_title: String,
    pub category: String,
    pub article_label: String,
    pub content: String,
    pub doc_number: String,
    pub promulgate_date: String,
    pub seq: i64,
    /// Laws cited by this law (cites_law edges from parent law).
    pub cites: Vec<RelatedLaw>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RelatedLaw {
    pub law_id: String,
    pub title: String,
    pub category: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LawSummary {
    pub law_id: String,
    pub title: String,
    pub category: String,
    pub doc_number: String,
    pub promulgate_date: String,
    pub article_count: i64,
}

/// Compact article row for browse UI (not full body).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArticleBrief {
    pub article_id: String,
    pub law_id: String,
    pub article_label: String,
    pub seq: i64,
    pub char_count: i64,
    /// Short preview of content (UI only; full text via get).
    pub preview: String,
}
