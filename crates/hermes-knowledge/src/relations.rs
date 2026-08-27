use rusqlite::{Connection, params};

use crate::models::KnowledgeRelation;

pub type Result<T> = std::result::Result<T, crate::KnowledgeError>;

/// 创建关系
pub fn add_relation(
    conn: &Connection,
    source_id: &str,
    target_id: &str,
    relation_type: &str,
) -> Result<()> {
    // 验证两个条目都存在
    let src_exists: bool = conn.query_row(
        "SELECT COUNT(*) FROM kb_entries WHERE id = ?1",
        params![source_id],
        |row| row.get::<_, i32>(0),
    ).map(|c| c > 0).unwrap_or(false);

    let tgt_exists: bool = conn.query_row(
        "SELECT COUNT(*) FROM kb_entries WHERE id = ?1",
        params![target_id],
        |row| row.get::<_, i32>(0),
    ).map(|c| c > 0).unwrap_or(false);

    if !src_exists {
        return Err(crate::KnowledgeError::NotFound(source_id.to_string()));
    }
    if !tgt_exists {
        return Err(crate::KnowledgeError::NotFound(target_id.to_string()));
    }

    conn.execute(
        "INSERT OR IGNORE INTO kb_relations (source_id, target_id, relation_type) VALUES (?1, ?2, ?3)",
        params![source_id, target_id, relation_type],
    )?;
    Ok(())
}

/// 查询一个条目的所有关系
pub fn get_relations(
    conn: &Connection,
    id: &str,
) -> Result<Vec<KnowledgeRelation>> {
    let mut stmt = conn.prepare(
        "SELECT source_id, target_id, relation_type FROM kb_relations
         WHERE source_id = ?1 OR target_id = ?1"
    )?;
    let rows = stmt.query_map(params![id], |row| {
        Ok(KnowledgeRelation {
            source_id: row.get(0)?,
            target_id: row.get(1)?,
            relation_type: row.get(2)?,
        })
    })?;
    let mut results = Vec::new();
    for row in rows {
        results.push(row?);
    }
    Ok(results)
}

/// 删除关系
pub fn delete_relation(
    conn: &Connection,
    source_id: &str,
    target_id: &str,
    relation_type: &str,
) -> Result<bool> {
    let affected = conn.execute(
        "DELETE FROM kb_relations WHERE source_id = ?1 AND target_id = ?2 AND relation_type = ?3",
        params![source_id, target_id, relation_type],
    )?;
    Ok(affected > 0)
}

/// 查询某个条目的关联条目（按类型过滤）
pub fn get_related_entries(
    conn: &Connection,
    id: &str,
    relation_type: Option<&str>,
) -> Result<Vec<(String, String)>> {
    let sql = if let Some(rt) = relation_type {
        format!(
            "SELECT e.id, e.title FROM kb_entries e
             JOIN kb_relations r ON (r.target_id = e.id OR r.source_id = e.id)
             WHERE (r.source_id = ?1 OR r.target_id = ?1)
               AND r.relation_type = '{}'
               AND e.is_active = 1
             LIMIT 20",
            rt.replace('\'', "''")
        )
    } else {
        "SELECT e.id, e.title FROM kb_entries e
         JOIN kb_relations r ON (r.target_id = e.id OR r.source_id = e.id)
         WHERE (r.source_id = ?1 OR r.target_id = ?1)
           AND e.is_active = 1
         LIMIT 20".to_string()
    };

    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map(params![id], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
    })?;
    let mut results = Vec::new();
    for row in rows {
        results.push(row?);
    }
    Ok(results)
}
