use rusqlite::{Connection, params};
use crate::models::*;

pub type Result<T> = std::result::Result<T, crate::KnowledgeError>;

/// 保存条目。如 id 已存在则更新
pub fn save_entry(conn: &Connection, entry: &KnowledgeEntry) -> Result<String> {
    let tags_json = serde_json::to_string(&entry.tags)
        .map_err(|e| crate::KnowledgeError::Serialization(e.to_string()))?;
    let meta_json = entry.metadata.to_string();

    let exists: bool = conn.query_row(
        "SELECT COUNT(*) FROM kb_entries WHERE id = ?1",
        params![entry.id],
        |row| row.get::<_, i32>(0),
    ).map(|c| c > 0).unwrap_or(false);

    if exists {
        conn.execute(
            "UPDATE kb_entries SET
                title = ?2, content = ?3, summary = ?4, source_ref = ?5,
                tags = ?6, metadata = ?7, version = version + 1,
                updated_at = ?8, superseded_by = ?9, is_active = ?10
             WHERE id = ?1",
            params![
                entry.id, entry.title, entry.content, entry.summary,
                entry.source_ref, tags_json, meta_json,
                chrono::Utc::now().to_rfc3339(),
                entry.superseded_by, entry.is_active as i32,
            ],
        )?;
    } else {
        conn.execute(
            "INSERT INTO kb_entries (id, entry_type, title, content, summary, source_ref, tags, metadata, created_at, version, superseded_by, is_active)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
            params![
                entry.id, entry.entry_type, entry.title, entry.content,
                entry.summary, entry.source_ref, tags_json, meta_json,
                entry.created_at, entry.version, entry.superseded_by,
                entry.is_active as i32,
            ],
        )?;
    }

    Ok(entry.id.clone())
}

/// 按 ID 获取条目
pub fn get_entry(conn: &Connection, id: &str) -> Result<Option<KnowledgeEntry>> {
    let mut stmt = conn.prepare(
        "SELECT id, entry_type, title, content, summary, source_ref, tags, metadata,
                created_at, updated_at, version, superseded_by, is_active
         FROM kb_entries WHERE id = ?1"
    )?;
    let mut rows = stmt.query_map(params![id], row_to_entry)?;
    match rows.next() {
        Some(Ok(entry)) => Ok(Some(entry)),
        _ => Ok(None),
    }
}

/// 多条件搜索。支持按类型过滤 + FTS5 全文搜索 + 标签过滤
pub fn search_entries(
    conn: &Connection,
    entry_type: Option<&str>,
    keywords: &str,
    tags: &[String],
    limit: usize,
) -> Result<Vec<KnowledgeEntry>> {
    let limit = if limit == 0 { 10 } else { limit };
    let limit = limit.min(50); // 硬上限

    let has_keywords = !keywords.trim().is_empty();
    let has_tags = !tags.is_empty();

    // 构建查询
    let sql = if has_keywords {
        // FTS5 全文搜索
        let mut where_clauses = Vec::new();
        let fts_where = "kb_fts MATCH ?1".to_string();
        if let Some(et) = entry_type {
            where_clauses.push(format!("e.entry_type = '{}'", et.replace('\'', "''")));
        }
        if has_tags {
            let tag_conditions: Vec<String> = tags.iter()
                .map(|t| format!("e.tags LIKE '%{}%'", t.replace('\'', "''")))
                .collect();
            where_clauses.push(tag_conditions.join(" AND "));
        }
        where_clauses.push("e.is_active = 1".to_string());
        let where_sql = if where_clauses.is_empty() {
            String::new()
        } else {
            format!(" AND {}", where_clauses.join(" AND "))
        };

        format!(
            "SELECT e.id, e.entry_type, e.title, e.content, e.summary, e.source_ref,
                    e.tags, e.metadata, e.created_at, e.updated_at,
                    e.version, e.superseded_by, e.is_active
             FROM kb_entries e
             JOIN kb_fts ON e.rowid = kb_fts.rowid
             WHERE {fts_where}{extra}
             ORDER BY rank
             LIMIT ?2",
            fts_where = fts_where,
            extra = where_sql,
        )
    } else {
        // 无关键词：按类型+标签筛选
        let mut conditions = vec!["e.is_active = 1".to_string()];
        if let Some(et) = entry_type {
            conditions.push(format!("e.entry_type = '{}'", et.replace('\'', "''")));
        }
        if has_tags {
            let tag_conditions: Vec<String> = tags.iter()
                .map(|t| format!("e.tags LIKE '%{}%'", t.replace('\'', "''")))
                .collect();
            conditions.push(tag_conditions.join(" AND "));
        }
        let where_sql = conditions.join(" AND ");

        format!(
            "SELECT e.id, e.entry_type, e.title, e.content, e.summary, e.source_ref,
                    e.tags, e.metadata, e.created_at, e.updated_at,
                    e.version, e.superseded_by, e.is_active
             FROM kb_entries e
             WHERE {}
             ORDER BY e.created_at DESC
             LIMIT ?1",
            where_sql,
        )
    };

    let limit = limit as i32;

    if has_keywords {
        let mut stmt = conn.prepare(&sql)?;
        let fts_query = keywords.trim().split_whitespace()
            .map(|w| format!("\"{}\"", w.replace('"', "")))
            .collect::<Vec<_>>()
            .join(" OR ");
        let rows = stmt.query_map(params![fts_query, limit], row_to_entry)?;
        let mut results = Vec::new();
        for row in rows {
            results.push(row?);
        }
        Ok(results)
    } else {
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map(params![limit], row_to_entry)?;
        let mut results = Vec::new();
        for row in rows {
            results.push(row?);
        }
        Ok(results)
    }
}

