//! Read-only **法规库** corpus (national statutes / interpretations / regulations).
//!
//! Separate from user `knowledge.db`. Built offline by `scripts/build-law-corpus.py`.
//! Runtime: open SQLite (immutable), FTS search, full-article get.

mod deploy;
mod error;
mod models;
mod open;
mod query;

pub use deploy::{
    bundled_sqlite_path, ensure_deployed, ensure_deployed_with_extra, exe_relative_candidates,
    resolve_source, user_corpus_root,
};
pub use error::{CorpusError, Result};
pub use models::{ArticleBrief, ArticleDetail, ArticleHit, LawSummary, PackMeta, RelatedLaw};
pub use open::LawCorpus;
pub use query::SearchOpts;
