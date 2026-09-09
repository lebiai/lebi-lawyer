//! L1 domain objects (document 1–26, storage layer).
//! Source of truth lives in `lebi.db`. Case snapshots are derived. Knowledge and
//! law-corpus stay in their own databases.

use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

use crate::case_state::CaseState;
use crate::db::Result;


pub(crate) fn now() -> String {
    chrono::Utc::now().to_rfc3339()
}

pub(crate) fn nid(prefix: &str) -> String {
    format!("{prefix}_{}", uuid::Uuid::new_v4().simple())
}

pub const MEM_PERSONAL: &str = "person";
pub const MEM_CASE: &str = "case";
pub const MEM_ORG: &str = "organization";

pub const SRC_USER_EXPLICIT: &str = "user_explicit";
pub const SRC_DECISION_DERIVED: &str = "case_decision";
pub const SRC_INFERRED: &str = "agent_inferred";
pub const SRC_IMPORTED: &str = "imported";

pub const PERSON_LOCAL: &str = "person_local";

pub const ORG_LOCAL: &str = "org_local";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Person {
    pub id: String,
    pub name: String,
    pub role: String,
    pub practice_areas_json: String,
    pub preferred_courts_json: String,
    pub preferences_json: String,
    pub specialties_json: String,
    pub analysis_habit: String,
    pub doc_structure: String,
    pub expression: String,
    pub profile_json: String,
    pub created_at: String,
    pub updated_at: String,
}

impl Person {
    pub fn local_default() -> Self {
        let t = now();
        Self {
            id: PERSON_LOCAL.into(),
            name: String::new(),
            role: "lawyer".into(),
            practice_areas_json: "[]".into(),
            preferred_courts_json: "[]".into(),
            preferences_json: serde_json::json!({
                "outputStyle": "concise",
                "detailLevel": 3,
                "opinionStructure": "conclusion_first",
                "contractFocus": "",
                "docStructure": "",
                "citeSpc": false,
                "dislikeLongBackground": true
            })
            .to_string(),
            specialties_json: "[]".into(),
            analysis_habit: String::new(),
            doc_structure: String::new(),
            expression: String::new(),
            profile_json: "{}".into(),
            created_at: t.clone(),
            updated_at: t,
        }
    }
}

pub fn ensure_local_person(conn: &Connection) -> Result<Person> {
    if let Some(p) = get_person(conn, PERSON_LOCAL)? {
        return Ok(p);
    }
    let p = Person::local_default();
    conn.execute(
        "INSERT INTO persons (
            id, name, role, practice_areas_json, preferred_courts_json,
            preferences_json, specialties_json, analysis_habit, doc_structure,
            expression, profile_json, created_at, updated_at
        ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13)",
        params![
            p.id,
            p.name,
            p.role,
            p.practice_areas_json,
            p.preferred_courts_json,
            p.preferences_json,
            p.specialties_json,
            p.analysis_habit,
            p.doc_structure,
            p.expression,
            p.profile_json,
            p.created_at,
            p.updated_at
        ],
    )?;
    let _ = ensure_local_org(conn);
    Ok(p)
}

pub fn get_person(conn: &Connection, id: &str) -> Result<Option<Person>> {
    let mut stmt = conn.prepare(
        "SELECT id, name, role, practice_areas_json, preferred_courts_json,
                preferences_json, specialties_json, analysis_habit, doc_structure,
                expression, profile_json, created_at, updated_at FROM persons WHERE id = ?1",
    )?;
    Ok(stmt
        .query_row([id], |r| {
            Ok(Person {
                id: r.get(0)?,
                name: r.get(1)?,
                role: r.get(2)?,
                practice_areas_json: r.get(3)?,
                preferred_courts_json: r.get(4)?,
                preferences_json: r.get(5)?,
                specialties_json: r.get(6)?,
                analysis_habit: r.get(7)?,
                doc_structure: r.get(8)?,
                expression: r.get(9)?,
                profile_json: r.get(10)?,
                created_at: r.get(11)?,
                updated_at: r.get(12)?,
            })
        })
        .optional()?)
}

pub fn save_person(conn: &Connection, p: &Person) -> Result<()> {
    let t = now();
    conn.execute(
        "UPDATE persons SET name=?1, role=?2, practice_areas_json=?3,
         preferred_courts_json=?4, preferences_json=?5, specialties_json=?6,
         analysis_habit=?7, doc_structure=?8, expression=?9, profile_json=?10,
         updated_at=?11 WHERE id=?12",
        params![
            p.name,
            p.role,
            p.practice_areas_json,
            p.preferred_courts_json,
            p.preferences_json,
            p.specialties_json,
            p.analysis_habit,
            p.doc_structure,
            p.expression,
            p.profile_json,
            t,
            p.id
        ],
    )?;
    Ok(())
}

fn json_names(raw: &str) -> String {
    if let Ok(v) = serde_json::from_str::<Vec<String>>(raw) {
        return v
            .into_iter()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join("、");
    }
    raw.trim().to_string()
}

impl Person {
    pub fn has_profile(&self) -> bool {
        !self.name.trim().is_empty()
            || json_names(&self.practice_areas_json) != ""
            || json_names(&self.specialties_json) != ""
            || !self.analysis_habit.trim().is_empty()
            || !self.doc_structure.trim().is_empty()
            || !self.expression.trim().is_empty()
    }

    pub fn to_prompt(&self) -> String {
        let mut s = String::from("## 这个律师（Person，工作主体）\n");
        if !self.name.is_empty() {
            s.push_str(&format!("- 姓名：{}\n", self.name));
        }
        let role = if self.role.trim().is_empty() || self.role == "lawyer" {
            "律师"
        } else {
            self.role.as_str()
        };
        s.push_str(&format!("- 角色：{role}\n"));
        let areas = json_names(&self.practice_areas_json);
        if !areas.is_empty() {
            s.push_str(&format!("- 处理案件类型：{areas}\n"));
        }
        let spec = json_names(&self.specialties_json);
        if !spec.is_empty() {
            s.push_str(&format!("- 擅长：{spec}\n"));
        }
        if !self.analysis_habit.is_empty() {
            s.push_str(&format!("- 分析习惯：{}\n", self.analysis_habit));
        }
        if !self.doc_structure.is_empty() {
            s.push_str(&format!("- 文书结构：{}\n", self.doc_structure));
        }
        if !self.expression.is_empty() {
            s.push_str(&format!("- 常用表达：{}\n", self.expression));
        }
        let courts = json_names(&self.preferred_courts_json);
        if !courts.is_empty() {
            s.push_str(&format!("- 常用法院：{courts}\n"));
        }
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&self.preferences_json) {
            if let Some(st) = v.get("opinionStructure").and_then(|x| x.as_str()) {
                if !st.is_empty() {
                    s.push_str(&format!("- 意见结构：{st}\n"));
                }
            }
            if v.get("citeSpc").and_then(|x| x.as_bool()) == Some(true) {
                s.push_str("- 喜欢引用最高院案例\n");
            }
            if v.get("dislikeLongBackground").and_then(|x| x.as_bool()) == Some(true) {
                s.push_str("- 不喜欢大段背景描述\n");
            }
        }
        s
    }
}