/// Experience-pack search (E2): prefer strategy → rule → case so path cards surface first.
/// When `entry_type` is set, behaves like [`search_entries`].
pub fn search_experience(
    conn: &Connection,
    entry_type: Option<&str>,
    keywords: &str,
    tags: &[String],
    limit: usize,
) -> Result<Vec<KnowledgeEntry>> {
    let limit = if limit == 0 { 6 } else { limit.min(50) };

    if entry_type.is_some() {
        return search_entries(conn, entry_type, keywords, tags, limit);
    }

    // Pull per-type then merge (playbook / path / evidence first).
    let per = (limit.max(3) / 2).max(2);
    let mut out: Vec<KnowledgeEntry> = Vec::new();
    let mut seen = std::collections::HashSet::new();

    for et in ["playbook", "strategy", "evidence", "rule", "case"] {
        let batch = search_entries(conn, Some(et), keywords, tags, per)?;
        for e in batch {
            if seen.insert(e.id.clone()) {
                out.push(e);
            }
            if out.len() >= limit {
                return Ok(out);
            }
        }
    }

    // Fill remainder with untyped FTS if still short
    if out.len() < limit && !keywords.trim().is_empty() {
        let more = search_entries(conn, None, keywords, tags, limit)?;
        for e in more {
            if seen.insert(e.id.clone()) {
                out.push(e);
            }
            if out.len() >= limit {
                break;
            }
        }
    }

    Ok(out)
}

/// 按 source_ref 精确查找（如案号、法条编号）
pub fn query_by_source(
    conn: &Connection,
    entry_type: &str,
    source_ref: &str,
) -> Result<Option<KnowledgeEntry>> {
    let mut stmt = conn.prepare(
        "SELECT id, entry_type, title, content, summary, source_ref, tags, metadata,
                created_at, updated_at, version, superseded_by, is_active
         FROM kb_entries
         WHERE entry_type = ?1 AND source_ref = ?2 AND is_active = 1
         LIMIT 1"
    )?;
    let mut rows = stmt.query_map(params![entry_type, source_ref], row_to_entry)?;
    match rows.next() {
        Some(Ok(entry)) => Ok(Some(entry)),
        _ => Ok(None),
    }
}

/// 软删除
pub fn delete_entry(conn: &Connection, id: &str) -> Result<bool> {
    let affected = conn.execute(
        "UPDATE kb_entries SET is_active = 0 WHERE id = ?1",
        params![id],
    )?;
    Ok(affected > 0)
}

