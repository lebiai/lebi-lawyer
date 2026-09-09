use std::path::Path;

use rusqlite::{params, Connection, OptionalExtension};
use thiserror::Error;

use crate::models::{Work, STATUS_OPEN};

#[derive(Debug, Error)]
pub enum WorkError {
    #[error("数据库错误: {0}")]
    Database(#[from] rusqlite::Error),
    #[error("IO: {0}")]
    Io(#[from] std::io::Error),
    #[error("会话目录读取失败: {0}")]
    Session(String),
}

pub type Result<T> = std::result::Result<T, WorkError>;

const SCHEMA_VERSION: i32 = 6;

const WORK_COLS: &str = "id, title, status, kind, work_type, case_id, session_id, session_path,
                created_at, updated_at, last_active_at, case_filed_at";

pub fn init_db(path: &Path) -> Result<Connection> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let conn = Connection::open(path)?;
    conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON;")?;
    let version: i32 = conn
        .query_row(
            "SELECT COALESCE(MAX(version), 0) FROM work_schema_version",
            [],
            |row| row.get(0),
        )
        .unwrap_or(0);
    if version < 1 {
        migrate_v1(&conn)?;
    }
    if version < 2 {
        migrate_v2(&conn)?;
    }
    if version < 3 {
        migrate_v3(&conn)?;
    }
    if version < 4 {
        migrate_v4(&conn)?;
    }
    if version < 5 {
        migrate_v5(&conn)?;
    }
    if version < 6 {
        migrate_v6(&conn)?;
    }
    let _ = SCHEMA_VERSION;
    if let Some(parent) = path.parent() {
        let _ = crate::storage::StorageLayout::from_data_root(parent).ensure();
    }
    let _ = crate::domain::ensure_local_person(&conn);
    let _ = crate::domain::ensure_local_org(&conn);
    let _ = crate::domain::sync_memory_index(&conn);
    let _ = conn.execute(
        "UPDATE storage_layers SET name = 'lebi.db', notes = '领域事实源' WHERE name = 'work.db'",
        [],
    );
    let _ = conn.execute(
        "INSERT OR IGNORE INTO storage_layers (name, layer, notes) VALUES ('lebi.db', 'sot', '领域事实源')",
        [],
    );
    Ok(conn)
}

#[cfg(test)]
pub(crate) fn apply_schema(conn: &Connection) -> Result<()> {
    migrate_v1(conn)?;
    migrate_v2(conn)?;
    migrate_v3(conn)?;
    migrate_v4(conn)?;
    migrate_v5(conn)?;
    migrate_v6(conn)?;
    let _ = crate::domain::ensure_local_person(conn);
    let _ = crate::domain::ensure_local_org(conn);
    Ok(())
}

fn has_column(conn: &Connection, table: &str, col: &str) -> bool {
    let sql = format!("SELECT COUNT(*) FROM pragma_table_info('{table}') WHERE name = '{col}'");
    let n: i32 = conn.query_row(&sql, [], |row| row.get(0)).unwrap_or(0);
    n > 0
}

fn add_column(conn: &Connection, table: &str, col: &str, decl: &str) -> Result<()> {
    if !has_column(conn, table, col) {
        conn.execute(&format!("ALTER TABLE {table} ADD COLUMN {col} {decl}"), [])?;
    }
    Ok(())
}

fn migrate_v1(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS work_schema_version (version INTEGER PRIMARY KEY);
        INSERT OR IGNORE INTO work_schema_version (version) VALUES (1);

        CREATE TABLE IF NOT EXISTS works (
            id TEXT PRIMARY KEY,
            title TEXT NOT NULL DEFAULT '',
            status TEXT NOT NULL,
            case_id TEXT,
            session_id TEXT NOT NULL,
            session_path TEXT NOT NULL UNIQUE,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            last_active_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_works_last_active ON works(last_active_at);
        CREATE INDEX IF NOT EXISTS idx_works_session_id ON works(session_id);
        CREATE INDEX IF NOT EXISTS idx_works_case_id ON works(case_id);
        ",
    )?;
    Ok(())
}

fn migrate_v2(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "
        INSERT OR IGNORE INTO work_schema_version (version) VALUES (2);

        CREATE TABLE IF NOT EXISTS cases (
            id TEXT PRIMARY KEY,
            title TEXT NOT NULL,
            status TEXT NOT NULL,
            parties_json TEXT NOT NULL DEFAULT '[]',
            cause TEXT NOT NULL DEFAULT '',
            state_json TEXT NOT NULL DEFAULT '{}',
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS materials (
            id TEXT PRIMARY KEY,
            title TEXT NOT NULL,
            source TEXT NOT NULL,
            role TEXT NOT NULL DEFAULT 'other',
            rel_path TEXT NOT NULL,
            mime TEXT NOT NULL DEFAULT '',
            sha256 TEXT NOT NULL,
            version INTEGER NOT NULL DEFAULT 1,
            created_at TEXT NOT NULL
        );
        CREATE UNIQUE INDEX IF NOT EXISTS idx_materials_sha256 ON materials(sha256);

        CREATE TABLE IF NOT EXISTS material_work (
            material_id TEXT NOT NULL,
            work_id TEXT NOT NULL,
            PRIMARY KEY (material_id, work_id)
        );
        CREATE TABLE IF NOT EXISTS material_case (
            material_id TEXT NOT NULL,
            case_id TEXT NOT NULL,
            PRIMARY KEY (material_id, case_id)
        );
        ",
    )?;
    Ok(())
}

fn migrate_v3(conn: &Connection) -> Result<()> {
    conn.execute(
        "INSERT OR IGNORE INTO work_schema_version (version) VALUES (3)",
        [],
    )?;
    let has_kind: i32 = conn
        .query_row(
            "SELECT COUNT(*) FROM pragma_table_info('works') WHERE name = 'kind'",
            [],
            |row| row.get(0),
        )
        .unwrap_or(0);
    if has_kind == 0 {
        conn.execute(
            "ALTER TABLE works ADD COLUMN kind TEXT NOT NULL DEFAULT ''",
            [],
        )?;
    }
    Ok(())
}

fn migrate_v4(conn: &Connection) -> Result<()> {
    conn.execute(
        "INSERT OR IGNORE INTO work_schema_version (version) VALUES (4)",
        [],
    )?;
    add_column(conn, "works", "work_type", "TEXT NOT NULL DEFAULT 'chat'")?;
    add_column(conn, "cases", "stage", "TEXT NOT NULL DEFAULT ''")?;
    add_column(conn, "cases", "timeline_json", "TEXT NOT NULL DEFAULT '[]'")?;
    add_column(conn, "cases", "strategy_json", "TEXT NOT NULL DEFAULT '{}'")?;
    add_column(
        conn,
        "cases",
        "legal_issues_json",
        "TEXT NOT NULL DEFAULT '[]'",
    )?;
    add_column(
        conn,
        "cases",
        "legal_basis_json",
        "TEXT NOT NULL DEFAULT '[]'",
    )?;
    add_column(
        conn,
        "cases",
        "communications_json",
        "TEXT NOT NULL DEFAULT '[]'",
    )?;
    add_column(conn, "materials", "tech_type", "TEXT NOT NULL DEFAULT ''")?;
    add_column(conn, "materials", "biz_type", "TEXT NOT NULL DEFAULT ''")?;
    add_column(
        conn,
        "materials",
        "persist",
        "TEXT NOT NULL DEFAULT 'persistent'",
    )?;
    add_column(
        conn,
        "materials",
        "processing",
        "TEXT NOT NULL DEFAULT 'raw'",
    )?;
    add_column(conn, "materials", "parsed_rel", "TEXT NOT NULL DEFAULT ''")?;
    add_column(
        conn,
        "materials",
        "structured_json",
        "TEXT NOT NULL DEFAULT ''",
    )?;
    add_column(conn, "materials", "parent_id", "TEXT")?;
    add_column(conn, "materials", "origin_work_id", "TEXT")?;
    add_column(
        conn,
        "materials",
        "size_bytes",
        "INTEGER NOT NULL DEFAULT 0",
    )?;
    add_column(
        conn,
        "materials",
        "status",
        "TEXT NOT NULL DEFAULT 'uploaded'",
    )?;
    add_column(
        conn,
        "materials",
        "change_summary",
        "TEXT NOT NULL DEFAULT ''",
    )?;

    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS persons (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL DEFAULT '',
            role TEXT NOT NULL DEFAULT 'lawyer',
            practice_areas_json TEXT NOT NULL DEFAULT '[]',
            preferred_courts_json TEXT NOT NULL DEFAULT '[]',
            preferences_json TEXT NOT NULL DEFAULT '{}',
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS tasks (
            id TEXT PRIMARY KEY,
            title TEXT NOT NULL,
            status TEXT NOT NULL DEFAULT 'open',
            kind TEXT NOT NULL DEFAULT '',
            work_id TEXT,
            case_id TEXT,
            person_id TEXT,
            due_at TEXT,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_tasks_case ON tasks(case_id);
        CREATE INDEX IF NOT EXISTS idx_tasks_work ON tasks(work_id);

        CREATE TABLE IF NOT EXISTS decisions (
            id TEXT PRIMARY KEY,
            body TEXT NOT NULL,
            reason TEXT NOT NULL DEFAULT '',
            actor TEXT NOT NULL DEFAULT '',
            decided_at TEXT NOT NULL,
            case_id TEXT,
            work_id TEXT,
            created_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_decisions_case ON decisions(case_id);

        CREATE TABLE IF NOT EXISTS outputs (
            id TEXT PRIMARY KEY,
            kind TEXT NOT NULL,
            title TEXT NOT NULL,
            material_id TEXT,
            work_id TEXT,
            case_id TEXT,
            created_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_outputs_case ON outputs(case_id);

        CREATE TABLE IF NOT EXISTS agent_runs (
            id TEXT PRIMARY KEY,
            work_id TEXT,
            task_id TEXT,
            case_id TEXT,
            input_context TEXT NOT NULL DEFAULT '',
            materials_json TEXT NOT NULL DEFAULT '[]',
            knowledge_json TEXT NOT NULL DEFAULT '[]',
            tools_json TEXT NOT NULL DEFAULT '[]',
            result TEXT NOT NULL DEFAULT '',
            decisions_json TEXT NOT NULL DEFAULT '[]',
            trace_json TEXT NOT NULL DEFAULT '{}',
            created_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_agent_runs_case ON agent_runs(case_id);
        CREATE INDEX IF NOT EXISTS idx_agent_runs_work ON agent_runs(work_id);

        CREATE TABLE IF NOT EXISTS memories (
            id TEXT PRIMARY KEY,
            scope TEXT NOT NULL,
            scope_id TEXT,
            mem_type TEXT NOT NULL DEFAULT '',
            content TEXT NOT NULL,
            importance REAL NOT NULL DEFAULT 1.0,
            confidence REAL NOT NULL DEFAULT 1.0,
            source TEXT NOT NULL,
            tags_json TEXT NOT NULL DEFAULT '[]',
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            expires_at TEXT
        );
        CREATE INDEX IF NOT EXISTS idx_memories_scope ON memories(scope, scope_id);

        CREATE TABLE IF NOT EXISTS memory_index (
            memory_id TEXT PRIMARY KEY,
            embedding_rel TEXT NOT NULL DEFAULT '',
            dim INTEGER NOT NULL DEFAULT 0,
            updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS experiences (
            id TEXT PRIMARY KEY,
            scope TEXT NOT NULL,
            scope_id TEXT,
            pattern TEXT NOT NULL DEFAULT '',
            situation TEXT NOT NULL DEFAULT '',
            approach TEXT NOT NULL DEFAULT '',
            outcome TEXT NOT NULL DEFAULT '',
            lesson TEXT NOT NULL DEFAULT '',
            confidence REAL NOT NULL DEFAULT 0.0,
            source_cases_json TEXT NOT NULL DEFAULT '[]',
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS case_snapshots (
            case_id TEXT PRIMARY KEY,
            version INTEGER NOT NULL DEFAULT 1,
            summary TEXT NOT NULL DEFAULT '',
            core_facts TEXT NOT NULL DEFAULT '[]',
            core_issues TEXT NOT NULL DEFAULT '[]',
            strategy TEXT NOT NULL DEFAULT '{}',
            snapshot_json TEXT NOT NULL DEFAULT '{}',
            updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS case_parties (
            id TEXT PRIMARY KEY,
            case_id TEXT NOT NULL,
            name TEXT NOT NULL,
            role TEXT NOT NULL DEFAULT '',
            extra_json TEXT NOT NULL DEFAULT '{}',
            created_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_case_parties_case ON case_parties(case_id);

        CREATE TABLE IF NOT EXISTS case_facts (
            id TEXT PRIMARY KEY,
            case_id TEXT NOT NULL,
            body TEXT NOT NULL,
            status TEXT NOT NULL DEFAULT 'unconfirmed',
            extra_json TEXT NOT NULL DEFAULT '{}',
            created_at TEXT NOT NULL,
            UNIQUE(case_id, body)
        );
        CREATE INDEX IF NOT EXISTS idx_case_facts_case ON case_facts(case_id);

        CREATE TABLE IF NOT EXISTS case_issues (
            id TEXT PRIMARY KEY,
            case_id TEXT NOT NULL,
            body TEXT NOT NULL,
            extra_json TEXT NOT NULL DEFAULT '{}',
            created_at TEXT NOT NULL,
            UNIQUE(case_id, body)
        );
        CREATE INDEX IF NOT EXISTS idx_case_issues_case ON case_issues(case_id);

        CREATE TABLE IF NOT EXISTS case_timeline (
            id TEXT PRIMARY KEY,
            case_id TEXT NOT NULL,
            occurred_at TEXT NOT NULL DEFAULT '',
            body TEXT NOT NULL,
            extra_json TEXT NOT NULL DEFAULT '{}',
            created_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_case_timeline_case ON case_timeline(case_id);

        CREATE TABLE IF NOT EXISTS material_rel (
            from_id TEXT NOT NULL,
            to_id TEXT NOT NULL,
            rel TEXT NOT NULL,
            PRIMARY KEY (from_id, to_id, rel)
        );

        CREATE TABLE IF NOT EXISTS knowledge_links (
            material_id TEXT NOT NULL,
            knowledge_id TEXT NOT NULL,
            knowledge_kind TEXT NOT NULL DEFAULT '',
            PRIMARY KEY (material_id, knowledge_id)
        );

        CREATE TABLE IF NOT EXISTS storage_layers (
            name TEXT PRIMARY KEY,
            layer TEXT NOT NULL,
            notes TEXT NOT NULL DEFAULT ''
        );
        ",
    )?;

    let layers: &[(&str, &str, &str)] = &[
        ("persons", "sot", "律师工作主体，事实源"),
        ("works", "sot", "工作发生地 Chat/Case，事实源"),
        ("cases", "sot", "案件业务实体，事实源"),
        ("case_parties", "sot", "高频结构化：当事人"),
        ("case_facts", "sot", "高频结构化：事实"),
        ("case_issues", "sot", "高频结构化：法律问题"),
        ("case_timeline", "sot", "高频结构化：时间线"),
        ("tasks", "sot", "任务一级对象"),
        ("decisions", "sot", "决策一级对象"),
        ("outputs", "sot", "成果一级对象"),
        ("agent_runs", "sot", "每次工作痕迹"),
        ("materials", "sot", "材料元数据；文件在文件系统"),
        ("memories", "sot", "结构化记忆；向量在 memory_index"),
        ("experiences", "sot", "经验事实源（飞轮用法属后续层）"),
        ("case_snapshots", "derived", "由材料+决策+任务+AgentRun 派生，可重建"),
        ("memory_index", "index", "记忆向量索引，坏了可重建"),
        ("knowledge.db", "sot_external", "可复用知识，与 lebi.db 物理分离"),
        ("law_corpus", "sot_external", "法规基础设施，与业务库物理分离"),
        ("indexes/", "index", "FTS/向量，可重建"),
        ("cache/", "cache", "上下文/案件/法规热缓存，可丢"),
    ];
    for (name, layer, notes) in layers {
        conn.execute(
            "INSERT OR IGNORE INTO storage_layers (name, layer, notes) VALUES (?1, ?2, ?3)",
            params![name, layer, notes],
        )?;
    }
    Ok(())
}

fn migrate_v5(conn: &Connection) -> Result<()> {
    conn.execute(
        "INSERT OR IGNORE INTO work_schema_version (version) VALUES (5)",
        [],
    )?;
    add_column(conn, "persons", "specialties_json", "TEXT NOT NULL DEFAULT '[]'")?;
    add_column(conn, "persons", "analysis_habit", "TEXT NOT NULL DEFAULT ''")?;
    add_column(conn, "persons", "doc_structure", "TEXT NOT NULL DEFAULT ''")?;
    add_column(conn, "persons", "expression", "TEXT NOT NULL DEFAULT ''")?;
    add_column(conn, "persons", "profile_json", "TEXT NOT NULL DEFAULT '{}'")?;
    add_column(conn, "materials", "layer", "TEXT NOT NULL DEFAULT 'working'")?;

    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS organizations (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL DEFAULT '',
            rules_json TEXT NOT NULL DEFAULT '[]',
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS material_versions (
            id TEXT PRIMARY KEY,
            material_id TEXT NOT NULL,
            version INTEGER NOT NULL,
            created_by TEXT NOT NULL DEFAULT '',
            created_at TEXT NOT NULL,
            change_summary TEXT NOT NULL DEFAULT '',
            source_version INTEGER,
            content_hash TEXT NOT NULL DEFAULT '',
            rel_path TEXT NOT NULL DEFAULT ''
        );
        CREATE INDEX IF NOT EXISTS idx_material_versions_mat ON material_versions(material_id);

        CREATE TABLE IF NOT EXISTS material_text (
            material_id TEXT PRIMARY KEY,
            version INTEGER NOT NULL DEFAULT 1,
            body TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS material_chunks (
            id TEXT PRIMARY KEY,
            material_id TEXT NOT NULL,
            version INTEGER NOT NULL DEFAULT 1,
            ordinal INTEGER NOT NULL,
            body TEXT NOT NULL,
            locator TEXT NOT NULL DEFAULT ''
        );
        CREATE INDEX IF NOT EXISTS idx_material_chunks_mat ON material_chunks(material_id);

        CREATE TABLE IF NOT EXISTS material_index (
            material_id TEXT PRIMARY KEY,
            embedding_rel TEXT NOT NULL DEFAULT '',
            dim INTEGER NOT NULL DEFAULT 0,
            updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS object_rel (
            from_kind TEXT NOT NULL,
            from_id TEXT NOT NULL,
            rel TEXT NOT NULL,
            to_kind TEXT NOT NULL,
            to_id TEXT NOT NULL,
            PRIMARY KEY (from_kind, from_id, rel, to_kind, to_id)
        );

        CREATE TABLE IF NOT EXISTS case_evidence (
            id TEXT PRIMARY KEY,
            case_id TEXT NOT NULL,
            material_id TEXT NOT NULL,
            fact_id TEXT,
            stance TEXT NOT NULL DEFAULT 'supports',
            created_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_case_evidence_case ON case_evidence(case_id);

        CREATE TABLE IF NOT EXISTS case_legal_basis (
            id TEXT PRIMARY KEY,
            case_id TEXT NOT NULL,
            kind TEXT NOT NULL DEFAULT '',
            citation TEXT NOT NULL DEFAULT '',
            body TEXT NOT NULL DEFAULT '',
            extra_json TEXT NOT NULL DEFAULT '{}',
            created_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_case_legal_basis_case ON case_legal_basis(case_id);

        CREATE TABLE IF NOT EXISTS case_strategy (
            id TEXT PRIMARY KEY,
            case_id TEXT NOT NULL,
            kind TEXT NOT NULL DEFAULT '',
            body TEXT NOT NULL,
            created_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_case_strategy_case ON case_strategy(case_id);

        CREATE TABLE IF NOT EXISTS case_communications (
            id TEXT PRIMARY KEY,
            case_id TEXT NOT NULL,
            occurred_at TEXT NOT NULL DEFAULT '',
            channel TEXT NOT NULL DEFAULT '',
            body TEXT NOT NULL,
            extra_json TEXT NOT NULL DEFAULT '{}',
            created_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_case_communications_case ON case_communications(case_id);

        CREATE VIRTUAL TABLE IF NOT EXISTS memories_fts USING fts5(
            memory_id UNINDEXED,
            content
        );
        CREATE VIRTUAL TABLE IF NOT EXISTS material_text_fts USING fts5(
            material_id UNINDEXED,
            body
        );
        ",
    )?;

    let extra: &[(&str, &str, &str)] = &[
        ("organizations", "sot", "组织/律所规则主体"),
        ("material_versions", "sot", "材料版本链"),
        ("material_text", "derived", "解析文本，可重建"),
        ("material_chunks", "derived", "切块，可重建"),
        ("material_index", "index", "材料向量索引"),
        ("object_rel", "sot", "对象关系：支持/矛盾/引用/派生"),
        ("case_evidence", "sot", "证据与事实立场"),
        ("case_legal_basis", "sot", "法律依据结构化"),
        ("case_strategy", "sot", "策略结构化"),
        ("case_communications", "sot", "沟通记录"),
        ("memories_fts", "index", "记忆 FTS5，可重建"),
        ("material_text_fts", "index", "材料文本 FTS5，可重建"),
        ("lebi.db", "sot", "领域事实源"),
        ("materials/original", "sot", "材料原件文件系统"),
        ("materials/extracted", "derived", "解析文本"),
        ("indexes/vector", "index", "本地向量文件"),
        ("cache/context", "cache", "上下文缓存，可丢"),
    ];
    for (name, layer, notes) in extra {
        conn.execute(
            "INSERT OR IGNORE INTO storage_layers (name, layer, notes) VALUES (?1, ?2, ?3)",
            params![name, layer, notes],
        )?;
    }
    Ok(())
}

fn migrate_v6(conn: &Connection) -> Result<()> {
    conn.execute(
        "INSERT OR IGNORE INTO work_schema_version (version) VALUES (6)",
        [],
    )?;
    add_column(conn, "material_case", "created_at", "TEXT NOT NULL DEFAULT ''")?;
    add_column(conn, "material_work", "created_at", "TEXT NOT NULL DEFAULT ''")?;
    add_column(conn, "object_rel", "created_at", "TEXT NOT NULL DEFAULT ''")?;
    add_column(conn, "works", "case_filed_at", "TEXT NOT NULL DEFAULT ''")?;

    let t = chrono::Utc::now().to_rfc3339();
    conn.execute(
        "UPDATE material_case SET created_at = COALESCE(
            (SELECT created_at FROM materials WHERE materials.id = material_case.material_id),
            ?1
         ) WHERE created_at = ''",
        params![t],
    )?;
    conn.execute(
        "UPDATE material_work SET created_at = COALESCE(
            (SELECT created_at FROM materials WHERE materials.id = material_work.material_id),
            ?1
         ) WHERE created_at = ''",
        params![t],
    )?;
    conn.execute(
        "UPDATE object_rel SET created_at = ?1 WHERE created_at = ''",
        params![t],
    )?;
    conn.execute(
        "UPDATE works SET case_filed_at = CASE
            WHEN updated_at IS NOT NULL AND updated_at != '' THEN updated_at
            ELSE created_at
         END
         WHERE case_id IS NOT NULL AND TRIM(case_id) != '' AND case_filed_at = ''",
        [],
    )?;
    for table in [
        "case_parties",
        "case_facts",
        "case_issues",
        "case_timeline",
        "case_evidence",
        "case_legal_basis",
        "case_strategy",
        "case_communications",
        "tasks",
        "decisions",
        "outputs",
    ] {
        conn.execute(
            &format!("UPDATE {table} SET created_at = ?1 WHERE created_at = ''"),
            params![t],
        )?;
    }
    Ok(())
}

fn row_to_work(row: &rusqlite::Row<'_>) -> rusqlite::Result<Work> {
    Ok(Work {
        id: row.get(0)?,
        title: row.get(1)?,
        status: row.get(2)?,
        kind: row.get(3)?,
        work_type: row.get(4)?,
        case_id: row.get(5)?,
        session_id: row.get(6)?,
        session_path: row.get(7)?,
        created_at: row.get(8)?,
        updated_at: row.get(9)?,
        last_active_at: row.get(10)?,
        case_filed_at: row.get(11)?,
    })
}

pub fn insert_work(conn: &Connection, work: &Work) -> Result<()> {
    conn.execute(
        "INSERT INTO works (
            id, title, status, kind, work_type, case_id, session_id, session_path,
            created_at, updated_at, last_active_at, case_filed_at
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
        params![
            work.id,
            work.title,
            work.status,
            work.kind,
            if work.case_id.is_some() && work.work_type == crate::models::WORK_TYPE_CHAT {
                crate::models::WORK_TYPE_CASE
            } else {
                work.work_type.as_str()
            },
            work.case_id,
            work.session_id,
            work.session_path,
            work.created_at,
            work.updated_at,
            work.last_active_at,
            if work.case_id.is_some() && work.case_filed_at.trim().is_empty() {
                work.created_at.as_str()
            } else {
                work.case_filed_at.as_str()
            },
        ],
    )?;
    Ok(())
}

pub fn list_works(conn: &Connection, limit: usize) -> Result<Vec<Work>> {
    let cap = limit.clamp(1, 500) as i64;
    let mut stmt = conn.prepare(&format!(
        "SELECT {WORK_COLS}
         FROM works
         WHERE status != 'archived'
         ORDER BY last_active_at DESC
         LIMIT ?1"
    ))?;
    let rows = stmt.query_map([cap], row_to_work)?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

pub fn work_by_session_id(conn: &Connection, session_id: &str) -> Result<Option<Work>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {WORK_COLS} FROM works WHERE session_id = ?1"
    ))?;
    Ok(stmt.query_row([session_id], row_to_work).optional()?)
}

pub fn work_by_id(conn: &Connection, id: &str) -> Result<Option<Work>> {
    let mut stmt = conn.prepare(&format!("SELECT {WORK_COLS} FROM works WHERE id = ?1"))?;
    Ok(stmt.query_row([id], row_to_work).optional()?)
}

pub fn list_works_for_case(conn: &Connection, case_id: &str) -> Result<Vec<Work>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {WORK_COLS}
         FROM works
         WHERE case_id = ?1 AND status != 'archived'
         ORDER BY last_active_at DESC"
    ))?;
    let rows = stmt.query_map([case_id], row_to_work)?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

pub fn set_work_case(conn: &Connection, work_id: &str, case_id: &str) -> Result<()> {
    let now = chrono::Utc::now().to_rfc3339();
    conn.execute(
        "UPDATE works SET
            case_id = ?1,
            work_type = 'case',
            updated_at = ?2,
            case_filed_at = CASE WHEN case_filed_at = '' THEN ?2 ELSE case_filed_at END
         WHERE id = ?3",
        params![case_id, now, work_id],
    )?;
    crate::materials::file_work_materials_to_case(conn, work_id, case_id)?;
    Ok(())
}

pub fn work_for_session_path(conn: &Connection, session_path: &str) -> Result<Option<Work>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {WORK_COLS} FROM works WHERE session_path = ?1"
    ))?;
    let work = stmt
        .query_row([session_path], row_to_work)
        .optional()?;
    Ok(work)
}

pub fn update_title_by_session_path(
    conn: &Connection,
    session_path: &str,
    title: &str,
) -> Result<bool> {
    let now = chrono::Utc::now().to_rfc3339();
    let n = conn.execute(
        "UPDATE works SET title = ?1, updated_at = ?2 WHERE session_path = ?3",
        params![title, now, session_path],
    )?;
    Ok(n > 0)
}

pub fn delete_by_session_path(conn: &Connection, session_path: &str) -> Result<()> {
    conn.execute(
        "DELETE FROM works WHERE session_path = ?1",
        params![session_path],
    )?;
    Ok(())
}

pub fn set_work_status_by_session_id(
    conn: &Connection,
    session_id: &str,
    status: &str,
) -> Result<bool> {
    let now = chrono::Utc::now().to_rfc3339();
    let n = conn.execute(
        "UPDATE works SET status = ?1, updated_at = ?2 WHERE session_id = ?3",
        params![status, now, session_id],
    )?;
    Ok(n > 0)
}

pub fn set_work_kind_by_session_id(
    conn: &Connection,
    session_id: &str,
    kind: &str,
    title: Option<&str>,
) -> Result<bool> {
    let now = chrono::Utc::now().to_rfc3339();
    let n = if let Some(t) = title.map(str::trim).filter(|s| !s.is_empty()) {
        conn.execute(
            "UPDATE works SET kind = ?1, title = ?2, updated_at = ?3 WHERE session_id = ?4",
            params![kind, t, now, session_id],
        )?
    } else {
        conn.execute(
            "UPDATE works SET kind = ?1, updated_at = ?2 WHERE session_id = ?3",
            params![kind, now, session_id],
        )?
    };
    Ok(n > 0)
}

pub fn touch_by_session_id(conn: &Connection, session_id: &str) -> Result<()> {
    let now = chrono::Utc::now().to_rfc3339();
    conn.execute(
        "UPDATE works SET last_active_at = ?1, updated_at = ?1 WHERE session_id = ?2",
        params![now, session_id],
    )?;
    Ok(())
}

fn file_mtime_rfc3339(path: &Path, fallback: &str) -> String {
    std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .map(|t| chrono::DateTime::<chrono::Utc>::from(t).to_rfc3339())
        .unwrap_or_else(|| fallback.to_string())
}

/// Wrap existing session JSONL files as Work rows. Idempotent on `session_path`.
pub fn migrate_sessions(conn: &Connection, sessions_dir: &Path) -> Result<usize> {
    if !sessions_dir.exists() {
        return Ok(0);
    }
    let paths = hermes_store::list_sessions(sessions_dir).map_err(|e| WorkError::Session(e.to_string()))?;
    let mut created = 0usize;
    for path in paths {
        let path_str = path.to_string_lossy().into_owned();
        if work_for_session_path(conn, &path_str)?.is_some() {
            continue;
        }
        let peek = match hermes_store::peek_session_list_entry(&path) {
            Ok(p) => p,
            Err(e) => {
                tracing::warn!(path = %path.display(), error = %e, "skip broken session in work migrate");
                continue;
            }
        };
        let active = file_mtime_rfc3339(&path, &peek.created_at);
        let work = Work {
            id: format!("wrk_{}", uuid::Uuid::new_v4().simple()),
            title: peek.title,
            status: STATUS_OPEN.to_string(),
            kind: String::new(),
            work_type: crate::models::WORK_TYPE_CHAT.to_string(),
            case_id: None,
            session_id: peek.id,
            session_path: path_str,
            created_at: peek.created_at.clone(),
            updated_at: active.clone(),
            last_active_at: active,
            case_filed_at: String::new(),
        };
        insert_work(conn, &work)?;
        created += 1;
    }
    Ok(created)
}

#[cfg(test)]
mod tests {
    use super::*;
    use hermes_core::{Message, SessionEvent, SessionMeta};
    use hermes_store::SessionWriter;

    fn mem_db() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("PRAGMA foreign_keys=ON;").unwrap();
        apply_schema(&conn).unwrap();
        conn
    }

    #[test]
    fn insert_and_list_orders_by_activity() {
        let conn = mem_db();
        let mut a = Work::new_open("s1", "/tmp/a.jsonl");
        a.title = "先".into();
        a.last_active_at = "2026-01-01T00:00:00Z".into();
        insert_work(&conn, &a).unwrap();
        let mut b = Work::new_open("s2", "/tmp/b.jsonl");
        b.title = "后".into();
        b.last_active_at = "2026-09-01T00:00:00Z".into();
        insert_work(&conn, &b).unwrap();
        let list = list_works(&conn, 10).unwrap();
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].title, "后");
        assert_eq!(list[1].title, "先");
    }

    #[test]
    fn migrate_sessions_is_idempotent() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("2026-01-01T00-00-00-abcd.jsonl");
        let meta = SessionMeta::new("m", "openai");
        let mut writer = SessionWriter::create(&path).unwrap();
        writer.append(&SessionEvent::Meta(meta.clone())).unwrap();
        writer
            .append(&SessionEvent::Message(Message::user_text("帮我看这份合同")))
            .unwrap();

        let conn = mem_db();
        let n1 = migrate_sessions(&conn, dir.path()).unwrap();
        let n2 = migrate_sessions(&conn, dir.path()).unwrap();
        assert_eq!(n1, 1);
        assert_eq!(n2, 0);
        let list = list_works(&conn, 10).unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].session_id, meta.id);
        assert_eq!(list[0].title, "帮我看这份合同");
        assert_eq!(list[0].session_path, path.to_string_lossy());
    }

    #[test]
    fn rename_and_delete_by_session_path() {
        let conn = mem_db();
        let w = Work::new_open("s1", "/tmp/x.jsonl");
        insert_work(&conn, &w).unwrap();
        assert!(update_title_by_session_path(&conn, "/tmp/x.jsonl", "张三案").unwrap());
        let got = work_for_session_path(&conn, "/tmp/x.jsonl").unwrap().unwrap();
        assert_eq!(got.title, "张三案");
        delete_by_session_path(&conn, "/tmp/x.jsonl").unwrap();
        assert!(work_for_session_path(&conn, "/tmp/x.jsonl").unwrap().is_none());
        assert!(list_works(&conn, 10).unwrap().is_empty());
    }

    #[test]
    fn typed_work_stores_kind() {
        let conn = mem_db();
        let mut w = Work::new_open("s1", "/tmp/k.jsonl");
        w.kind = crate::models::KIND_CONTRACT.to_string();
        w.title = "合同审查".into();
        insert_work(&conn, &w).unwrap();
        let got = work_by_session_id(&conn, "s1").unwrap().unwrap();
        assert_eq!(got.kind, crate::models::KIND_CONTRACT);
        assert!(set_work_kind_by_session_id(&conn, "s1", crate::models::KIND_CASE, Some("裁判文书分析")).unwrap());
        let got = work_by_session_id(&conn, "s1").unwrap().unwrap();
        assert_eq!(got.kind, crate::models::KIND_CASE);
        assert_eq!(got.title, "裁判文书分析");
    }

    #[test]
    fn v3_to_v4_adds_work_type_and_domain_tables() {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("PRAGMA foreign_keys=ON;").unwrap();
        migrate_v1(&conn).unwrap();
        migrate_v2(&conn).unwrap();
        migrate_v3(&conn).unwrap();
        let w = Work {
            id: "wrk_old".into(),
            title: "旧工作".into(),
            status: STATUS_OPEN.into(),
            kind: String::new(),
            work_type: crate::models::WORK_TYPE_CHAT.into(),
            case_id: None,
            session_id: "s-old".into(),
            session_path: "/tmp/old.jsonl".into(),
            created_at: "2026-01-01T00:00:00Z".into(),
            updated_at: "2026-01-01T00:00:00Z".into(),
            last_active_at: "2026-01-01T00:00:00Z".into(),
            case_filed_at: String::new(),
        };
        // Pre-v4 insert without work_type column: insert via raw SQL
        conn.execute(
            "INSERT INTO works (id, title, status, kind, case_id, session_id, session_path, created_at, updated_at, last_active_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
            rusqlite::params![
                w.id, w.title, w.status, w.kind, w.case_id, w.session_id, w.session_path,
                w.created_at, w.updated_at, w.last_active_at
            ],
        )
        .unwrap();
        migrate_v4(&conn).unwrap();
        migrate_v5(&conn).unwrap();
        migrate_v6(&conn).unwrap();
        let got = work_by_id(&conn, "wrk_old").unwrap().unwrap();
        assert_eq!(got.work_type, crate::models::WORK_TYPE_CHAT);
        let n: i32 = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='persons'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(n, 1);
        let layers = crate::domain::storage_layers(&conn).unwrap();
        assert!(layers.iter().any(|(name, layer, _)| name == "law_corpus" && layer == "sot_external"));
        assert!(layers.iter().any(|(name, layer, _)| name == "knowledge.db" && layer == "sot_external"));
        assert!(layers.iter().any(|(name, layer, _)| name == "case_snapshots" && layer == "derived"));
    }
}