/// Turn prompt for this lawyer. Always the `persons` row — never identity.yaml.
pub fn person_turn_prompt(conn: &Connection) -> Result<String> {
    Ok(ensure_local_person(conn)?.to_prompt())
}

pub fn import_identity_yaml(
    conn: &Connection,
    name: &str,
    role: &str,
    practice_areas_json: &str,
    preferred_courts_json: &str,
    output_style: &str,
    detail_level: i32,
) -> Result<Person> {
    let mut p = ensure_local_person(conn)?;
    if p.has_profile() {
        return Ok(p);
    }
    if p.name.is_empty() && !name.is_empty() {
        p.name = name.to_string();
    }
    if !role.is_empty() {
        p.role = role.to_string();
    }
    if practice_areas_json != "[]" && !practice_areas_json.is_empty() {
        p.practice_areas_json = practice_areas_json.to_string();
    }
    if preferred_courts_json != "[]" && !preferred_courts_json.is_empty() {
        p.preferred_courts_json = preferred_courts_json.to_string();
    }
    if let Ok(mut v) = serde_json::from_str::<serde_json::Value>(&p.preferences_json) {
        if let Some(obj) = v.as_object_mut() {
            if !output_style.is_empty() {
                obj.insert("outputStyle".into(), serde_json::json!(output_style));
            }
            obj.insert("detailLevel".into(), serde_json::json!(detail_level));
        }
        p.preferences_json = v.to_string();
    }
    save_person(conn, &p)?;
    get_person(conn, PERSON_LOCAL)?.ok_or_else(|| {
        rusqlite::Error::QueryReturnedNoRows.into()
    })
}

