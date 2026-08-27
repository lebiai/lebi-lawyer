use rusqlite::{params, Connection, OptionalExtension};

use crate::error::{CorpusError, Result};
use crate::models::{
    ArticleBrief, ArticleDetail, ArticleHit, LawSummary, PackMeta, RelatedLaw,
};

#[derive(Debug, Clone)]
pub struct SearchOpts {
    pub query: String,
    pub category: Option<String>,
    pub limit: usize,
}

impl Default for SearchOpts {
    fn default() -> Self {
        Self {
            query: String::new(),
            category: None,
            limit: 8,
        }
    }
}

pub fn read_meta(conn: &Connection) -> Result<PackMeta> {
    let mut map = std::collections::HashMap::<String, String>::new();
    let mut stmt = conn.prepare("SELECT key, value FROM meta")?;
    let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
    for row in rows {
        let (k, v) = row?;
        map.insert(k, v);
    }
    Ok(PackMeta {
        pack_version: map
            .get("pack_version")
            .cloned()
            .unwrap_or_else(|| "unknown".into()),
        name: map
            .get("name")
            .cloned()
            .unwrap_or_else(|| "法规库".into()),
        law_count: map
            .get("law_count")
            .and_then(|s| s.parse().ok())
            .unwrap_or(0),
        article_count: map
            .get("article_count")
            .and_then(|s| s.parse().ok())
            .unwrap_or(0),
        built_at: map.get("built_at").cloned().unwrap_or_default(),
    })
}

/// Search articles: FTS first, then LIKE fallback for short CJK queries.
pub fn search_articles(conn: &Connection, opts: &SearchOpts) -> Result<Vec<ArticleHit>> {
    let q = opts.query.trim();
    if q.is_empty() {
        return Ok(vec![]);
    }
    let limit = opts.limit.clamp(1, 30);
    let mut hits = search_fts(conn, q, opts.category.as_deref(), limit)?;
    if hits.is_empty() {
        hits = search_like(conn, q, opts.category.as_deref(), limit)?;
    }
    Ok(hits)
}

fn search_fts(
    conn: &Connection,
    query: &str,
    category: Option<&str>,
    limit: usize,
) -> Result<Vec<ArticleHit>> {
    let fts_q = build_fts_query(query);
    if fts_q.is_empty() {
        return Ok(vec![]);
    }

    // Prefer joining articles for char_count; FTS carries titles.
    let sql = if category.is_some() {
        r#"
        SELECT f.article_id, f.law_id, f.law_title, f.category, f.article_label,
               substr(f.content, 1, 160), COALESCE(a.char_count, length(f.content))
        FROM articles_fts f
        LEFT JOIN articles a ON a.id = f.article_id
        WHERE articles_fts MATCH ?1 AND f.category = ?2
        LIMIT ?3
        "#
    } else {
        r#"
        SELECT f.article_id, f.law_id, f.law_title, f.category, f.article_label,
               substr(f.content, 1, 160), COALESCE(a.char_count, length(f.content))
        FROM articles_fts f
        LEFT JOIN articles a ON a.id = f.article_id
        WHERE articles_fts MATCH ?1
        LIMIT ?2
        "#
    };

    let mut out = Vec::new();
    if let Some(cat) = category {
        let mut stmt = conn.prepare(sql)?;
        let rows = stmt.query_map(params![fts_q, cat, limit as i64], map_hit)?;
        for r in rows {
            out.push(r?);
        }
    } else {
        let mut stmt = conn.prepare(sql)?;
        let rows = stmt.query_map(params![fts_q, limit as i64], map_hit)?;
        for r in rows {
            out.push(r?);
        }
    }
    Ok(out)
}

fn search_like(
    conn: &Connection,
    query: &str,
    category: Option<&str>,
    limit: usize,
) -> Result<Vec<ArticleHit>> {
    let pattern = format!("%{query}%");
    let sql = if category.is_some() {
        r#"
        SELECT a.id, a.law_id, l.title, l.category, a.article_label,
               substr(a.content, 1, 160), a.char_count
        FROM articles a
        JOIN laws l ON l.id = a.law_id
        WHERE l.category = ?1
          AND (l.title LIKE ?2 OR a.article_label LIKE ?2 OR a.content LIKE ?2)
        ORDER BY
          CASE WHEN l.title LIKE ?2 THEN 0 ELSE 1 END,
          a.seq
        LIMIT ?3
        "#
    } else {
        r#"
        SELECT a.id, a.law_id, l.title, l.category, a.article_label,
               substr(a.content, 1, 160), a.char_count
        FROM articles a
        JOIN laws l ON l.id = a.law_id
        WHERE l.title LIKE ?1 OR a.article_label LIKE ?1 OR a.content LIKE ?1
        ORDER BY
          CASE WHEN l.title LIKE ?1 THEN 0 ELSE 1 END,
          a.seq
        LIMIT ?2
        "#
    };

    let mut out = Vec::new();
    if let Some(cat) = category {
        let mut stmt = conn.prepare(sql)?;
        let rows = stmt.query_map(params![cat, pattern, limit as i64], map_hit)?;
        for r in rows {
            out.push(r?);
        }
    } else {
        let mut stmt = conn.prepare(sql)?;
        let rows = stmt.query_map(params![pattern, limit as i64], map_hit)?;
        for r in rows {
            out.push(r?);
        }
    }
    Ok(out)
}