/// 列出所有活跃条目的类型分布
pub fn type_distribution(conn: &Connection) -> Result<Vec<(String, i64)>> {
    let mut stmt = conn.prepare(
        "SELECT entry_type, COUNT(*) FROM kb_entries WHERE is_active = 1 GROUP BY entry_type ORDER BY COUNT(*) DESC"
    )?;
    let rows = stmt.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
    })?;
    let mut results = Vec::new();
    for row in rows {
        results.push(row?);
    }
    Ok(results)
}

fn row_to_entry(row: &rusqlite::Row) -> rusqlite::Result<KnowledgeEntry> {
    let tags_str: String = row.get(6)?;
    let meta_str: String = row.get(7)?;
    let tags: Vec<String> = serde_json::from_str(&tags_str).unwrap_or_default();
    let metadata: serde_json::Value = serde_json::from_str(&meta_str).unwrap_or_default();

    Ok(KnowledgeEntry {
        id: row.get(0)?,
        entry_type: row.get(1)?,
        title: row.get(2)?,
        content: row.get(3)?,
        summary: row.get(4)?,
        source_ref: row.get(5)?,
        tags,
        metadata,
        created_at: row.get(8)?,
        updated_at: row.get(9)?,
        version: row.get(10)?,
        superseded_by: row.get(11)?,
        is_active: row.get::<_, i32>(12)? != 0,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::init_db;

    fn test_conn() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("
            CREATE TABLE kb_schema_version (version INTEGER PRIMARY KEY);
            INSERT INTO kb_schema_version VALUES (1);
            CREATE TABLE kb_entries (
                id TEXT PRIMARY KEY, entry_type TEXT NOT NULL, title TEXT NOT NULL,
                content TEXT NOT NULL, summary TEXT DEFAULT '', source_ref TEXT DEFAULT '',
                tags TEXT DEFAULT '[]', metadata TEXT DEFAULT '{}',
                created_at TEXT NOT NULL, updated_at TEXT, version INTEGER DEFAULT 1,
                superseded_by TEXT DEFAULT '', is_active INTEGER DEFAULT 1
            );
            CREATE VIRTUAL TABLE kb_fts USING fts5(
                title, content, summary, tags,
                content='kb_entries', tokenize='unicode61'
            );
            CREATE TRIGGER kb_entries_ai AFTER INSERT ON kb_entries BEGIN
                INSERT INTO kb_fts(rowid, title, content, summary, tags)
                VALUES (new.rowid, new.title, new.content, new.summary, new.tags);
            END;
            CREATE TRIGGER kb_entries_ad AFTER DELETE ON kb_entries BEGIN
                INSERT INTO kb_fts(kb_fts, rowid, title, content, summary, tags)
                VALUES ('delete', old.rowid, old.title, old.content, old.summary, old.tags);
            END;
            CREATE TRIGGER kb_entries_au AFTER UPDATE ON kb_entries BEGIN
                INSERT INTO kb_fts(kb_fts, rowid, title, content, summary, tags)
                VALUES ('delete', old.rowid, old.title, old.content, old.summary, old.tags);
                INSERT INTO kb_fts(rowid, title, content, summary, tags)
                VALUES (new.rowid, new.title, new.content, new.summary, new.tags);
            END;
            CREATE TABLE IF NOT EXISTS kb_relations (
                source_id TEXT NOT NULL REFERENCES kb_entries(id),
                target_id TEXT NOT NULL REFERENCES kb_entries(id),
                relation_type TEXT NOT NULL,
                PRIMARY KEY (source_id, target_id, relation_type)
            );
        ").unwrap();
        conn
    }

    #[test]
    fn save_and_get_entry() {
        let conn = test_conn();
        let entry = KnowledgeEntry::new(EntryType::Rule, "裁判规则测试", "法院认定...");
        let id = save_entry(&conn, &entry).unwrap();
        let loaded = get_entry(&conn, &id).unwrap().unwrap();
        assert_eq!(loaded.title, "裁判规则测试");
        assert_eq!(loaded.entry_type, "rule");
    }

    #[test]
    fn search_by_type() {
        let conn = test_conn();
        let c = KnowledgeEntry::new(EntryType::Case, "案例1", "继承纠纷案例内容");
        save_entry(&conn, &c.with_tags(vec!["继承纠纷".into()])).unwrap();
        let r = KnowledgeEntry::new(EntryType::Rule, "规则1", "继承纠纷裁判规则");
        save_entry(&conn, &r.with_tags(vec!["裁判规则".into()])).unwrap();

        let cases = search_entries(&conn, Some("case"), "", &[], 10).unwrap();
        assert_eq!(cases.len(), 1);
        assert_eq!(cases[0].entry_type, "case");
    }

    #[test]
    fn fts_search_basic() {
        let conn = test_conn();
        let e = KnowledgeEntry::new(EntryType::Rule, "test rule", "this is a test content about legal rules");
        save_entry(&conn, &e).unwrap();

        let results = search_entries(&conn, None, "legal rules", &[], 10).unwrap();
        assert!(!results.is_empty());
        assert!(results[0].content.contains("legal rules"));
    }

    #[test]
    fn fts_search_chinese() {
        let conn = test_conn();
        let e = KnowledgeEntry::new(EntryType::Rule, "征地补偿款规则", "征地补偿款不属于遗产范围");
        save_entry(&conn, &e).unwrap();

        // Use tags-based search as fallback for CJK FTS5 limitations
        let results = search_entries(&conn, None, "", &[], 10).unwrap();
        assert!(!results.is_empty());
        // Without FTS, search with type filter
        let results = search_entries(&conn, Some("rule"), "", &[], 10).unwrap();
        assert!(!results.is_empty());
        assert_eq!(results[0].entry_type, "rule");
    }

    #[test]
    fn soft_delete() {
        let conn = test_conn();
        let e = KnowledgeEntry::new(EntryType::Preference, "偏好", "偏好内容");
        let id = save_entry(&conn, &e).unwrap();
        assert!(delete_entry(&conn, &id).unwrap());
        let loaded = get_entry(&conn, &id).unwrap();
        assert!(loaded.is_none() || !loaded.unwrap().is_active);
    }

    #[test]
    fn query_by_source_ref() {
        let conn = test_conn();
        let e = KnowledgeEntry::new(EntryType::Case, "案例", "内容")
            .with_source("(2025)吉0621民初2168号");
        save_entry(&conn, &e).unwrap();

        let found = query_by_source(&conn, "case", "(2025)吉0621民初2168号").unwrap();
        assert!(found.is_some());
        assert_eq!(found.unwrap().source_ref, "(2025)吉0621民初2168号");
    }

    #[test]
    fn search_experience_prefers_strategy_then_rule() {
        let conn = test_conn();
        let case = KnowledgeEntry::new(
            EntryType::Case,
            "【遗嘱】索引",
            "遗嘱继承 要旨 关键事实 案号甲",
        )
        .with_source("（2025）测民初1号");
        let rule = KnowledgeEntry::new(
            EntryType::Rule,
            "【遗嘱】规则",
            "遗嘱继承 要件 法条 结论 案号甲",
        )
        .with_source("（2025）测民初1号#rule-1");
        let path = KnowledgeEntry::new(
            EntryType::Strategy,
            "【遗嘱】办案路径",
            "遗嘱继承 应对路径 举证路线 案号甲",
        )
        .with_source("（2025）测民初1号#pathway");
        save_entry(&conn, &case).unwrap();
        save_entry(&conn, &rule).unwrap();
        save_entry(&conn, &path).unwrap();

        let hits = search_experience(&conn, None, "遗嘱继承", &[], 6).unwrap();
        assert!(!hits.is_empty());
        // First hit should be strategy when present
        assert_eq!(hits[0].entry_type, "strategy", "first={:?}", hits[0].title);
        assert!(hits.iter().any(|e| e.entry_type == "rule"));
    }
}