pub fn ensure_local_org(conn: &Connection) -> Result<()> {
    conn.execute(
        "INSERT OR IGNORE INTO organizations (id, name, rules_json, created_at, updated_at)
         VALUES (?1,'', '[]', ?2, ?2)",
        params![ORG_LOCAL, now()],
    )?;
    Ok(())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Task {
    pub id: String,
    pub title: String,
    pub status: String,
    pub kind: String,
    pub work_id: Option<String>,
    pub case_id: Option<String>,
    pub person_id: Option<String>,
    pub due_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

impl Task {
    pub fn new(title: impl Into<String>) -> Self {
        let t = now();
        Self {
            id: nid("tsk"),
            title: title.into(),
            status: "open".into(),
            kind: String::new(),
            work_id: None,
            case_id: None,
            person_id: Some(PERSON_LOCAL.into()),
            due_at: None,
            created_at: t.clone(),
            updated_at: t,
        }
    }
}

pub fn insert_task(conn: &Connection, t: &Task) -> Result<()> {
    conn.execute(
        "INSERT INTO tasks (
            id, title, status, kind, work_id, case_id, person_id, due_at, created_at, updated_at
        ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
        params![
            t.id,
            t.title,
            t.status,
            t.kind,
            t.work_id,
            t.case_id,
            t.person_id,
            t.due_at,
            t.created_at,
            t.updated_at
        ],
    )?;
    Ok(())
}

pub fn list_tasks_for_case(conn: &Connection, case_id: &str) -> Result<Vec<Task>> {
    let mut stmt = conn.prepare(
        "SELECT id, title, status, kind, work_id, case_id, person_id, due_at, created_at, updated_at
         FROM tasks WHERE case_id = ?1 ORDER BY created_at DESC",
    )?;
    let rows = stmt.query_map([case_id], row_task)?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

pub fn set_task_status(conn: &Connection, id: &str, status: &str) -> Result<bool> {
    let st = if status.trim() == "done" { "done" } else { "open" };
    let n = conn.execute(
        "UPDATE tasks SET status = ?1, updated_at = ?2 WHERE id = ?3",
        params![st, now(), id],
    )?;
    Ok(n > 0)
}

pub fn list_tasks_for_work(conn: &Connection, work_id: &str) -> Result<Vec<Task>> {
    let mut stmt = conn.prepare(
        "SELECT id, title, status, kind, work_id, case_id, person_id, due_at, created_at, updated_at
         FROM tasks WHERE work_id = ?1 ORDER BY created_at DESC",
    )?;
    let rows = stmt.query_map([work_id], row_task)?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

fn row_task(r: &rusqlite::Row<'_>) -> rusqlite::Result<Task> {
    Ok(Task {
        id: r.get(0)?,
        title: r.get(1)?,
        status: r.get(2)?,
        kind: r.get(3)?,
        work_id: r.get(4)?,
        case_id: r.get(5)?,
        person_id: r.get(6)?,
        due_at: r.get(7)?,
        created_at: r.get(8)?,
        updated_at: r.get(9)?,
    })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Decision {
    pub id: String,
    pub body: String,
    pub reason: String,
    pub actor: String,
    pub decided_at: String,
    pub case_id: Option<String>,
    pub work_id: Option<String>,
    pub created_at: String,
}

impl Decision {
    pub fn new(body: impl Into<String>) -> Self {
        let t = now();
        Self {
            id: nid("dec"),
            body: body.into(),
            reason: String::new(),
            actor: String::new(),
            decided_at: t.clone(),
            case_id: None,
            work_id: None,
            created_at: t,
        }
    }
}

pub fn insert_decision(conn: &Connection, d: &Decision) -> Result<()> {
    conn.execute(
        "INSERT INTO decisions (
            id, body, reason, actor, decided_at, case_id, work_id, created_at
        ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
        params![
            d.id,
            d.body,
            d.reason,
            d.actor,
            d.decided_at,
            d.case_id,
            d.work_id,
            d.created_at
        ],
    )?;
    if let Some(cid) = d.case_id.as_deref() {
        let body = if d.reason.trim().is_empty() {
            d.body.clone()
        } else {
            format!("{}：{}", d.body, d.reason)
        };
        let exists: i32 = conn.query_row(
            "SELECT COUNT(*) FROM memories WHERE scope = ?1 AND scope_id = ?2 AND source = ?3 AND content = ?4",
            params![MEM_CASE, cid, SRC_DECISION_DERIVED, body],
            |r| r.get(0),
        )?;
        if exists == 0 {
            let mut mem = DomainMemory::new(MEM_CASE, body, SRC_DECISION_DERIVED);
            mem.scope_id = Some(cid.into());
            mem.mem_type = "decision".into();
            insert_memory(conn, &mem)?;
        }
    }
    Ok(())
}

pub fn list_decisions_for_case(conn: &Connection, case_id: &str) -> Result<Vec<Decision>> {
    let mut stmt = conn.prepare(
        "SELECT id, body, reason, actor, decided_at, case_id, work_id, created_at
         FROM decisions WHERE case_id = ?1 ORDER BY decided_at DESC",
    )?;
    let rows = stmt.query_map([case_id], |r| {
        Ok(Decision {
            id: r.get(0)?,
            body: r.get(1)?,
            reason: r.get(2)?,
            actor: r.get(3)?,
            decided_at: r.get(4)?,
            case_id: r.get(5)?,
            work_id: r.get(6)?,
            created_at: r.get(7)?,
        })
    })?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Output {
    pub id: String,
    pub kind: String,
    pub title: String,
    pub material_id: Option<String>,
    pub work_id: Option<String>,
    pub case_id: Option<String>,
    pub created_at: String,
}

impl Output {
    pub fn new(kind: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            id: nid("out"),
            kind: kind.into(),
            title: title.into(),
            material_id: None,
            work_id: None,
            case_id: None,
            created_at: now(),
        }
    }
}

pub fn insert_output(conn: &Connection, o: &Output) -> Result<()> {
    conn.execute(
        "INSERT INTO outputs (id, kind, title, material_id, work_id, case_id, created_at)
         VALUES (?1,?2,?3,?4,?5,?6,?7)",
        params![
            o.id,
            o.kind,
            o.title,
            o.material_id,
            o.work_id,
            o.case_id,
            o.created_at
        ],
    )?;
    Ok(())
}

fn row_output(r: &rusqlite::Row<'_>) -> rusqlite::Result<Output> {
    Ok(Output {
        id: r.get(0)?,
        kind: r.get(1)?,
        title: r.get(2)?,
        material_id: r.get(3)?,
        work_id: r.get(4)?,
        case_id: r.get(5)?,
        created_at: r.get(6)?,
    })
}

pub fn list_outputs_for_case(conn: &Connection, case_id: &str) -> Result<Vec<Output>> {
    let mut stmt = conn.prepare(
        "SELECT id, kind, title, material_id, work_id, case_id, created_at
         FROM outputs WHERE case_id = ?1 ORDER BY created_at DESC",
    )?;
    let rows = stmt.query_map([case_id], row_output)?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

pub fn list_outputs_for_work(conn: &Connection, work_id: &str) -> Result<Vec<Output>> {
    let mut stmt = conn.prepare(
        "SELECT id, kind, title, material_id, work_id, case_id, created_at
         FROM outputs WHERE work_id = ?1 ORDER BY created_at DESC",
    )?;
    let rows = stmt.query_map([work_id], row_output)?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

/// Completing a piece of work writes an Output if this work has none yet.
/// Word export inserts its own row (file is another deliverable); this does not duplicate.
pub fn ensure_output_for_work(conn: &Connection, work: &crate::models::Work) -> Result<Output> {
    if let Some(existing) = list_outputs_for_work(conn, &work.id)?.into_iter().next() {
        return Ok(existing);
    }
    let title = {
        let t = work.title.trim();
        if t.is_empty() {
            let label = crate::models::kind_label_zh(&work.kind);
            if label.is_empty() {
                "工作成果".into()
            } else {
                label.to_string()
            }
        } else {
            t.to_string()
        }
    };
    let kind = if work.kind.trim().is_empty() {
        "work_product".into()
    } else {
        work.kind.clone()
    };
    let mut o = Output::new(kind, title);
    o.work_id = Some(work.id.clone());
    o.case_id = work.case_id.clone();
    insert_output(conn, &o)?;
    Ok(o)
}

pub fn latest_output_title_by_work(conn: &Connection) -> Result<std::collections::HashMap<String, String>> {
    let mut stmt = conn.prepare(
        "SELECT work_id, title FROM outputs
         WHERE work_id IS NOT NULL AND work_id != ''
         ORDER BY created_at ASC",
    )?;
    let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
    let mut map = std::collections::HashMap::new();
    for r in rows {
        let (wid, title) = r?;
        map.insert(wid, title);
    }
    Ok(map)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentRun {
    pub id: String,
    pub work_id: Option<String>,
    pub task_id: Option<String>,
    pub case_id: Option<String>,
    pub input_context: String,
    pub materials_json: String,
    pub knowledge_json: String,
    pub tools_json: String,
    pub result: String,
    pub decisions_json: String,
    pub trace_json: String,
    pub created_at: String,
}

impl AgentRun {
    pub fn new() -> Self {
        Self {
            id: nid("run"),
            work_id: None,
            task_id: None,
            case_id: None,
            input_context: String::new(),
            materials_json: "[]".into(),
            knowledge_json: "[]".into(),
            tools_json: "[]".into(),
            result: String::new(),
            decisions_json: "[]".into(),
            trace_json: "{}".into(),
            created_at: now(),
        }
    }
}

pub fn insert_agent_run(conn: &Connection, r: &AgentRun) -> Result<()> {
    conn.execute(
        "INSERT INTO agent_runs (
            id, work_id, task_id, case_id, input_context, materials_json,
            knowledge_json, tools_json, result, decisions_json, trace_json, created_at
        ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12)",
        params![
            r.id,
            r.work_id,
            r.task_id,
            r.case_id,
            r.input_context,
            r.materials_json,
            r.knowledge_json,
            r.tools_json,
            r.result,
            r.decisions_json,
            r.trace_json,
            r.created_at
        ],
    )?;
    Ok(())
}

pub fn list_agent_runs_for_case(conn: &Connection, case_id: &str) -> Result<Vec<AgentRun>> {
    let mut stmt = conn.prepare(
        "SELECT id, work_id, task_id, case_id, input_context, materials_json,
                knowledge_json, tools_json, result, decisions_json, trace_json, created_at
         FROM agent_runs WHERE case_id = ?1 ORDER BY created_at DESC",
    )?;
    let rows = stmt.query_map([case_id], |r| {
        Ok(AgentRun {
            id: r.get(0)?,
            work_id: r.get(1)?,
            task_id: r.get(2)?,
            case_id: r.get(3)?,
            input_context: r.get(4)?,
            materials_json: r.get(5)?,
            knowledge_json: r.get(6)?,
            tools_json: r.get(7)?,
            result: r.get(8)?,
            decisions_json: r.get(9)?,
            trace_json: r.get(10)?,
            created_at: r.get(11)?,
        })
    })?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DomainMemory {
    pub id: String,
    pub scope: String,
    pub scope_id: Option<String>,
    pub mem_type: String,
    pub content: String,
    pub importance: f64,
    pub confidence: f64,
    pub source: String,
    pub tags_json: String,
    pub created_at: String,
    pub updated_at: String,
    pub expires_at: Option<String>,
}

impl DomainMemory {
    pub fn new(scope: impl Into<String>, content: impl Into<String>, source: impl Into<String>) -> Self {
        let t = now();
        let scope = scope.into();
        let scope_id = match scope.as_str() {
            MEM_PERSONAL => Some(PERSON_LOCAL.into()),
            _ => None,
        };
        Self {
            id: nid("mem"),
            scope,
            scope_id,
            mem_type: String::new(),
            content: content.into(),
            importance: 1.0,
            confidence: 1.0,
            source: source.into(),
            tags_json: "[]".into(),
            created_at: t.clone(),
            updated_at: t,
            expires_at: None,
        }
    }
}

/// Source weight: explicit > decision-derived > imported > inferred. Never equalize inferred with explicit.
pub fn memory_source_weight(source: &str) -> f64 {
    match source {
        SRC_USER_EXPLICIT => 1.0,
        SRC_DECISION_DERIVED => 0.9,
        SRC_IMPORTED => 0.6,
        SRC_INFERRED => 0.3,
        _ => 0.4,
    }
}

pub fn memory_rank(m: &DomainMemory) -> f64 {
    memory_source_weight(&m.source) * m.confidence.clamp(0.0, 1.0) * m.importance.clamp(0.0, 1.0)
}

pub fn insert_memory(conn: &Connection, m: &DomainMemory) -> Result<()> {
    conn.execute(
        "INSERT INTO memories (
            id, scope, scope_id, mem_type, content, importance, confidence, source,
            tags_json, created_at, updated_at, expires_at
        ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12)",
        params![
            m.id,
            m.scope,
            m.scope_id,
            m.mem_type,
            m.content,
            m.importance,
            m.confidence,
            m.source,
            m.tags_json,
            m.created_at,
            m.updated_at,
            m.expires_at
        ],
    )?;
    let _ = conn.execute(
        "INSERT INTO memories_fts (memory_id, content) VALUES (?1, ?2)",
        params![m.id, m.content],
    );
    upsert_memory_index(conn, &m.id)?;
    Ok(())
}

pub fn upsert_memory_index(conn: &Connection, memory_id: &str) -> Result<()> {
    conn.execute(
        "INSERT INTO memory_index (memory_id, embedding_rel, dim, updated_at)
         VALUES (?1, ?2, 0, ?3)
         ON CONFLICT(memory_id) DO UPDATE SET updated_at = excluded.updated_at",
        params![
            memory_id,
            format!("indexes/vector/{memory_id}"),
            now()
        ],
    )?;
    Ok(())
}

/// Rebuild index rows from memories. Vector payloads are later; the row is the L1 index fact.
pub fn sync_memory_index(conn: &Connection) -> Result<()> {
    conn.execute(
        "INSERT OR IGNORE INTO memory_index (memory_id, embedding_rel, dim, updated_at)
         SELECT id, 'indexes/vector/' || id, 0, updated_at FROM memories",
        [],
    )?;
    Ok(())
}

fn row_memory(r: &rusqlite::Row<'_>) -> rusqlite::Result<DomainMemory> {
    Ok(DomainMemory {
        id: r.get(0)?,
        scope: r.get(1)?,
        scope_id: r.get(2)?,
        mem_type: r.get(3)?,
        content: r.get(4)?,
        importance: r.get(5)?,
        confidence: r.get(6)?,
        source: r.get(7)?,
        tags_json: r.get(8)?,
        created_at: r.get(9)?,
        updated_at: r.get(10)?,
        expires_at: r.get(11)?,
    })
}

pub fn list_memories(
    conn: &Connection,
    scope: Option<&str>,
    scope_id: Option<&str>,
) -> Result<Vec<DomainMemory>> {
    let mut sql = String::from(
        "SELECT id, scope, scope_id, mem_type, content, importance, confidence, source,
                tags_json, created_at, updated_at, expires_at
         FROM memories WHERE 1=1",
    );
    if scope.is_some() {
        sql.push_str(" AND scope = ?1");
    }
    if scope_id.is_some() {
        sql.push_str(if scope.is_some() {
            " AND scope_id = ?2"
        } else {
            " AND scope_id = ?1"
        });
    }
    sql.push_str(" ORDER BY updated_at DESC");
    let mut stmt = conn.prepare(&sql)?;
    let rows = match (scope, scope_id) {
        (Some(l), Some(c)) => stmt.query_map(params![l, c], row_memory)?,
        (Some(l), None) => stmt.query_map(params![l], row_memory)?,
        (None, Some(c)) => stmt.query_map(params![c], row_memory)?,
        (None, None) => stmt.query_map([], row_memory)?,
    };
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Experience {
    pub id: String,
    pub scope: String,
    pub scope_id: Option<String>,
    pub pattern: String,
    pub situation: String,
    pub approach: String,
    pub outcome: String,
    pub lesson: String,
    pub confidence: f64,
    pub source_cases_json: String,
    pub created_at: String,
    pub updated_at: String,
}

impl Experience {
    pub fn new(scope: impl Into<String>) -> Self {
        let t = now();
        Self {
            id: nid("exp"),
            scope: scope.into(),
            scope_id: None,
            pattern: String::new(),
            situation: String::new(),
            approach: String::new(),
            outcome: String::new(),
            lesson: String::new(),
            confidence: 0.0,
            source_cases_json: "[]".into(),
            created_at: t.clone(),
            updated_at: t,
        }
    }
}

pub fn insert_experience(conn: &Connection, e: &Experience) -> Result<()> {
    conn.execute(
        "INSERT INTO experiences (
            id, scope, scope_id, pattern, situation, approach, outcome, lesson,
            confidence, source_cases_json, created_at, updated_at
        ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12)",
        params![
            e.id,
            e.scope,
            e.scope_id,
            e.pattern,
            e.situation,
            e.approach,
            e.outcome,
            e.lesson,
            e.confidence,
            e.source_cases_json,
            e.created_at,
            e.updated_at
        ],
    )?;
    Ok(())
}

pub fn list_experiences(conn: &Connection, scope: Option<&str>) -> Result<Vec<Experience>> {
    let sql = if scope.is_some() {
        "SELECT id, scope, scope_id, pattern, situation, approach, outcome, lesson,
                confidence, source_cases_json, created_at, updated_at
         FROM experiences WHERE scope = ?1 ORDER BY updated_at DESC"
    } else {
        "SELECT id, scope, scope_id, pattern, situation, approach, outcome, lesson,
                confidence, source_cases_json, created_at, updated_at
         FROM experiences ORDER BY updated_at DESC"
    };
    let mut stmt = conn.prepare(sql)?;
    let map = |r: &rusqlite::Row<'_>| {
        Ok(Experience {
            id: r.get(0)?,
            scope: r.get(1)?,
            scope_id: r.get(2)?,
            pattern: r.get(3)?,
            situation: r.get(4)?,
            approach: r.get(5)?,
            outcome: r.get(6)?,
            lesson: r.get(7)?,
            confidence: r.get(8)?,
            source_cases_json: r.get(9)?,
            created_at: r.get(10)?,
            updated_at: r.get(11)?,
        })
    };
    let rows = if let Some(s) = scope {
        stmt.query_map(params![s], map)?
    } else {
        stmt.query_map([], map)?
    };
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

pub fn write_case_snapshot(conn: &Connection, case_id: &str, json: &str) -> Result<()> {
    crate::case_model::rebuild_case_snapshot(conn, case_id)?;
    let t = now();
    conn.execute(
        "UPDATE case_snapshots SET snapshot_json = ?1, updated_at = ?2 WHERE case_id = ?3",
        params![json, t, case_id],
    )?;
    Ok(())
}

pub fn get_case_snapshot(conn: &Connection, case_id: &str) -> Result<Option<String>> {
    let mut stmt = conn.prepare("SELECT snapshot_json FROM case_snapshots WHERE case_id = ?1")?;
    Ok(stmt.query_row([case_id], |r| r.get(0)).optional()?)
}

pub use crate::case_model::{
    case_state_from_tables, insert_case_communication, insert_case_evidence, insert_case_fact,
    insert_case_issue, insert_case_legal_basis, insert_case_party, insert_case_strategy,
    insert_case_timeline, list_case_communications, list_case_evidence, list_case_facts,
    list_case_issues, list_case_legal_basis, list_case_parties, list_case_strategy,
    list_case_timeline, load_case_workspace, rebuild_case_snapshot, rebuild_derived_case,
    replace_case_parties, replace_case_workspace, replace_facts_issues, save_case_workspace,
    set_case_stage, apply_case_patch, confirm_case_fact, delete_case_board_item, record_case_evidence,
    CaseCommunicationRow, CaseEvidenceRow, CaseEvidenceWrite, CaseFactRow, CaseIssueRow,
    CaseLegalBasisRow, CasePartyRow, CaseStrategyRow, CaseTimelineRow, CaseWorkspaceView,
    CaseWorkspaceWrite,
};

/// Compat UI still posts a 4-block state; tables are source of truth, JSON is derived.
pub fn sync_from_case_state(conn: &Connection, case_id: &str, st: &CaseState) -> Result<()> {
    for f in &st.facts {
        insert_case_fact(conn, case_id, f, "unconfirmed")?;
    }
    for i in &st.issues {
        insert_case_issue(conn, case_id, i)?;
    }
    for d in &st.decisions {
        let exists: i32 = conn.query_row(
            "SELECT COUNT(*) FROM decisions WHERE case_id = ?1 AND body = ?2",
            params![case_id, d.text],
            |r| r.get(0),
        )?;
        if exists == 0 {
            let mut dec = Decision::new(d.text.clone());
            dec.case_id = Some(case_id.into());
            dec.actor = "lawyer".into();
            if !d.at.is_empty() {
                dec.decided_at = d.at.clone();
            }
            insert_decision(conn, &dec)?;
        }
    }
    for t in &st.tasks {
        let exists: i32 = conn.query_row(
            "SELECT COUNT(*) FROM tasks WHERE case_id = ?1 AND title = ?2",
            params![case_id, t.title],
            |r| r.get(0),
        )?;
        if exists == 0 {
            let mut task = Task::new(t.title.clone());
            task.case_id = Some(case_id.into());
            task.status = t.status.clone();
            insert_task(conn, &task)?;
        } else {
            conn.execute(
                "UPDATE tasks SET status = ?1, updated_at = ?2 WHERE case_id = ?3 AND title = ?4",
                params![t.status, now(), case_id, t.title],
            )?;
        }
    }
    crate::case_model::rebuild_derived_case(conn, case_id)?;
    Ok(())
}

pub fn memories_for_context(
    conn: &Connection,
    case_id: Option<&str>,
) -> Result<Vec<DomainMemory>> {
    let mut all = list_memories(conn, Some(MEM_PERSONAL), Some(PERSON_LOCAL))?;
    if let Some(cid) = case_id.filter(|s| !s.is_empty()) {
        all.extend(list_memories(conn, Some(MEM_CASE), Some(cid))?);
        all.extend(list_memories(conn, Some(MEM_ORG), Some(ORG_LOCAL))?);
    }
    all.retain(|m| m.source != SRC_INFERRED);
    all.sort_by(|a, b| {
        memory_rank(b)
            .partial_cmp(&memory_rank(a))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    Ok(all)
}

pub fn search_memories_fts(conn: &Connection, query: &str) -> Result<Vec<String>> {
    let q = query.trim();
    if q.is_empty() {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    if let Ok(mut stmt) = conn.prepare(
        "SELECT memory_id FROM memories_fts WHERE memories_fts MATCH ?1 LIMIT 20",
    ) {
        if let Ok(rows) = stmt.query_map([q], |r| r.get::<_, String>(0)) {
            for r in rows.flatten() {
                out.push(r);
            }
        }
    }
    if out.is_empty() {
        let like = format!("%{q}%");
        let mut stmt = conn.prepare(
            "SELECT id FROM memories WHERE content LIKE ?1 ORDER BY updated_at DESC LIMIT 20",
        )?;
        let rows = stmt.query_map([like], |r| r.get::<_, String>(0))?;
        for r in rows {
            out.push(r?);
        }
    }
    Ok(out)
}

pub fn link_knowledge(
    conn: &Connection,
    material_id: &str,
    knowledge_id: &str,
    kind: &str,
) -> Result<()> {
    if material_id.trim().is_empty() || knowledge_id.trim().is_empty() {
        return Ok(());
    }
    conn.execute(
        "INSERT OR IGNORE INTO knowledge_links (material_id, knowledge_id, knowledge_kind)
         VALUES (?1,?2,?3)",
        params![material_id, knowledge_id, kind],
    )?;
    Ok(())
}

/// Knowledge is reusable only after confirm. Material stays Material until this is called.
pub fn confirm_material_as_knowledge(
    conn: &Connection,
    material_id: &str,
    knowledge_id: &str,
    kind: &str,
) -> Result<()> {
    link_knowledge(conn, material_id, knowledge_id, kind)
}

pub fn add_material_rel(conn: &Connection, from_id: &str, to_id: &str, rel: &str) -> Result<()> {
    conn.execute(
        "INSERT OR IGNORE INTO material_rel (from_id, to_id, rel) VALUES (?1,?2,?3)",
        params![from_id, to_id, rel],
    )?;
    Ok(())
}

/// Chat material → case persistent (document: confirm to join case, no copy).
pub fn promote_material_to_case(conn: &Connection, material_id: &str, case_id: &str) -> Result<()> {
    conn.execute(
        "UPDATE materials SET persist = 'persistent' WHERE id = ?1",
        params![material_id],
    )?;
    crate::materials::link_case(conn, material_id, case_id)?;
    crate::rels::link_objects(
        conn,
        crate::rels::KIND_MATERIAL,
        material_id,
        crate::rels::REL_ATTACHED_TO,
        crate::rels::KIND_CASE,
        case_id,
    )?;
    Ok(())
}

/// 「记住这个」: Chat material → personal memory (document p.72), not knowledge.
pub fn remember_material_as_memory(
    conn: &Connection,
    material_id: &str,
    note: &str,
) -> Result<DomainMemory> {
    let title = crate::get_material(conn, material_id)?
        .map(|m| m.title)
        .unwrap_or_else(|| material_id.to_string());
    let body = if note.trim().is_empty() {
        format!("材料「{title}」需要记住")
    } else {
        note.trim().to_string()
    };
    let mut mem = DomainMemory::new(MEM_PERSONAL, body, SRC_USER_EXPLICIT);
    mem.mem_type = "material_note".into();
    insert_memory(conn, &mem)?;
    crate::rels::link_objects(
        conn,
        "memory",
        &mem.id,
        crate::rels::REL_REFERENCES,
        crate::rels::KIND_MATERIAL,
        material_id,
    )?;
    Ok(mem)
}

pub fn storage_layers(conn: &Connection) -> Result<Vec<(String, String, String)>> {
    let mut stmt = conn.prepare("SELECT name, layer, notes FROM storage_layers ORDER BY name")?;
    let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::apply_schema;
    use crate::models::{Material, Work, SRC_CASE_INPUT, SRC_CHAT_INPUT};
    use crate::{insert_case, insert_material, insert_work, list_unclassified, Case};

    fn mem() -> Connection {
        let c = Connection::open_in_memory().unwrap();
        apply_schema(&c).unwrap();
        c
    }

    #[test]
    fn l1_objects_roundtrip() {
        let db = mem();
        let person = ensure_local_person(&db).unwrap();
        assert_eq!(person.id, PERSON_LOCAL);

        let mut cse = Case::new("张三诉李四");
        cse.stage = "一审".into();
        insert_case(&db, &cse).unwrap();

        let mut w = Work::new_open("s1", "/tmp/a.jsonl");
        w.work_type = crate::models::WORK_TYPE_CASE.into();
        w.case_id = Some(cse.id.clone());
        insert_work(&db, &w).unwrap();

        let mut task = Task::new("准备庭审");
        task.kind = "准备庭审".into();
        task.case_id = Some(cse.id.clone());
        task.work_id = Some(w.id.clone());
        insert_task(&db, &task).unwrap();
        assert_eq!(list_tasks_for_case(&db, &cse.id).unwrap().len(), 1);

        let mut dec = Decision::new("暂不提交证据7");
        dec.reason = "可能暴露我方另一项事实".into();
        dec.actor = "律师".into();
        dec.case_id = Some(cse.id.clone());
        insert_decision(&db, &dec).unwrap();
        assert_eq!(list_decisions_for_case(&db, &cse.id).unwrap()[0].body, "暂不提交证据7");

        let mut out = Output::new("legal_opinion", "法律意见书");
        out.case_id = Some(cse.id.clone());
        insert_output(&db, &out).unwrap();
        assert_eq!(list_outputs_for_case(&db, &cse.id).unwrap().len(), 1);

        let mut run = AgentRun::new();
        run.case_id = Some(cse.id.clone());
        run.work_id = Some(w.id.clone());
        run.task_id = Some(task.id.clone());
        insert_agent_run(&db, &run).unwrap();
        assert_eq!(list_agent_runs_for_case(&db, &cse.id).unwrap().len(), 1);

        let mut mem = DomainMemory::new(MEM_CASE, "客户明确暂不接受调解", SRC_USER_EXPLICIT);
        mem.scope_id = Some(cse.id.clone());
        mem.confidence = 1.0;
        insert_memory(&db, &mem).unwrap();
        let mut inferred = DomainMemory::new(MEM_PERSONAL, "可能喜欢表格", SRC_INFERRED);
        inferred.confidence = 0.3;
        insert_memory(&db, &inferred).unwrap();
        let case_mem = list_memories(&db, Some(MEM_CASE), Some(&cse.id)).unwrap();
        assert!(case_mem.iter().any(|m| m.source == SRC_USER_EXPLICIT));
        assert!(case_mem.iter().any(|m| m.source == SRC_DECISION_DERIVED));
        assert!(memory_rank(&mem) > memory_rank(&inferred));

        let mut exp = Experience::new(MEM_CASE);
        exp.situation = "建设工程合同纠纷".into();
        exp.approach = "先建立付款时间线".into();
        insert_experience(&db, &exp).unwrap();
        assert_eq!(list_experiences(&db, Some(MEM_CASE)).unwrap().len(), 1);

        insert_case_party(&db, &cse.id, "张三", "原告").unwrap();
        insert_case_fact(&db, &cse.id, "合同于2024年签署", "confirmed").unwrap();
        insert_case_issue(&db, &cse.id, "合同是否成立").unwrap();
        insert_case_timeline(&db, &cse.id, "2024-03-01", "签订合同").unwrap();
        assert_eq!(list_case_parties(&db, &cse.id).unwrap().len(), 1);
        assert_eq!(list_case_facts(&db, &cse.id).unwrap().len(), 1);
        assert_eq!(list_case_timeline(&db, &cse.id).unwrap().len(), 1);

        write_case_snapshot(&db, &cse.id, r#"{"stage":"一审"}"#).unwrap();
        assert!(get_case_snapshot(&db, &cse.id).unwrap().unwrap().contains("一审"));

        let mut mat = Material::new("微信.zip", SRC_CHAT_INPUT, "materials/x/a.zip", "application/zip", "abc");
        mat.persist = crate::models::PERSIST_TEMPORARY.into();
        insert_material(&db, &mat).unwrap();
        crate::link_work(&db, &mat.id, &w.id).unwrap();
        assert_eq!(list_unclassified(&db).unwrap().len(), 0);
        promote_material_to_case(&db, &mat.id, &cse.id).unwrap();
        let got = crate::get_material(&db, &mat.id).unwrap().unwrap();
        assert_eq!(got.persist, crate::models::PERSIST_PERSISTENT);

        add_material_rel(&db, &mat.id, &mat.id, "derived_from").unwrap();
        link_knowledge(&db, &mat.id, "rule_1", "rule").unwrap();

        let layers = storage_layers(&db).unwrap();
        assert!(layers.iter().any(|(n, l, _)| n == "works" && l == "sot"));
        assert!(layers.iter().any(|(n, l, _)| n == "case_snapshots" && l == "derived"));
        assert!(layers.iter().any(|(n, l, _)| n == "law_corpus" && l == "sot_external"));
        assert!(layers.iter().any(|(n, l, _)| n == "knowledge.db" && l == "sot_external"));
        assert!(layers.iter().any(|(n, l, _)| n == "memory_index" && l == "index"));
        assert!(layers.iter().any(|(n, l, _)| n == "cache/" && l == "cache"));

        let knowledge_in_work: i32 = db
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name IN ('knowledge','kb_entries','statutes')",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(knowledge_in_work, 0, "knowledge/law must not live in lebi.db");
    }

    #[test]
    fn chat_material_stays_temporary_until_promoted() {
        let db = mem();
        let cse = Case::new("张三案");
        insert_case(&db, &cse).unwrap();
        let w = Work::new_open("s1", "/tmp/a.jsonl");
        insert_work(&db, &w).unwrap();
        let mut mat = Material::new(
            "周报.docx",
            SRC_CHAT_INPUT,
            "materials/x/a.docx",
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
            "hash1",
        );
        mat.persist = crate::models::PERSIST_TEMPORARY.into();
        mat.tech_type = crate::infer_tech_type(&mat.mime).into();
        mat.biz_type = crate::infer_biz_type(&mat.title, &mat.role).into();
        insert_material(&db, &mat).unwrap();
        crate::link_work(&db, &mat.id, &w.id).unwrap();
        assert!(crate::list_for_case(&db, &cse.id).unwrap().is_empty());
        promote_material_to_case(&db, &mat.id, &cse.id).unwrap();
        let got = crate::get_material(&db, &mat.id).unwrap().unwrap();
        assert_eq!(got.persist, crate::models::PERSIST_PERSISTENT);
        assert_eq!(crate::list_for_case(&db, &cse.id).unwrap().len(), 1);
    }

    #[test]
    fn l1_full_contract_no_omissions() {
        let db = mem();
        ensure_local_org(&db).unwrap();
        let person = ensure_local_person(&db).unwrap();
        assert!(!person.to_prompt().is_empty());

        let cse = Case::new("张三诉李四");
        insert_case(&db, &cse).unwrap();
        replace_case_parties(&db, &cse.id, &[("张三".into(), "原告".into()), ("李四".into(), "被告".into())]).unwrap();
        insert_case_fact(&db, &cse.id, "合同于2024年签署", "confirmed").unwrap();
        insert_case_issue(&db, &cse.id, "是否构成违约").unwrap();
        insert_case_legal_basis(&db, &cse.id, "statute", "民法典585条", "违约金").unwrap();
        insert_case_strategy(&db, &cse.id, "claim", "先建付款时间线").unwrap();
        insert_case_communication(&db, &cse.id, "2026-01-01", "email", "客户确认暂不调解").unwrap();
        let fid = list_case_facts(&db, &cse.id).unwrap()[0].0.clone();

        let mut mat = Material::new("合同.pdf", SRC_CASE_INPUT, "materials/original/x.pdf", "application/pdf", "h1");
        mat.role = crate::models::ROLE_FACT_SOURCE.into();
        mat.layer = crate::models::LAYER_INPUT.into();
        insert_material(&db, &mat).unwrap();
        crate::put_material_text(&db, &mat.id, "合同全文……").unwrap();
        insert_case_evidence(&db, &cse.id, &mat.id, Some(&fid), "supports").unwrap();
        crate::link_material_references_statute(&db, &mat.id, "civil_585").unwrap();

        rebuild_case_snapshot(&db, &cse.id).unwrap();
        let snap = get_case_snapshot(&db, &cse.id).unwrap().unwrap();
        assert!(snap.contains("合同于2024年签署"));
        assert_eq!(list_case_parties(&db, &cse.id).unwrap().len(), 2);
        assert_eq!(list_case_evidence(&db, &cse.id).unwrap().len(), 1);
        assert_eq!(list_case_legal_basis(&db, &cse.id).unwrap().len(), 1);
        assert_eq!(list_case_strategy(&db, &cse.id).unwrap().len(), 1);
        assert_eq!(list_case_communications(&db, &cse.id).unwrap().len(), 1);

        let mem = remember_material_as_memory(&db, &mat.id, "客户要记住这份合同").unwrap();
        assert_eq!(mem.source, SRC_USER_EXPLICIT);
        let inferred = DomainMemory::new(MEM_PERSONAL, "可能喜欢表格", SRC_INFERRED);
        insert_memory(&db, &inferred).unwrap();
        let ctx = memories_for_context(&db, Some(&cse.id)).unwrap();
        assert!(ctx.iter().all(|m| m.source != SRC_INFERRED));
        assert!(ctx.iter().any(|m| m.content.contains("记住")));

        let hits = search_memories_fts(&db, "合同").unwrap();
        assert!(!hits.is_empty());

        let layers = storage_layers(&db).unwrap();
        assert!(layers.iter().any(|(n, l, _)| n == "material_versions" && l == "sot"));
        assert!(layers.iter().any(|(n, l, _)| n == "case_evidence" && l == "sot"));
        assert!(layers.iter().any(|(n, l, _)| n == "memories_fts" && l == "index"));
        assert!(layers.iter().any(|(n, l, _)| n == "materials/original" && l == "sot"));
        assert!(layers.iter().any(|(n, l, _)| n == "cache/context" && l == "cache"));
    }

    #[test]
    fn person_save_roundtrip_and_clear() {
        let db = mem();
        let mut p = ensure_local_person(&db).unwrap();
        p.name = "张律师".into();
        p.practice_areas_json = r#"["劳动争议"]"#.into();
        p.specialties_json = r#"["庭审准备"]"#.into();
        p.analysis_habit = "先结论后理由".into();
        p.doc_structure = "事实-争点-请求".into();
        p.expression = "短句".into();
        save_person(&db, &p).unwrap();

        let got = get_person(&db, PERSON_LOCAL).unwrap().unwrap();
        assert_eq!(got.name, "张律师");
        assert_eq!(got.analysis_habit, "先结论后理由");
        let prompt = person_turn_prompt(&db).unwrap();
        assert!(prompt.contains("张律师"));
        assert!(prompt.contains("先结论后理由"));
        assert!(prompt.contains("庭审准备"));
        assert!(prompt.contains("Person，工作主体"));
        assert!(!prompt.contains("用户身份"));

        let mut cleared = got;
        cleared.analysis_habit.clear();
        save_person(&db, &cleared).unwrap();
        let again = get_person(&db, PERSON_LOCAL).unwrap().unwrap();
        assert!(again.analysis_habit.is_empty());
        assert!(!person_turn_prompt(&db).unwrap().contains("先结论后理由"));
        assert_eq!(again.name, "张律师");
    }

    #[test]
    fn import_yaml_does_not_clobber_saved_person() {
        let db = mem();
        let mut p = ensure_local_person(&db).unwrap();
        p.name = "表里的律师".into();
        p.analysis_habit = "先建时间线".into();
        save_person(&db, &p).unwrap();
        import_identity_yaml(
            &db,
            "yaml里的名字",
            "lawyer",
            r#"["合同"]"#,
            "[]",
            "detailed",
            5,
        )
        .unwrap();
        let got = get_person(&db, PERSON_LOCAL).unwrap().unwrap();
        assert_eq!(got.name, "表里的律师");
        assert_eq!(got.analysis_habit, "先建时间线");
        assert!(!got.practice_areas_json.contains("合同"));
    }

    #[test]
    fn completing_work_writes_one_output() {
        let db = mem();
        let mut w = Work::new_open("s1", "/tmp/a.jsonl");
        w.title = "张三劳动意见".into();
        w.kind = crate::models::KIND_MEMO.into();
        insert_work(&db, &w).unwrap();
        let o = ensure_output_for_work(&db, &w).unwrap();
        assert_eq!(o.title, "张三劳动意见");
        assert_eq!(o.kind, crate::models::KIND_MEMO);
        assert_eq!(o.work_id.as_deref(), Some(w.id.as_str()));
        let again = ensure_output_for_work(&db, &w).unwrap();
        assert_eq!(again.id, o.id);
        assert_eq!(list_outputs_for_work(&db, &w.id).unwrap().len(), 1);
    }

    #[test]
    fn ensure_does_not_replace_exported_output() {
        let db = mem();
        let cse = Case::new("张三案");
        insert_case(&db, &cse).unwrap();
        let mut w = Work::new_open("s1", "/tmp/a.jsonl");
        w.title = "意见".into();
        w.case_id = Some(cse.id.clone());
        insert_work(&db, &w).unwrap();
        let mut exported = Output::new("legal_opinion", "意见书.docx");
        exported.work_id = Some(w.id.clone());
        exported.case_id = Some(cse.id.clone());
        exported.material_id = Some("mat_x".into());
        insert_output(&db, &exported).unwrap();
        let got = ensure_output_for_work(&db, &w).unwrap();
        assert_eq!(got.id, exported.id);
        assert_eq!(got.material_id.as_deref(), Some("mat_x"));
        assert_eq!(list_outputs_for_case(&db, &cse.id).unwrap().len(), 1);
        let titles = latest_output_title_by_work(&db).unwrap();
        assert_eq!(titles.get(&w.id).map(String::as_str), Some("意见书.docx"));
    }

    #[test]
    fn insert_memory_writes_index_row() {
        let db = mem();
        let mem = DomainMemory::new(MEM_PERSONAL, "先结论", SRC_USER_EXPLICIT);
        insert_memory(&db, &mem).unwrap();
        let n: i32 = db
            .query_row(
                "SELECT COUNT(*) FROM memory_index WHERE memory_id = ?1",
                [&mem.id],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(n, 1);
        let rel: String = db
            .query_row(
                "SELECT embedding_rel FROM memory_index WHERE memory_id = ?1",
                [&mem.id],
                |r| r.get(0),
            )
            .unwrap();
        assert!(rel.contains(&mem.id));
    }

    #[test]
    fn work_task_roundtrip_and_done() {
        let db = mem();
        let w = Work::new_open("s1", "/tmp/a.jsonl");
        insert_work(&db, &w).unwrap();
        let mut t = Task::new("调取流水");
        t.work_id = Some(w.id.clone());
        t.kind = "调查".into();
        insert_task(&db, &t).unwrap();
        assert_eq!(list_tasks_for_work(&db, &w.id).unwrap().len(), 1);
        assert!(set_task_status(&db, &t.id, "done").unwrap());
        assert_eq!(list_tasks_for_work(&db, &w.id).unwrap()[0].status, "done");
    }
}
