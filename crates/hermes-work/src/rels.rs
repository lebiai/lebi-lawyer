//! Cross-object relations (document Material Relationship + Evidence traceability).

use rusqlite::{params, Connection};

use crate::db::Result;

pub const REL_DERIVED_FROM: &str = "derived_from";
pub const REL_REFERENCES: &str = "references";
pub const REL_SUPPORTS: &str = "supports";
pub const REL_CONTRADICTS: &str = "contradicts";
pub const REL_RELATED_TO: &str = "related_to";
pub const REL_REPLACES: &str = "replaces";
pub const REL_VERSION_OF: &str = "version_of";
pub const REL_GENERATED_FROM: &str = "generated_from";
pub const REL_ATTACHED_TO: &str = "attached_to";
pub const REL_REFERENCED_BY: &str = "referenced_by";

pub const KIND_MATERIAL: &str = "material";
pub const KIND_FACT: &str = "fact";
pub const KIND_TASK: &str = "task";
pub const KIND_STATUTE: &str = "statute";
pub const KIND_WORK: &str = "work";
pub const KIND_CASE: &str = "case";
pub const KIND_OUTPUT: &str = "output";
pub const KIND_AGENT_RUN: &str = "agent_run";

pub fn link_objects(
    conn: &Connection,
    from_kind: &str,
    from_id: &str,
    rel: &str,
    to_kind: &str,
    to_id: &str,
) -> Result<()> {
    conn.execute(
        "INSERT OR IGNORE INTO object_rel (from_kind, from_id, rel, to_kind, to_id, created_at)
         VALUES (?1,?2,?3,?4,?5,?6)",
        params![from_kind, from_id, rel, to_kind, to_id, crate::domain::now()],
    )?;
    Ok(())
}

pub fn list_related(
    conn: &Connection,
    from_kind: &str,
    from_id: &str,
) -> Result<Vec<(String, String, String)>> {
    let mut stmt = conn.prepare(
        "SELECT rel, to_kind, to_id FROM object_rel WHERE from_kind = ?1 AND from_id = ?2",
    )?;
    let rows = stmt.query_map(params![from_kind, from_id], |r| {
        Ok((r.get(0)?, r.get(1)?, r.get(2)?))
    })?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

pub fn link_material_supports_fact(conn: &Connection, material_id: &str, fact_id: &str) -> Result<()> {
    link_objects(conn, KIND_MATERIAL, material_id, REL_SUPPORTS, KIND_FACT, fact_id)
}

pub fn link_material_contradicts_fact(
    conn: &Connection,
    material_id: &str,
    fact_id: &str,
) -> Result<()> {
    link_objects(
        conn,
        KIND_MATERIAL,
        material_id,
        REL_CONTRADICTS,
        KIND_FACT,
        fact_id,
    )
}

pub fn link_material_references_statute(
    conn: &Connection,
    material_id: &str,
    statute_id: &str,
) -> Result<()> {
    link_objects(
        conn,
        KIND_MATERIAL,
        material_id,
        REL_REFERENCES,
        KIND_STATUTE,
        statute_id,
    )
}

pub fn link_material_to_task(conn: &Connection, material_id: &str, task_id: &str) -> Result<()> {
    link_objects(
        conn,
        KIND_MATERIAL,
        material_id,
        REL_REFERENCED_BY,
        KIND_TASK,
        task_id,
    )
}
