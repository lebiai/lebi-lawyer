use rusqlite::{params, Connection, OptionalExtension};

use crate::db::Result;
use crate::models::Case;

fn row_to_case(row: &rusqlite::Row<'_>) -> rusqlite::Result<Case> {
    Ok(Case {
        id: row.get(0)?,
        title: row.get(1)?,
        status: row.get(2)?,
        parties_json: row.get(3)?,
        cause: row.get(4)?,
        state_json: row.get(5)?,
        stage: row.get(6)?,
        timeline_json: row.get(7)?,
        strategy_json: row.get(8)?,
        legal_issues_json: row.get(9)?,
        legal_basis_json: row.get(10)?,
        communications_json: row.get(11)?,
        created_at: row.get(12)?,
        updated_at: row.get(13)?,
    })
}

const SELECT: &str = "SELECT id, title, status, parties_json, cause, state_json,
            stage, timeline_json, strategy_json, legal_issues_json, legal_basis_json,
            communications_json, created_at, updated_at FROM cases";

pub fn insert_case(conn: &Connection, case: &Case) -> Result<()> {
    conn.execute(
        "INSERT INTO cases (
            id, title, status, parties_json, cause, state_json,
            stage, timeline_json, strategy_json, legal_issues_json, legal_basis_json,
            communications_json, created_at, updated_at
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
        params![
            case.id,
            case.title,
            case.status,
            case.parties_json,
            case.cause,
            case.state_json,
            case.stage,
            case.timeline_json,
            case.strategy_json,
            case.legal_issues_json,
            case.legal_basis_json,
            case.communications_json,
            case.created_at,
            case.updated_at,
        ],
    )?;
    seed_parties_from_json(conn, case)?;
    Ok(())
}

fn seed_parties_from_json(conn: &Connection, case: &Case) -> Result<()> {
    let raw = case.parties_json.trim();
    if raw.is_empty() || raw == "[]" {
        return Ok(());
    }
    let mut pairs: Vec<(String, String)> = Vec::new();
    if let Ok(arr) = serde_json::from_str::<Vec<serde_json::Value>>(raw) {
        for v in arr {
            let name = v
                .get("name")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            let role = v
                .get("role")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string();
            if !name.is_empty() {
                pairs.push((name, role));
            }
        }
    }
    if !pairs.is_empty() {
        crate::case_model::replace_case_parties(conn, &case.id, &pairs)?;
        crate::case_model::rebuild_case_snapshot(conn, &case.id)?;
    }
    Ok(())
}

pub fn get_case(conn: &Connection, id: &str) -> Result<Option<Case>> {
    let mut stmt = conn.prepare(&format!("{SELECT} WHERE id = ?1"))?;
    Ok(stmt.query_row([id], row_to_case).optional()?)
}

pub fn list_cases(conn: &Connection) -> Result<Vec<Case>> {
    let mut stmt = conn.prepare(&format!(
        "{SELECT} WHERE status != 'archived' ORDER BY updated_at DESC"
    ))?;
    let rows = stmt.query_map([], row_to_case)?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

pub fn update_case_identity(
    conn: &Connection,
    id: &str,
    title: &str,
    cause: &str,
    parties_json: &str,
) -> Result<bool> {
    let now = chrono::Utc::now().to_rfc3339();
    let n = conn.execute(
        "UPDATE cases SET title = ?1, cause = ?2, parties_json = ?3, updated_at = ?4 WHERE id = ?5",
        params![title, cause, parties_json, now, id],
    )?;
    if n > 0 {
        if let Some(case) = get_case(conn, id)? {
            seed_parties_from_json(conn, &case)?;
        }
    }
    Ok(n > 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::apply_schema;
    use crate::models::Work;
    use crate::{insert_work, list_works_for_case, set_work_case};

    fn mem() -> Connection {
        let c = Connection::open_in_memory().unwrap();
        apply_schema(&c).unwrap();
        c
    }

    #[test]
    fn create_list_and_attach_work() {
        let conn = mem();
        let case = Case::new("张某劳动争议");
        insert_case(&conn, &case).unwrap();
        let mut w = Work::new_open("s1", "/tmp/a.jsonl");
        w.title = "整理证据".into();
        insert_work(&conn, &w).unwrap();
        set_work_case(&conn, &w.id, &case.id).unwrap();
        let listed = list_cases(&conn).unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].title, "张某劳动争议");
        assert_eq!(listed[0].stage, "");
        let works = list_works_for_case(&conn, &case.id).unwrap();
        assert_eq!(works.len(), 1);
        assert_eq!(works[0].case_id.as_deref(), Some(case.id.as_str()));
        assert_eq!(works[0].work_type, crate::models::WORK_TYPE_CASE);
    }
}
