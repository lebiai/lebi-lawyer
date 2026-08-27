use std::path::{Path, PathBuf};
use std::sync::Mutex;

use rusqlite::{Connection, OpenFlags};

use crate::error::{CorpusError, Result};
use crate::models::PackMeta;
use crate::query::{self, SearchOpts};
use crate::{ArticleBrief, ArticleDetail, ArticleHit, LawSummary};

/// Thread-safe handle to a read-only law corpus database.
pub struct LawCorpus {
    path: PathBuf,
    conn: Mutex<Connection>,
}

impl LawCorpus {
    /// Open an existing corpus SQLite file (immutable / read-only).
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref().to_path_buf();
        if !path.is_file() {
            return Err(CorpusError::Unavailable(format!(
                "corpus file missing: {}",
                path.display()
            )));
        }
        let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX;
        let conn = Connection::open_with_flags(&path, flags)?;
        // Fail fast if schema is wrong
        let _: i64 = conn.query_row("SELECT COUNT(*) FROM laws", [], |r| r.get(0))?;
        Ok(Self {
            path,
            conn: Mutex::new(conn),
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn meta(&self) -> Result<PackMeta> {
        let conn = self.lock()?;
        query::read_meta(&conn)
    }

    pub fn search(&self, opts: &SearchOpts) -> Result<Vec<ArticleHit>> {
        let conn = self.lock()?;
        query::search_articles(&conn, opts)
    }

    pub fn get_article_by_id(&self, article_id: &str) -> Result<ArticleDetail> {
        let conn = self.lock()?;
        query::get_article_by_id(&conn, article_id)
    }

    /// Resolve by law title (substring match, prefers exact) + article label
    /// (e.g. "第一条" or "第五百七十七条").
    pub fn get_article_by_ref(&self, law_title: &str, article_label: &str) -> Result<ArticleDetail> {
        let conn = self.lock()?;
        query::get_article_by_ref(&conn, law_title, article_label)
    }

    pub fn list_laws(
        &self,
        category: Option<&str>,
        title_query: Option<&str>,
        limit: usize,
    ) -> Result<Vec<LawSummary>> {
        let conn = self.lock()?;
        query::list_laws(&conn, category, title_query, limit)
    }

    /// List articles under one law (ordered by seq). For browse UI.
    pub fn list_articles(
        &self,
        law_id: &str,
        limit: usize,
        offset: usize,
    ) -> Result<Vec<ArticleBrief>> {
        let conn = self.lock()?;
        query::list_articles(&conn, law_id, limit, offset)
    }

    pub fn get_law(&self, law_id: &str) -> Result<LawSummary> {
        let conn = self.lock()?;
        query::get_law(&conn, law_id)
    }

    fn lock(&self) -> Result<std::sync::MutexGuard<'_, Connection>> {
        self.conn
            .lock()
            .map_err(|e| CorpusError::Unavailable(format!("corpus lock poisoned: {e}")))
    }
}