fn map_hit(row: &rusqlite::Row<'_>) -> rusqlite::Result<ArticleHit> {
    Ok(ArticleHit {
        article_id: row.get(0)?,
        law_id: row.get(1)?,
        law_title: row.get(2)?,
        category: row.get(3)?,
        article_label: row.get(4)?,
        snippet: row.get(5)?,
        char_count: row.get(6)?,
    })
}

/// Build a conservative FTS5 query from free text.
/// Strips FTS operators; keeps CJK/alnum runs as AND-terms.
fn build_fts_query(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || ('\u{4e00}'..='\u{9fff}').contains(&c) {
                c
            } else {
                ' '
            }
        })
        .collect();
    let parts: Vec<&str> = cleaned.split_whitespace().filter(|s| !s.is_empty()).collect();
    if parts.is_empty() {
        return String::new();
    }
    // Quote multi-char tokens to reduce false splits; single CJK still works as tokens.
    parts
        .iter()
        .map(|p| {
            if p.chars().count() >= 2 {
                format!("\"{p}\"")
            } else {
                (*p).to_string()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn get_article_by_id(conn: &Connection, article_id: &str) -> Result<ArticleDetail> {
    let id = article_id.trim();
    if id.is_empty() {
        return Err(CorpusError::NotFound("empty article_id".into()));
    }
    let row = conn
        .query_row(
            r#"
            SELECT a.id, a.law_id, l.title, l.category, a.article_label, a.content,
                   l.doc_number, l.promulgate_date, a.seq
            FROM articles a
            JOIN laws l ON l.id = a.law_id
            WHERE a.id = ?1
            "#,
            params![id],
            map_detail_row,
        )
        .optional()?;
    let mut detail = row.ok_or_else(|| CorpusError::NotFound(format!("article_id={id}")))?;
    detail.cites = cites_for_law(conn, &detail.law_id)?;
    Ok(detail)
}

pub fn get_article_by_ref(
    conn: &Connection,
    law_title: &str,
    article_label: &str,
) -> Result<ArticleDetail> {
    let title = law_title.trim();
    let label = normalize_article_label(article_label);
    if title.is_empty() || label.is_empty() {
        return Err(CorpusError::NotFound(
            "law_title and article_label required".into(),
        ));
    }

    // Prefer exact title, then LIKE.
    let law_id: Option<String> = conn
        .query_row(
            "SELECT id FROM laws WHERE title = ?1 LIMIT 1",
            params![title],
            |r| r.get(0),
        )
        .optional()?;

    let law_id = if let Some(id) = law_id {
        id
    } else {
        let pattern = format!("%{title}%");
        conn.query_row(
            r#"
            SELECT id FROM laws
            WHERE title LIKE ?1
            ORDER BY length(title) ASC
            LIMIT 1
            "#,
            params![pattern],
            |r| r.get(0),
        )
        .optional()?
        .ok_or_else(|| CorpusError::NotFound(format!("law title~{title}")))?
    };

    // Exact label, then contains (用户可能写「第577条」vs「第五百七十七条」)
    let article_id: Option<String> = conn
        .query_row(
            "SELECT id FROM articles WHERE law_id = ?1 AND article_label = ?2 LIMIT 1",
            params![&law_id, &label],
            |r| r.get(0),
        )
        .optional()?;

    let article_id = if let Some(id) = article_id {
        id
    } else {
        let pattern = format!("%{label}%");
        conn.query_row(
            r#"
            SELECT id FROM articles
            WHERE law_id = ?1 AND (article_label LIKE ?2 OR content LIKE ?2)
            ORDER BY seq ASC
            LIMIT 1
            "#,
            params![&law_id, pattern],
            |r| r.get(0),
        )
        .optional()?
        .ok_or_else(|| {
            CorpusError::NotFound(format!("article {label} under law_id={law_id}"))
        })?
    };

    get_article_by_id(conn, &article_id)
}

fn map_detail_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<ArticleDetail> {
    Ok(ArticleDetail {
        article_id: row.get(0)?,
        law_id: row.get(1)?,
        law_title: row.get(2)?,
        category: row.get(3)?,
        article_label: row.get(4)?,
        content: row.get(5)?,
        doc_number: row.get(6)?,
        promulgate_date: row.get(7)?,
        seq: row.get(8)?,
        cites: Vec::new(),
    })
}

fn cites_for_law(conn: &Connection, law_id: &str) -> Result<Vec<RelatedLaw>> {
    let mut stmt = conn.prepare(
        r#"
        SELECT l.id, l.title, l.category
        FROM relations r
        JOIN laws l ON l.id = r.target_id
        WHERE r.source_id = ?1 AND r.relation_type = 'cites_law'
        ORDER BY l.title
        LIMIT 20
        "#,
    )?;
    let rows = stmt.query_map(params![law_id], |r| {
        Ok(RelatedLaw {
            law_id: r.get(0)?,
            title: r.get(1)?,
            category: r.get(2)?,
        })
    })?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

pub fn list_laws(
    conn: &Connection,
    category: Option<&str>,
    title_query: Option<&str>,
    limit: usize,
) -> Result<Vec<LawSummary>> {
    let limit = limit.clamp(1, 100);
    let mut sql = String::from(
        "SELECT id, title, category, doc_number, promulgate_date, article_count FROM laws WHERE 1=1",
    );
    let mut binds: Vec<String> = Vec::new();
    if let Some(c) = category {
        sql.push_str(" AND category = ?");
        binds.push(c.to_string());
    }
    if let Some(q) = title_query.map(str::trim).filter(|s| !s.is_empty()) {
        sql.push_str(" AND title LIKE ?");
        binds.push(format!("%{q}%"));
    }
    sql.push_str(" ORDER BY title LIMIT ?");

    let mut stmt = conn.prepare(&sql)?;
    // Bind dynamically
    let mut params_vec: Vec<&dyn rusqlite::types::ToSql> = Vec::new();
    for b in &binds {
        params_vec.push(b);
    }
    let lim = limit as i64;
    params_vec.push(&lim);

    let rows = stmt.query_map(params_vec.as_slice(), |r| {
        Ok(LawSummary {
            law_id: r.get(0)?,
            title: r.get(1)?,
            category: r.get(2)?,
            doc_number: r.get(3)?,
            promulgate_date: r.get(4)?,
            article_count: r.get(5)?,
        })
    })?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

/// Normalize common user variants: "第1条" stays; trim spaces.
fn normalize_article_label(raw: &str) -> String {
    raw.trim()
        .replace(' ', "")
        .replace('　', "")
}

pub fn get_law(conn: &Connection, law_id: &str) -> Result<LawSummary> {
    let id = law_id.trim();
    conn.query_row(
        r#"
        SELECT id, title, category, doc_number, promulgate_date, article_count
        FROM laws WHERE id = ?1
        "#,
        params![id],
        |r| {
            Ok(LawSummary {
                law_id: r.get(0)?,
                title: r.get(1)?,
                category: r.get(2)?,
                doc_number: r.get(3)?,
                promulgate_date: r.get(4)?,
                article_count: r.get(5)?,
            })
        },
    )
    .optional()?
    .ok_or_else(|| CorpusError::NotFound(format!("law_id={id}")))
}

pub fn list_articles(
    conn: &Connection,
    law_id: &str,
    limit: usize,
    offset: usize,
) -> Result<Vec<ArticleBrief>> {
    let id = law_id.trim();
    if id.is_empty() {
        return Ok(vec![]);
    }
    let limit = limit.clamp(1, 500);
    let offset = offset.min(100_000);
    let mut stmt = conn.prepare(
        r#"
        SELECT id, law_id, article_label, seq, char_count, substr(content, 1, 100)
        FROM articles
        WHERE law_id = ?1
        ORDER BY seq ASC
        LIMIT ?2 OFFSET ?3
        "#,
    )?;
    let rows = stmt.query_map(params![id, limit as i64, offset as i64], |r| {
        Ok(ArticleBrief {
            article_id: r.get(0)?,
            law_id: r.get(1)?,
            article_label: r.get(2)?,
            seq: r.get(3)?,
            char_count: r.get(4)?,
            preview: r.get(5)?,
        })
    })?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}
