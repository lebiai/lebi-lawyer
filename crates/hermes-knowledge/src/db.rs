use std::path::Path;
use rusqlite::{Connection, Result as SqlResult};

use crate::models::*;
use crate::query;

/// 数据库 schema 版本
const SCHEMA_VERSION: i32 = 1;

/// 初始化数据库：创建文件 + 建表 + 迁移
pub fn init_db(path: &Path) -> SqlResult<Connection> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| {
            rusqlite::Error::InvalidPath(parent.to_path_buf())
        })?;
    }

    let conn = Connection::open(path)?;
    conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON;")?;

    let version: i32 = conn.query_row(
        "SELECT COALESCE(MAX(version), 0) FROM kb_schema_version",
        [],
        |row| row.get(0),
    ).unwrap_or(0);

    if version < 1 {
        migrate_v1(&conn)?;
    }

    Ok(conn)
}

fn migrate_v1(conn: &Connection) -> SqlResult<()> {
    conn.execute_batch("
        CREATE TABLE IF NOT EXISTS kb_schema_version (version INTEGER PRIMARY KEY);
        INSERT INTO kb_schema_version (version) VALUES (1);

        CREATE TABLE IF NOT EXISTS kb_entries (
            id TEXT PRIMARY KEY,
            entry_type TEXT NOT NULL,
            title TEXT NOT NULL,
            content TEXT NOT NULL,
            summary TEXT DEFAULT '',
            source_ref TEXT DEFAULT '',
            tags TEXT DEFAULT '[]',
            metadata TEXT DEFAULT '{}',
            created_at TEXT NOT NULL,
            updated_at TEXT,
            version INTEGER DEFAULT 1,
            superseded_by TEXT DEFAULT '',
            is_active INTEGER DEFAULT 1
        );

        CREATE VIRTUAL TABLE IF NOT EXISTS kb_fts USING fts5(
            title, content, summary, tags,
            content='kb_entries',
            tokenize='unicode61'
        );

        CREATE TRIGGER IF NOT EXISTS kb_entries_ai AFTER INSERT ON kb_entries BEGIN
            INSERT INTO kb_fts(rowid, title, content, summary, tags)
            VALUES (new.rowid, new.title, new.content, new.summary, new.tags);
        END;

        CREATE TRIGGER IF NOT EXISTS kb_entries_ad AFTER DELETE ON kb_entries BEGIN
            INSERT INTO kb_fts(kb_fts, rowid, title, content, summary, tags)
            VALUES ('delete', old.rowid, old.title, old.content, old.summary, old.tags);
        END;

        CREATE TRIGGER IF NOT EXISTS kb_entries_au AFTER UPDATE ON kb_entries BEGIN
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

        CREATE INDEX IF NOT EXISTS idx_entries_type ON kb_entries(entry_type);
        CREATE INDEX IF NOT EXISTS idx_entries_source ON kb_entries(source_ref);
        CREATE INDEX IF NOT EXISTS idx_entries_active ON kb_entries(is_active);
    ")?;
    Ok(())
}
