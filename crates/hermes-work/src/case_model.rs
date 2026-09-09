//! Structured case fields — source of truth (document p.196 / p.209).
//! JSON columns on `cases` are derived compat, not truth.
//! Case page reads via [`load_case_workspace`]; production writes are incremental
//! (`apply_case_patch` / board insert). [`save_case_workspace`] is crate-test only.

use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

use crate::case_state::{CaseDecision, CaseStatePatch, CaseTask};
use crate::db::Result;
use crate::domain::{nid, now};

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CasePartyRow {
    pub name: String,
    #[serde(default)]
    pub role: String,
    /// When this party entered the case. Not shown on the page.
    #[serde(default)]
    pub created_at: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CaseFactRow {
    #[serde(default)]
    pub id: String,
    pub body: String,
    #[serde(default)]
    pub status: String,
    /// When this fact entered the case. Not shown on the page.
    #[serde(default)]
    pub created_at: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CaseIssueRow {
    #[serde(default)]
    pub id: String,
    pub body: String,
    /// When this issue entered the case. Not shown on the page.
    #[serde(default)]
    pub created_at: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CaseTimelineRow {
    #[serde(default)]
    pub id: String,
    pub occurred_at: String,
    pub body: String,
    /// When this timeline row entered the case (not the event date).
    #[serde(default)]
    pub created_at: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CaseLegalBasisRow {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub citation: String,
    pub body: String,
    #[serde(default)]
    pub created_at: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CaseStrategyRow {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub kind: String,
    pub body: String,
    #[serde(default)]
    pub created_at: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CaseCommunicationRow {
    #[serde(default)]
    pub id: String,
    pub occurred_at: String,
    #[serde(default)]
    pub channel: String,
    pub body: String,
    #[serde(default)]
    pub created_at: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CaseEvidenceRow {
    #[serde(default)]
    pub id: String,
    pub material_id: String,
    #[serde(default)]
    pub fact_id: Option<String>,
    #[serde(default)]
    pub fact_body: String,
    #[serde(default)]
    pub stance: String,
    #[serde(default)]
    pub created_at: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CaseEvidenceWrite {
    pub material_id: String,
    #[serde(default)]
    pub fact_body: String,
    #[serde(default)]
    pub stance: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CaseWorkspaceView {
    pub id: String,
    pub title: String,
    pub cause: String,
    pub stage: String,
    pub parties: Vec<CasePartyRow>,
    pub facts: Vec<CaseFactRow>,
    pub issues: Vec<CaseIssueRow>,
    pub timeline: Vec<CaseTimelineRow>,
    pub legal_basis: Vec<CaseLegalBasisRow>,
    pub strategy: Vec<CaseStrategyRow>,
    pub communications: Vec<CaseCommunicationRow>,
    pub decisions: Vec<CaseDecision>,
    pub tasks: Vec<CaseTask>,
    pub evidence: Vec<CaseEvidenceRow>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CaseWorkspaceWrite {
    pub title: String,
    pub cause: String,
    pub stage: String,
    #[serde(default)]
    pub parties: Vec<CasePartyRow>,
    #[serde(default)]
    pub facts: Vec<CaseFactRow>,
    #[serde(default)]
    pub issues: Vec<String>,
    #[serde(default)]
    pub timeline: Vec<CaseTimelineRow>,
    #[serde(default)]
    pub legal_basis: Vec<CaseLegalBasisRow>,
    #[serde(default)]
    pub strategy: Vec<CaseStrategyRow>,
    #[serde(default)]
    pub communications: Vec<CaseCommunicationRow>,
    #[serde(default)]
    pub decisions: Vec<CaseDecision>,
    #[serde(default)]
    pub tasks: Vec<CaseTask>,
    #[serde(default)]
    pub evidence: Vec<CaseEvidenceWrite>,
}

fn fact_status(raw: &str) -> &'static str {
    if raw.trim() == "confirmed" {
        "confirmed"
    } else {
        "unconfirmed"
    }
}

fn evidence_stance(raw: &str) -> &'static str {
    if raw.trim() == "contradicts" {
        "contradicts"
    } else {
        "supports"
    }
}

pub fn insert_case_party(conn: &Connection, case_id: &str, name: &str, role: &str) -> Result<String> {
    let id = nid("pty");
    conn.execute(
        "INSERT INTO case_parties (id, case_id, name, role, extra_json, created_at)
         VALUES (?1,?2,?3,?4,'{}',?5)",
        params![id, case_id, name, role, now()],
    )?;
    Ok(id)
}

pub fn replace_case_parties(conn: &Connection, case_id: &str, parties: &[(String, String)]) -> Result<()> {
    let existing = list_case_parties(conn, case_id)?;
    let mut keep = std::collections::HashSet::<String>::new();
    for (name, role) in parties {
        let name = name.trim();
        if name.is_empty() {
            continue;
        }
        keep.insert(name.to_string());
        if let Some((id, _, old_role, _)) = existing.iter().find(|(_, n, _, _)| n == name) {
            if old_role != role {
                conn.execute(
                    "UPDATE case_parties SET role = ?1 WHERE id = ?2",
                    params![role, id],
                )?;
            }
        } else {
            insert_case_party(conn, case_id, name, role)?;
        }
    }
    for (id, name, _, _) in &existing {
        if !keep.contains(name) {
            conn.execute("DELETE FROM case_parties WHERE id = ?1", [id])?;
        }
    }
    Ok(())
}

pub fn list_case_parties(
    conn: &Connection,
    case_id: &str,
) -> Result<Vec<(String, String, String, String)>> {
    let mut stmt = conn.prepare(
        "SELECT id, name, role, created_at FROM case_parties WHERE case_id = ?1 ORDER BY created_at",
    )?;
    let rows = stmt.query_map([case_id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

pub fn insert_case_fact(conn: &Connection, case_id: &str, body: &str, status: &str) -> Result<String> {
    let id = nid("fct");
    let status = fact_status(status);
    // RETURNING id is the existing row on conflict — never a freshly minted unused UUID.
    let real: String = conn.query_row(
        "INSERT INTO case_facts (id, case_id, body, status, extra_json, created_at)
         VALUES (?1,?2,?3,?4,'{}',?5)
         ON CONFLICT(case_id, body) DO UPDATE SET
            status = CASE
                WHEN excluded.status = 'confirmed' THEN 'confirmed'
                ELSE case_facts.status
            END
         RETURNING id",
        params![id, case_id, body, status, now()],
        |r| r.get(0),
    )?;
    Ok(real)
}

pub fn confirm_case_fact(conn: &Connection, fact_id: &str) -> Result<bool> {
    let n = conn.execute(
        "UPDATE case_facts SET status = 'confirmed' WHERE id = ?1",
        [fact_id],
    )?;
    Ok(n > 0)
}

pub fn delete_case_board_item(conn: &Connection, kind: &str, id: &str) -> Result<bool> {
    let sql = match kind {
        "fact" => "DELETE FROM case_facts WHERE id = ?1",
        "issue" => "DELETE FROM case_issues WHERE id = ?1",
        "timeline" => "DELETE FROM case_timeline WHERE id = ?1",
        "basis" => "DELETE FROM case_legal_basis WHERE id = ?1",
        "strategy" => "DELETE FROM case_strategy WHERE id = ?1",
        "comm" => "DELETE FROM case_communications WHERE id = ?1",
        "decision" => "DELETE FROM decisions WHERE id = ?1",
        "task" => "DELETE FROM tasks WHERE id = ?1",
        "evidence" => "DELETE FROM case_evidence WHERE id = ?1",
        _ => return Ok(false),
    };
    let n = conn.execute(sql, [id])?;
    if kind == "fact" {
        let _ = conn.execute("DELETE FROM case_evidence WHERE fact_id = ?1", [id]);
    }
    Ok(n > 0)
}

/// Agent / board writes: append or update, never wipe other rows.
pub fn apply_case_patch(conn: &Connection, case_id: &str, patch: &CaseStatePatch) -> Result<()> {
    if let Some(stage) = patch.set_stage.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        conn.execute(
            "UPDATE cases SET stage = ?1, updated_at = ?2 WHERE id = ?3",
            params![stage, now(), case_id],
        )?;
    }
    if let Some(v) = &patch.add_facts {
        for s in v {
            let t = s.trim();
            if !t.is_empty() {
                insert_case_fact(conn, case_id, t, "unconfirmed")?;
            }
        }
    }
    if let Some(v) = &patch.remove_facts {
        for s in v {
            conn.execute(
                "DELETE FROM case_facts WHERE case_id = ?1 AND body = ?2",
                params![case_id, s.trim()],
            )?;
        }
    }
    if let Some(v) = &patch.confirm_facts {
        for s in v {
            conn.execute(
                "UPDATE case_facts SET status = 'confirmed' WHERE case_id = ?1 AND body = ?2",
                params![case_id, s.trim()],
            )?;
        }
    }
    if let Some(v) = &patch.add_issues {
        for s in v {
            let t = s.trim();
            if !t.is_empty() {
                insert_case_issue(conn, case_id, t)?;
            }
        }
    }
    if let Some(v) = &patch.remove_issues {
        for s in v {
            conn.execute(
                "DELETE FROM case_issues WHERE case_id = ?1 AND body = ?2",
                params![case_id, s.trim()],
            )?;
        }
    }
    if let Some(v) = &patch.add_decisions {
        for s in v {
            let t = s.trim();
            if t.is_empty() {
                continue;
            }
            let exists: i32 = conn.query_row(
                "SELECT COUNT(*) FROM decisions WHERE case_id = ?1 AND body = ?2",
                params![case_id, t],
                |r| r.get(0),
            )?;
            if exists == 0 {
                let mut dec = crate::domain::Decision::new(t);
                dec.case_id = Some(case_id.into());
                dec.actor = "律师".into();
                crate::domain::insert_decision(conn, &dec)?;
            }
        }
    }
    if let Some(v) = &patch.add_tasks {
        for s in v {
            let t = s.trim();
            if t.is_empty() {
                continue;
            }
            let exists: i32 = conn.query_row(
                "SELECT COUNT(*) FROM tasks WHERE case_id = ?1 AND title = ?2",
                params![case_id, t],
                |r| r.get(0),
            )?;
            if exists == 0 {
                let mut task = crate::domain::Task::new(t);
                task.case_id = Some(case_id.into());
                crate::domain::insert_task(conn, &task)?;
            }
        }
    }
    if let Some(v) = &patch.set_task_status {
        for t in v {
            let title = t.title.trim();
            if title.is_empty() {
                continue;
            }
            let st = if t.status.trim() == "done" { "done" } else { "open" };
            conn.execute(
                "UPDATE tasks SET status = ?1, updated_at = ?2 WHERE case_id = ?3 AND title = ?4",
                params![st, now(), case_id, title],
            )?;
        }
    }
    if let Some(v) = &patch.add_timeline {
        for row in v {
            let body = row.body.trim();
            if !body.is_empty() {
                insert_case_timeline(conn, case_id, row.occurred_at.trim(), body)?;
            }
        }
    }
    if let Some(v) = &patch.add_legal_basis {
        for row in v {
            if row.body.trim().is_empty() && row.citation.trim().is_empty() {
                continue;
            }
            insert_case_legal_basis(
                conn,
                case_id,
                row.kind.trim(),
                row.citation.trim(),
                row.body.trim(),
            )?;
        }
    }
    if let Some(v) = &patch.add_strategy {
        for row in v {
            let body = row.body.trim();
            if !body.is_empty() {
                insert_case_strategy(conn, case_id, row.kind.trim(), body)?;
            }
        }
    }
    if let Some(v) = &patch.add_communications {
        for row in v {
            let body = row.body.trim();
            if !body.is_empty() {
                insert_case_communication(
                    conn,
                    case_id,
                    row.occurred_at.trim(),
                    row.channel.trim(),
                    body,
                )?;
            }
        }
    }
    if let Some(v) = &patch.add_stated_facts {
        for s in v {
            let t = s.trim();
            if t.is_empty() {
                continue;
            }
            let id = insert_case_fact(conn, case_id, t, "confirmed")?;
            let _ = confirm_case_fact(conn, &id); // real row id even if the sentence already existed
        }
    }
    if let Some(v) = &patch.add_evidence {
        for row in v {
            let mid = resolve_evidence_material(conn, case_id, &row.material_id, &row.title)?;
            let Some(mid) = mid else {
                continue;
            };
            let _ = crate::set_material_role(conn, &mid, crate::models::ROLE_EVIDENCE);
            let fact_id = resolve_evidence_fact(conn, case_id, row.fact.trim())?;
            let stance = if row.stance.trim() == "contradicts" {
                "contradicts"
            } else {
                "supports"
            };
            record_case_evidence(conn, case_id, &mid, fact_id.as_deref(), stance)?;
        }
    }
    rebuild_derived_case(conn, case_id)?;
    Ok(())
}

fn resolve_evidence_material(
    conn: &Connection,
    case_id: &str,
    material_id: &str,
    title: &str,
) -> Result<Option<String>> {
    let id = material_id.trim();
    if !id.is_empty() {
        if crate::get_material(conn, id)?.is_some() {
            return Ok(Some(id.to_string()));
        }
    }
    let title = title.trim();
    if title.is_empty() {
        return Ok(None);
    }
    for m in crate::list_for_case(conn, case_id)? {
        if m.title == title || m.title.contains(title) || title.contains(&m.title) {
            return Ok(Some(m.id));
        }
    }
    Ok(None)
}

fn resolve_evidence_fact(conn: &Connection, case_id: &str, fact: &str) -> Result<Option<String>> {
    if fact.is_empty() {
        return Ok(None);
    }
    for (id, body, _, _) in list_case_facts(conn, case_id)? {
        if body == fact || body.contains(fact) || fact.contains(&body) {
            return Ok(Some(id));
        }
    }
    Ok(Some(insert_case_fact(conn, case_id, fact, "confirmed")?))
}

/// Lawyer said this file is evidence: write a row, do not duplicate.
pub fn record_case_evidence(
    conn: &Connection,
    case_id: &str,
    material_id: &str,
    fact_id: Option<&str>,
    stance: &str,
) -> Result<String> {
    let fact = fact_id.unwrap_or("");
    let existing: Option<String> = conn
        .query_row(
            "SELECT id FROM case_evidence WHERE case_id = ?1 AND material_id = ?2 AND IFNULL(fact_id,'') = ?3",
            rusqlite::params![case_id, material_id, fact],
            |r| r.get(0),
        )
        .optional()?;
    if let Some(id) = existing {
        return Ok(id);
    }
    insert_case_evidence(conn, case_id, material_id, fact_id, stance)
}

pub fn list_case_facts(
    conn: &Connection,
    case_id: &str,
) -> Result<Vec<(String, String, String, String)>> {
    let mut stmt = conn.prepare(
        "SELECT id, body, status, created_at FROM case_facts WHERE case_id = ?1 ORDER BY created_at",
    )?;
    let rows = stmt.query_map([case_id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

pub fn insert_case_issue(conn: &Connection, case_id: &str, body: &str) -> Result<String> {
    let id = nid("iss");
    conn.execute(
        "INSERT INTO case_issues (id, case_id, body, extra_json, created_at)
         VALUES (?1,?2,?3,'{}',?4)
         ON CONFLICT(case_id, body) DO NOTHING",
        params![id, case_id, body, now()],
    )?;
    let real: String = conn.query_row(
        "SELECT id FROM case_issues WHERE case_id = ?1 AND body = ?2",
        params![case_id, body],
        |r| r.get(0),
    )?;
    Ok(real)
}

pub fn list_case_issues(conn: &Connection, case_id: &str) -> Result<Vec<(String, String, String)>> {
    let mut stmt = conn.prepare(
        "SELECT id, body, created_at FROM case_issues WHERE case_id = ?1 ORDER BY created_at",
    )?;
    let rows = stmt.query_map([case_id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

pub fn insert_case_timeline(
    conn: &Connection,
    case_id: &str,
    occurred_at: &str,
    body: &str,
) -> Result<String> {
    let id = nid("tln");
    conn.execute(
        "INSERT INTO case_timeline (id, case_id, occurred_at, body, extra_json, created_at)
         VALUES (?1,?2,?3,?4,'{}',?5)",
        params![id, case_id, occurred_at, body, now()],
    )?;
    Ok(id)
}

pub fn list_case_timeline(
    conn: &Connection,
    case_id: &str,
) -> Result<Vec<(String, String, String, String)>> {
    let mut stmt = conn.prepare(
        "SELECT id, occurred_at, body, created_at FROM case_timeline WHERE case_id = ?1 ORDER BY occurred_at",
    )?;
    let rows = stmt.query_map([case_id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

pub fn insert_case_evidence(
    conn: &Connection,
    case_id: &str,
    material_id: &str,
    fact_id: Option<&str>,
    stance: &str,
) -> Result<String> {
    let id = nid("evd");
    conn.execute(
        "INSERT INTO case_evidence (id, case_id, material_id, fact_id, stance, created_at)
         VALUES (?1,?2,?3,?4,?5,?6)",
        params![id, case_id, material_id, fact_id, stance, now()],
    )?;
    if let Some(fid) = fact_id {
        let rel = if stance == "contradicts" {
            crate::rels::REL_CONTRADICTS
        } else {
            crate::rels::REL_SUPPORTS
        };
        crate::rels::link_objects(
            conn,
            crate::rels::KIND_MATERIAL,
            material_id,
            rel,
            crate::rels::KIND_FACT,
            fid,
        )?;
    }
    Ok(id)
}

pub fn list_case_evidence(
    conn: &Connection,
    case_id: &str,
) -> Result<Vec<(String, String, Option<String>, String, String)>> {
    let mut stmt = conn.prepare(
        "SELECT id, material_id, fact_id, stance, created_at FROM case_evidence WHERE case_id = ?1",
    )?;
    let rows = stmt.query_map([case_id], |r| {
        Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
    })?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

pub fn insert_case_legal_basis(
    conn: &Connection,
    case_id: &str,
    kind: &str,
    citation: &str,
    body: &str,
) -> Result<String> {
    let id = nid("bas");
    conn.execute(
        "INSERT INTO case_legal_basis (id, case_id, kind, citation, body, extra_json, created_at)
         VALUES (?1,?2,?3,?4,?5,'{}',?6)",
        params![id, case_id, kind, citation, body, now()],
    )?;
    Ok(id)
}

pub fn list_case_legal_basis(
    conn: &Connection,
    case_id: &str,
) -> Result<Vec<(String, String, String, String, String)>> {
    let mut stmt = conn.prepare(
        "SELECT id, kind, citation, body, created_at FROM case_legal_basis WHERE case_id = ?1 ORDER BY created_at",
    )?;
    let rows = stmt.query_map([case_id], |r| {
        Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
    })?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

pub fn insert_case_strategy(conn: &Connection, case_id: &str, kind: &str, body: &str) -> Result<String> {
    let id = nid("stg");
    conn.execute(
        "INSERT INTO case_strategy (id, case_id, kind, body, created_at)
         VALUES (?1,?2,?3,?4,?5)",
        params![id, case_id, kind, body, now()],
    )?;
    Ok(id)
}

pub fn list_case_strategy(
    conn: &Connection,
    case_id: &str,
) -> Result<Vec<(String, String, String, String)>> {
    let mut stmt = conn.prepare(
        "SELECT id, kind, body, created_at FROM case_strategy WHERE case_id = ?1 ORDER BY created_at",
    )?;
    let rows = stmt.query_map([case_id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

pub fn insert_case_communication(
    conn: &Connection,
    case_id: &str,
    occurred_at: &str,
    channel: &str,
    body: &str,
) -> Result<String> {
    let id = nid("com");
    conn.execute(
        "INSERT INTO case_communications (id, case_id, occurred_at, channel, body, extra_json, created_at)
         VALUES (?1,?2,?3,?4,?5,'{}',?6)",
        params![id, case_id, occurred_at, channel, body, now()],
    )?;
    Ok(id)
}

pub fn list_case_communications(
    conn: &Connection,
    case_id: &str,
) -> Result<Vec<(String, String, String, String, String)>> {
    let mut stmt = conn.prepare(
        "SELECT id, occurred_at, channel, body, created_at FROM case_communications
         WHERE case_id = ?1 ORDER BY occurred_at",
    )?;
    let rows = stmt.query_map([case_id], |r| {
        Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
    })?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

fn clear_case_evidence(conn: &Connection, case_id: &str) -> Result<()> {
    let rows = list_case_evidence(conn, case_id)?;
    for (_, material_id, fact_id, stance, _) in rows {
        if let Some(fid) = fact_id {
            let rel = if stance == "contradicts" {
                crate::rels::REL_CONTRADICTS
            } else {
                crate::rels::REL_SUPPORTS
            };
            conn.execute(
                "DELETE FROM object_rel
                 WHERE from_kind = ?1 AND from_id = ?2 AND rel = ?3 AND to_kind = ?4 AND to_id = ?5",
                params![
                    crate::rels::KIND_MATERIAL,
                    material_id,
                    rel,
                    crate::rels::KIND_FACT,
                    fid
                ],
            )?;
        }
    }
    conn.execute("DELETE FROM case_evidence WHERE case_id = ?1", [case_id])?;
    Ok(())
}

/// Case page read path: tables only. JSON columns are not consulted.
pub fn load_case_workspace(conn: &Connection, case_id: &str) -> Result<Option<CaseWorkspaceView>> {
    let row = conn
        .query_row(
            "SELECT title, cause, stage FROM cases WHERE id = ?1",
            [case_id],
            |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                ))
            },
        )
        .optional()?;
    let Some((title, cause, stage)) = row else {
        return Ok(None);
    };

    let parties = list_case_parties(conn, case_id)?
        .into_iter()
        .map(|(_, name, role, created_at)| CasePartyRow {
            name,
            role,
            created_at,
        })
        .collect();
    let facts = list_case_facts(conn, case_id)?
        .into_iter()
        .map(|(id, body, status, created_at)| CaseFactRow {
            id,
            body,
            status,
            created_at,
        })
        .collect();
    let issues = list_case_issues(conn, case_id)?
        .into_iter()
        .map(|(id, body, created_at)| CaseIssueRow {
            id,
            body,
            created_at,
        })
        .collect();
    let timeline = list_case_timeline(conn, case_id)?
        .into_iter()
        .map(|(id, occurred_at, body, created_at)| CaseTimelineRow {
            id,
            occurred_at,
            body,
            created_at,
        })
        .collect();
    let legal_basis = list_case_legal_basis(conn, case_id)?
        .into_iter()
        .map(|(id, kind, citation, body, created_at)| CaseLegalBasisRow {
            id,
            kind,
            citation,
            body,
            created_at,
        })
        .collect();
    let strategy = list_case_strategy(conn, case_id)?
        .into_iter()
        .map(|(id, kind, body, created_at)| CaseStrategyRow {
            id,
            kind,
            body,
            created_at,
        })
        .collect();
    let communications = list_case_communications(conn, case_id)?
        .into_iter()
        .map(|(id, occurred_at, channel, body, created_at)| CaseCommunicationRow {
            id,
            occurred_at,
            channel,
            body,
            created_at,
        })
        .collect();

    let mut decisions = crate::domain::list_decisions_for_case(conn, case_id)?
        .into_iter()
        .map(|d| CaseDecision {
            id: d.id,
            text: d.body,
            at: d.decided_at,
            reason: d.reason,
            actor: d.actor,
            created_at: d.created_at,
        })
        .collect::<Vec<_>>();
    decisions.reverse();
    let mut tasks = crate::domain::list_tasks_for_case(conn, case_id)?
        .into_iter()
        .map(|t| CaseTask {
            id: t.id,
            title: t.title,
            status: t.status,
            kind: t.kind,
            created_at: t.created_at,
        })
        .collect::<Vec<_>>();
    tasks.reverse();

    let fact_by_id: std::collections::HashMap<String, String> = list_case_facts(conn, case_id)?
        .into_iter()
        .map(|(id, body, _, _)| (id, body))
        .collect();
    let evidence = list_case_evidence(conn, case_id)?
        .into_iter()
        .map(|(id, material_id, fact_id, stance, created_at)| {
            let fact_body = fact_id
                .as_ref()
                .and_then(|fid| fact_by_id.get(fid).cloned())
                .unwrap_or_default();
            CaseEvidenceRow {
                id,
                material_id,
                fact_id,
                fact_body,
                stance,
                created_at,
            }
        })
        .collect();

    Ok(Some(CaseWorkspaceView {
        id: case_id.into(),
        title,
        cause,
        stage,
        parties,
        facts,
        issues,
        timeline,
        legal_basis,
        strategy,
        communications,
        decisions,
        tasks,
        evidence,
    }))
}

/// Case page write path: replace listed tables, then rebuild derived JSON.
pub fn save_case_workspace(
    conn: &Connection,
    case_id: &str,
    w: &CaseWorkspaceWrite,
) -> Result<bool> {
    let tx = conn.unchecked_transaction()?;
    let n = tx.execute(
        "UPDATE cases SET title = ?1, cause = ?2, stage = ?3, updated_at = ?4 WHERE id = ?5",
        params![
            w.title.trim(),
            w.cause.trim(),
            w.stage.trim(),
            now(),
            case_id
        ],
    )?;
    if n == 0 {
        return Ok(false);
    }

    let parties: Vec<(String, String)> = w
        .parties
        .iter()
        .filter(|p| !p.name.trim().is_empty())
        .map(|p| (p.name.trim().to_string(), p.role.trim().to_string()))
        .collect();
    replace_case_parties(&tx, case_id, &parties)?;

    clear_case_evidence(&tx, case_id)?;

    tx.execute("DELETE FROM case_facts WHERE case_id = ?1", [case_id])?;
    tx.execute("DELETE FROM case_issues WHERE case_id = ?1", [case_id])?;
    tx.execute("DELETE FROM case_timeline WHERE case_id = ?1", [case_id])?;
    tx.execute("DELETE FROM case_legal_basis WHERE case_id = ?1", [case_id])?;
    tx.execute("DELETE FROM case_strategy WHERE case_id = ?1", [case_id])?;
    tx.execute(
        "DELETE FROM case_communications WHERE case_id = ?1",
        [case_id],
    )?;
    tx.execute("DELETE FROM decisions WHERE case_id = ?1", [case_id])?;
    tx.execute("DELETE FROM tasks WHERE case_id = ?1", [case_id])?;

    let mut seen_facts = std::collections::HashSet::new();
    for f in &w.facts {
        let body = f.body.trim();
        if body.is_empty() || !seen_facts.insert(body.to_string()) {
            continue;
        }
        insert_case_fact(&tx, case_id, body, fact_status(&f.status))?;
    }
    let mut seen_issues = std::collections::HashSet::new();
    for i in &w.issues {
        let body = i.trim();
        if body.is_empty() || !seen_issues.insert(body.to_string()) {
            continue;
        }
        insert_case_issue(&tx, case_id, body)?;
    }
    for row in &w.timeline {
        let body = row.body.trim();
        if body.is_empty() {
            continue;
        }
        insert_case_timeline(&tx, case_id, row.occurred_at.trim(), body)?;
    }
    for row in &w.legal_basis {
        if row.kind.trim().is_empty() && row.citation.trim().is_empty() && row.body.trim().is_empty()
        {
            continue;
        }
        insert_case_legal_basis(
            &tx,
            case_id,
            row.kind.trim(),
            row.citation.trim(),
            row.body.trim(),
        )?;
    }
    for row in &w.strategy {
        let body = row.body.trim();
        if body.is_empty() {
            continue;
        }
        insert_case_strategy(&tx, case_id, row.kind.trim(), body)?;
    }
    for row in &w.communications {
        let body = row.body.trim();
        if body.is_empty() {
            continue;
        }
        insert_case_communication(
            &tx,
            case_id,
            row.occurred_at.trim(),
            row.channel.trim(),
            body,
        )?;
    }
    for d in &w.decisions {
        if d.text.trim().is_empty() {
            continue;
        }
        let mut dec = crate::domain::Decision::new(d.text.trim());
        dec.reason = d.reason.clone();
        dec.actor = if d.actor.trim().is_empty() {
            "律师".into()
        } else {
            d.actor.clone()
        };
        if !d.at.is_empty() {
            dec.decided_at = d.at.clone();
        }
        dec.case_id = Some(case_id.into());
        crate::domain::insert_decision(&tx, &dec)?;
    }
    for t in &w.tasks {
        if t.title.trim().is_empty() {
            continue;
        }
        let mut task = crate::domain::Task::new(t.title.trim());
        task.status = if t.status.trim() == "done" {
            "done".into()
        } else {
            "open".into()
        };
        task.kind = t.kind.clone();
        task.case_id = Some(case_id.into());
        crate::domain::insert_task(&tx, &task)?;
    }

    let fact_id_by_body: std::collections::HashMap<String, String> = list_case_facts(&tx, case_id)?
        .into_iter()
        .map(|(id, body, _, _)| (body, id))
        .collect();
    for ev in &w.evidence {
        let body = ev.fact_body.trim();
        if ev.material_id.trim().is_empty() || body.is_empty() {
            continue;
        }
        let Some(fid) = fact_id_by_body.get(body) else {
            continue;
        };
        insert_case_evidence(
            &tx,
            case_id,
            ev.material_id.trim(),
            Some(fid.as_str()),
            evidence_stance(&ev.stance),
        )?;
    }

    rebuild_derived_case(&tx, case_id)?;
    tx.commit()?;
    Ok(true)
}

/// Rebuild derived snapshot + JSON columns from structured tables.
pub fn rebuild_case_snapshot(conn: &Connection, case_id: &str) -> Result<()> {
    let facts: Vec<String> = list_case_facts(conn, case_id)?
        .into_iter()
        .map(|(_, b, _, _)| b)
        .collect();
    let issues: Vec<String> = list_case_issues(conn, case_id)?
        .into_iter()
        .map(|(_, b, _)| b)
        .collect();
    let parties = list_case_parties(conn, case_id)?;
    let strategy: Vec<String> = list_case_strategy(conn, case_id)?
        .into_iter()
        .map(|(_, k, b, _)| format!("{k}: {b}"))
        .collect();
    let basis: Vec<String> = list_case_legal_basis(conn, case_id)?
        .into_iter()
        .map(|(_, k, c, b, _)| format!("{k} {c} {b}"))
        .collect();
    let comms: Vec<String> = list_case_communications(conn, case_id)?
        .into_iter()
        .map(|(_, at, ch, b, _)| format!("{at} {ch} {b}"))
        .collect();
    let timeline: Vec<String> = list_case_timeline(conn, case_id)?
        .into_iter()
        .map(|(_, at, b, _)| format!("{at} {b}"))
        .collect();

    let parties_json = serde_json::to_string(
        &parties
            .iter()
            .map(|(_, n, r, _)| serde_json::json!({"name": n, "role": r}))
            .collect::<Vec<_>>(),
    )
    .unwrap_or_else(|_| "[]".into());
    let facts_json = serde_json::to_string(&facts).unwrap_or_else(|_| "[]".into());
    let issues_json = serde_json::to_string(&issues).unwrap_or_else(|_| "[]".into());
    let strategy_json = serde_json::to_string(&strategy).unwrap_or_else(|_| "[]".into());
    let basis_json = serde_json::to_string(&basis).unwrap_or_else(|_| "[]".into());
    let comms_json = serde_json::to_string(&comms).unwrap_or_else(|_| "[]".into());
    let timeline_json = serde_json::to_string(&timeline).unwrap_or_else(|_| "[]".into());

    let t = now();
    conn.execute(
        "UPDATE cases SET
            parties_json = ?1,
            legal_issues_json = ?2,
            strategy_json = ?3,
            legal_basis_json = ?4,
            communications_json = ?5,
            timeline_json = ?6,
            updated_at = ?7
         WHERE id = ?8",
        params![
            parties_json,
            issues_json,
            strategy_json,
            basis_json,
            comms_json,
            timeline_json,
            t,
            case_id
        ],
    )?;

    let snap = serde_json::json!({
        "core_facts": facts,
        "core_issues": issues,
        "strategy": strategy,
        "updated_at": t,
    })
    .to_string();
    conn.execute(
        "INSERT INTO case_snapshots (case_id, snapshot_json, core_facts, core_issues, strategy, updated_at)
         VALUES (?1,?2,?3,?4,?5,?6)
         ON CONFLICT(case_id) DO UPDATE SET
            snapshot_json=excluded.snapshot_json,
            core_facts=excluded.core_facts,
            core_issues=excluded.core_issues,
            strategy=excluded.strategy,
            version=case_snapshots.version + 1,
            updated_at=excluded.updated_at",
        params![case_id, snap, facts_json, issues_json, strategy_json, t],
    )?;
    Ok(())
}

pub fn replace_facts_issues(
    conn: &Connection,
    case_id: &str,
    facts: &[String],
    issues: &[String],
) -> Result<()> {
    conn.execute("DELETE FROM case_facts WHERE case_id = ?1", [case_id])?;
    conn.execute("DELETE FROM case_issues WHERE case_id = ?1", [case_id])?;
    for f in facts {
        if !f.trim().is_empty() {
            insert_case_fact(conn, case_id, f.trim(), "unconfirmed")?;
        }
    }
    for i in issues {
        if !i.trim().is_empty() {
            insert_case_issue(conn, case_id, i.trim())?;
        }
    }
    rebuild_derived_case(conn, case_id)?;
    Ok(())
}

pub fn set_case_stage(conn: &Connection, case_id: &str, stage: &str) -> Result<()> {
    let t = now();
    conn.execute(
        "UPDATE cases SET stage = ?1, updated_at = ?2 WHERE id = ?3",
        params![stage.trim(), t, case_id],
    )?;
    rebuild_derived_case(conn, case_id)?;
    Ok(())
}

pub fn replace_case_workspace(
    conn: &Connection,
    case_id: &str,
    stage: &str,
    facts: &[String],
    issues: &[String],
    decisions: &[crate::case_state::CaseDecision],
    tasks: &[crate::case_state::CaseTask],
) -> Result<()> {
    conn.execute(
        "UPDATE cases SET stage = ?1, updated_at = ?2 WHERE id = ?3",
        params![stage.trim(), now(), case_id],
    )?;
    conn.execute("DELETE FROM case_facts WHERE case_id = ?1", [case_id])?;
    conn.execute("DELETE FROM case_issues WHERE case_id = ?1", [case_id])?;
    conn.execute("DELETE FROM decisions WHERE case_id = ?1", [case_id])?;
    conn.execute("DELETE FROM tasks WHERE case_id = ?1", [case_id])?;
    for f in facts {
        if !f.trim().is_empty() {
            insert_case_fact(conn, case_id, f.trim(), "unconfirmed")?;
        }
    }
    for i in issues {
        if !i.trim().is_empty() {
            insert_case_issue(conn, case_id, i.trim())?;
        }
    }
    for d in decisions {
        if d.text.trim().is_empty() {
            continue;
        }
        let mut dec = crate::domain::Decision::new(d.text.trim());
        dec.reason = d.reason.clone();
        dec.actor = if d.actor.trim().is_empty() {
            "律师".into()
        } else {
            d.actor.clone()
        };
        if !d.at.is_empty() {
            dec.decided_at = d.at.clone();
        }
        dec.case_id = Some(case_id.into());
        crate::domain::insert_decision(conn, &dec)?;
    }
    for t in tasks {
        if t.title.trim().is_empty() {
            continue;
        }
        let mut task = crate::domain::Task::new(t.title.trim());
        task.status = if t.status.trim() == "done" {
            "done".into()
        } else {
            "open".into()
        };
        task.kind = t.kind.clone();
        task.case_id = Some(case_id.into());
        crate::domain::insert_task(conn, &task)?;
    }
    rebuild_derived_case(conn, case_id)?;
    Ok(())
}

pub fn case_state_from_tables(
    conn: &Connection,
    case_id: &str,
) -> Result<crate::case_state::CaseState> {
    let mut st = crate::case_state::CaseState::default();
    st.facts = list_case_facts(conn, case_id)?
        .into_iter()
        .map(|(_, b, _, _)| b)
        .collect();
    st.issues = list_case_issues(conn, case_id)?
        .into_iter()
        .map(|(_, b, _)| b)
        .collect();
    st.decisions = crate::domain::list_decisions_for_case(conn, case_id)?
        .into_iter()
        .map(|d| crate::case_state::CaseDecision {
            id: d.id,
            text: d.body,
            at: d.decided_at,
            reason: d.reason,
            actor: d.actor,
            created_at: d.created_at,
        })
        .collect();
    st.tasks = crate::domain::list_tasks_for_case(conn, case_id)?
        .into_iter()
        .map(|t| crate::case_state::CaseTask {
            id: t.id,
            title: t.title,
            status: t.status,
            kind: t.kind,
            created_at: t.created_at,
        })
        .collect();
    Ok(st)
}

/// JSON columns + snapshot are derived from structured tables.
pub fn rebuild_derived_case(conn: &Connection, case_id: &str) -> Result<()> {
    rebuild_case_snapshot(conn, case_id)?;
    let st = case_state_from_tables(conn, case_id)?;
    let json = serde_json::to_string(&st).unwrap_or_else(|_| "{}".into());
    conn.execute(
        "UPDATE cases SET state_json = ?1, updated_at = ?2 WHERE id = ?3",
        params![json, now(), case_id],
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::case_state::write_state_json;
    use crate::cases::{get_case, insert_case};
    use crate::db::apply_schema;
    use crate::models::{Case, Material, SRC_CASE_INPUT};

    fn mem() -> Connection {
        let c = Connection::open_in_memory().unwrap();
        apply_schema(&c).unwrap();
        c
    }

    fn full_write(title: &str) -> CaseWorkspaceWrite {
        CaseWorkspaceWrite {
            title: title.into(),
            cause: "买卖合同纠纷".into(),
            stage: "一审准备".into(),
            parties: vec![
                CasePartyRow {
                    name: "张三".into(),
                    role: "原告".into(),
                    ..Default::default()
                },
                CasePartyRow {
                    name: "李四".into(),
                    role: "被告".into(),
                    ..Default::default()
                },
            ],
            facts: vec![
                CaseFactRow {
                    body: "合同于2024年签署".into(),
                    status: "confirmed".into(),
                    ..Default::default()
                },
                CaseFactRow {
                    body: "对方未付款".into(),
                    status: "unconfirmed".into(),
                    ..Default::default()
                },
            ],
            issues: vec!["是否构成违约".into()],
            timeline: vec![CaseTimelineRow {
                occurred_at: "2024-03-01".into(),
                body: "签订合同".into(),
                ..Default::default()
            }],
            legal_basis: vec![CaseLegalBasisRow {
                kind: "法律".into(),
                citation: "民法典585条".into(),
                body: "违约金".into(),
                ..Default::default()
            }],
            strategy: vec![CaseStrategyRow {
                kind: "请求".into(),
                body: "先建付款时间线".into(),
                ..Default::default()
            }],
            communications: vec![CaseCommunicationRow {
                occurred_at: "2026-01-01".into(),
                channel: "邮件".into(),
                body: "客户确认暂不调解".into(),
                ..Default::default()
            }],
            decisions: vec![CaseDecision {
                text: "暂不提交证据7".into(),
                at: String::new(),
                reason: "可能暴露另一项事实".into(),
                actor: "张律师".into(),
                ..Default::default()
            }],
            tasks: vec![CaseTask {
                title: "调取银行流水".into(),
                status: "open".into(),
                kind: "调查".into(),
                ..Default::default()
            }],
            evidence: vec![],
        }
    }

    #[test]
    fn save_then_load_roundtrip() {
        let db = mem();
        let cse = Case::new("张三诉李四");
        insert_case(&db, &cse).unwrap();
        let mat = Material::new(
            "合同.pdf",
            SRC_CASE_INPUT,
            "materials/original/x.pdf",
            "application/pdf",
            "h1",
        );
        crate::materials::insert_material(&db, &mat).unwrap();

        let mut w = full_write("张三诉李四");
        w.evidence.push(CaseEvidenceWrite {
            material_id: mat.id.clone(),
            fact_body: "合同于2024年签署".into(),
            stance: "supports".into(),
        });
        assert!(save_case_workspace(&db, &cse.id, &w).unwrap());

        let view = load_case_workspace(&db, &cse.id).unwrap().unwrap();
        assert_eq!(view.stage, "一审准备");
        assert_eq!(view.cause, "买卖合同纠纷");
        assert_eq!(view.parties.len(), 2);
        assert_eq!(view.parties[0].name, "张三");
        assert_eq!(view.parties[0].role, "原告");
        assert_eq!(view.facts.len(), 2);
        assert_eq!(view.facts[0].status, "confirmed");
        assert_eq!(view.facts[1].status, "unconfirmed");
        assert_eq!(view.issues[0].body, "是否构成违约");
        assert_eq!(view.timeline[0].occurred_at, "2024-03-01");
        assert_eq!(view.legal_basis[0].citation, "民法典585条");
        assert_eq!(view.strategy[0].body, "先建付款时间线");
        assert_eq!(view.communications[0].channel, "邮件");
        assert_eq!(view.decisions[0].text, "暂不提交证据7");
        assert_eq!(view.decisions[0].reason, "可能暴露另一项事实");
        assert_eq!(view.decisions[0].actor, "张律师");
        assert_eq!(view.tasks[0].kind, "调查");
        assert_eq!(view.evidence.len(), 1);
        assert_eq!(view.evidence[0].fact_body, "合同于2024年签署");
        assert_eq!(view.evidence[0].stance, "supports");
        assert!(view.evidence[0].fact_id.is_some());

        let row = get_case(&db, &cse.id).unwrap().unwrap();
        assert!(row.state_json.contains("合同于2024年签署"));
        assert!(row.parties_json.contains("张三"));
        assert!(row.timeline_json.contains("签订合同"));
    }

    #[test]
    fn delete_line_removes_table_row() {
        let db = mem();
        let cse = Case::new("案");
        insert_case(&db, &cse).unwrap();
        let mut w = full_write("案");
        save_case_workspace(&db, &cse.id, &w).unwrap();

        w.facts.pop();
        w.timeline.clear();
        w.legal_basis.clear();
        w.strategy.clear();
        w.communications.clear();
        w.issues.clear();
        w.decisions.clear();
        w.tasks.clear();
        w.parties.pop();
        save_case_workspace(&db, &cse.id, &w).unwrap();

        let view = load_case_workspace(&db, &cse.id).unwrap().unwrap();
        assert_eq!(view.facts.len(), 1);
        assert_eq!(view.facts[0].body, "合同于2024年签署");
        assert!(view.timeline.is_empty());
        assert!(view.legal_basis.is_empty());
        assert!(view.strategy.is_empty());
        assert!(view.communications.is_empty());
        assert!(view.issues.is_empty());
        assert!(view.decisions.is_empty());
        assert!(view.tasks.is_empty());
        assert_eq!(view.parties.len(), 1);
        assert_eq!(list_case_timeline(&db, &cse.id).unwrap().len(), 0);
        assert_eq!(list_case_legal_basis(&db, &cse.id).unwrap().len(), 0);
        assert_eq!(list_case_facts(&db, &cse.id).unwrap().len(), 1);
    }

    #[test]
    fn load_ignores_state_json() {
        let db = mem();
        let cse = Case::new("案");
        insert_case(&db, &cse).unwrap();
        save_case_workspace(&db, &cse.id, &full_write("案")).unwrap();
        db.execute(
            "UPDATE cases SET state_json = '{}', timeline_json = '[]', parties_json = '[]' WHERE id = ?1",
            [&cse.id],
        )
        .unwrap();
        let view = load_case_workspace(&db, &cse.id).unwrap().unwrap();
        assert_eq!(view.facts[0].body, "合同于2024年签署");
        assert_eq!(view.timeline[0].body, "签订合同");
        assert_eq!(view.parties[0].name, "张三");
    }

    #[test]
    fn agent_writeback_does_not_wipe_timeline() {
        let db = mem();
        let cse = Case::new("案");
        insert_case(&db, &cse).unwrap();
        save_case_workspace(&db, &cse.id, &full_write("案")).unwrap();
        let st = crate::case_state::CaseState {
            facts: vec!["只改事实".into()],
            issues: vec!["是否构成违约".into()],
            ..Default::default()
        };
        write_state_json(&db, &cse.id, &st).unwrap();
        let view = load_case_workspace(&db, &cse.id).unwrap().unwrap();
        assert_eq!(view.facts.len(), 1);
        assert_eq!(view.facts[0].body, "只改事实");
        assert_eq!(view.timeline[0].body, "签订合同");
        assert_eq!(view.legal_basis[0].citation, "民法典585条");
        assert_eq!(view.strategy[0].body, "先建付款时间线");
        assert_eq!(view.communications[0].body, "客户确认暂不调解");
        assert_eq!(view.parties[0].name, "张三");
    }

    #[test]
    fn patch_appends_timeline_without_wiping_facts() {
        let db = mem();
        let cse = Case::new("案");
        insert_case(&db, &cse).unwrap();
        insert_case_fact(&db, &cse.id, "已有事实", "unconfirmed").unwrap();
        let patch = crate::case_state::CaseStatePatch {
            add_facts: Some(vec!["新事实".into()]),
            add_timeline: Some(vec![crate::case_state::PatchTimeline {
                occurred_at: "2024-03-01".into(),
                body: "签订合同".into(),
            }]),
            set_stage: Some("一审".into()),
            ..Default::default()
        };
        apply_case_patch(&db, &cse.id, &patch).unwrap();
        let view = load_case_workspace(&db, &cse.id).unwrap().unwrap();
        assert_eq!(view.facts.len(), 2);
        assert_eq!(view.timeline.len(), 1);
        assert_eq!(view.stage, "一审");
        let fid = view.facts.iter().find(|f| f.body == "已有事实").unwrap().id.clone();
        assert!(confirm_case_fact(&db, &fid).unwrap());
        let view = load_case_workspace(&db, &cse.id).unwrap().unwrap();
        assert_eq!(
            view.facts.iter().find(|f| f.body == "已有事实").unwrap().status,
            "confirmed"
        );
    }

    #[test]
    fn lawyer_said_evidence_and_stated_fact_write_immediately() {
        let db = mem();
        let cse = Case::new("案");
        insert_case(&db, &cse).unwrap();
        let mat = crate::models::Material::new(
            "判决书.pdf",
            crate::models::SRC_CHAT_INPUT,
            "materials/x.pdf",
            "application/pdf",
            "h",
        );
        crate::insert_material(&db, &mat).unwrap();
        crate::link_case(&db, &mat.id, &cse.id).unwrap();
        let patch = crate::case_state::CaseStatePatch {
            add_stated_facts: Some(vec!["双方于2020年登记结婚".into()]),
            add_issues: Some(vec!["婚后财产如何分割".into()]),
            add_evidence: Some(vec![crate::case_state::PatchEvidence {
                title: "判决书.pdf".into(),
                fact: "双方于2020年登记结婚".into(),
                stance: "supports".into(),
                ..Default::default()
            }]),
            ..Default::default()
        };
        apply_case_patch(&db, &cse.id, &patch).unwrap();
        let view = load_case_workspace(&db, &cse.id).unwrap().unwrap();
        assert_eq!(view.issues[0].body, "婚后财产如何分割");
        assert_eq!(view.facts[0].status, "confirmed");
        assert_eq!(view.evidence.len(), 1);
        apply_case_patch(&db, &cse.id, &patch).unwrap();
        let view = load_case_workspace(&db, &cse.id).unwrap().unwrap();
        assert_eq!(view.evidence.len(), 1, "evidence must not duplicate");
    }

    fn assert_entered(ts: &str) {
        assert!(ts.contains('T'), "expected RFC3339, got {ts}");
        assert!(ts.len() >= 20, "expected RFC3339, got {ts}");
    }

    #[test]
    fn case_content_records_entry_time() {
        let db = mem();
        let cse = Case::new("案");
        insert_case(&db, &cse).unwrap();
        insert_case_party(&db, &cse.id, "张三", "原告").unwrap();
        insert_case_fact(&db, &cse.id, "合同已签", "unconfirmed").unwrap();
        insert_case_issue(&db, &cse.id, "是否违约").unwrap();
        insert_case_timeline(&db, &cse.id, "2024-03-01", "签约").unwrap();
        insert_case_legal_basis(&db, &cse.id, "法律", "民法典585", "违约金").unwrap();
        insert_case_strategy(&db, &cse.id, "请求", "先建时间线").unwrap();
        insert_case_communication(&db, &cse.id, "2026-01-01", "邮件", "客户确认").unwrap();
        let mut task = crate::domain::Task::new("调流水");
        task.case_id = Some(cse.id.clone());
        crate::domain::insert_task(&db, &task).unwrap();
        let mut dec = crate::domain::Decision::new("暂不提交");
        dec.case_id = Some(cse.id.clone());
        crate::domain::insert_decision(&db, &dec).unwrap();
        let mat = Material::new("合同.pdf", SRC_CASE_INPUT, "materials/x.pdf", "application/pdf", "h");
        crate::insert_material(&db, &mat).unwrap();
        crate::link_case(&db, &mat.id, &cse.id).unwrap();
        insert_case_evidence(&db, &cse.id, &mat.id, None, "supports").unwrap();

        let view = load_case_workspace(&db, &cse.id).unwrap().unwrap();
        assert_entered(&view.parties[0].created_at);
        assert_entered(&view.facts[0].created_at);
        assert_entered(&view.issues[0].created_at);
        assert_entered(&view.timeline[0].created_at);
        assert_entered(&view.legal_basis[0].created_at);
        assert_entered(&view.strategy[0].created_at);
        assert_entered(&view.communications[0].created_at);
        assert_entered(&view.tasks[0].created_at);
        assert_entered(&view.decisions[0].created_at);
        assert_entered(&view.evidence[0].created_at);

        let party_at = view.parties[0].created_at.clone();
        replace_case_parties(
            &db,
            &cse.id,
            &[("张三".into(), "原告（更新）".into())],
        )
        .unwrap();
        let view = load_case_workspace(&db, &cse.id).unwrap().unwrap();
        assert_eq!(view.parties[0].role, "原告（更新）");
        assert_eq!(view.parties[0].created_at, party_at, "party entry time must survive role edit");

        let filed: String = db
            .query_row(
                "SELECT created_at FROM material_case WHERE material_id = ?1 AND case_id = ?2",
                rusqlite::params![mat.id, cse.id],
                |r| r.get(0),
            )
            .unwrap();
        assert_entered(&filed);
        crate::link_case(&db, &mat.id, &cse.id).unwrap();
        let filed2: String = db
            .query_row(
                "SELECT created_at FROM material_case WHERE material_id = ?1 AND case_id = ?2",
                rusqlite::params![mat.id, cse.id],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(filed, filed2, "re-link must not rewrite entry time");

        let mut w = crate::models::Work::new_open("s-entry", "/tmp/entry.jsonl");
        crate::insert_work(&db, &w).unwrap();
        crate::set_work_case(&db, &w.id, &cse.id).unwrap();
        w = crate::work_by_id(&db, &w.id).unwrap().unwrap();
        assert_entered(&w.case_filed_at);
        let first_filed = w.case_filed_at.clone();
        crate::set_work_case(&db, &w.id, &cse.id).unwrap();
        w = crate::work_by_id(&db, &w.id).unwrap().unwrap();
        assert_eq!(w.case_filed_at, first_filed, "re-file must not rewrite case_filed_at");
    }

    #[test]
    fn insert_fact_twice_returns_real_id_and_can_confirm() {
        let db = mem();
        let cse = Case::new("案");
        insert_case(&db, &cse).unwrap();
        let first = insert_case_fact(&db, &cse.id, "合同已签", "unconfirmed").unwrap();
        let second = insert_case_fact(&db, &cse.id, "合同已签", "confirmed").unwrap();
        assert_eq!(first, second, "conflict must return the existing row id");
        let view = load_case_workspace(&db, &cse.id).unwrap().unwrap();
        assert_eq!(view.facts.len(), 1);
        assert_eq!(view.facts[0].id, first);
        assert_eq!(view.facts[0].status, "confirmed");
        let iss1 = insert_case_issue(&db, &cse.id, "是否违约").unwrap();
        let iss2 = insert_case_issue(&db, &cse.id, "是否违约").unwrap();
        assert_eq!(iss1, iss2);
        assert_eq!(list_case_issues(&db, &cse.id).unwrap().len(), 1);
    }
}
