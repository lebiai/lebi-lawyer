use std::path::{Path, PathBuf};

use rusqlite::{params, Connection, OptionalExtension};
use sha2::{Digest, Sha256};

use crate::db::Result;
use crate::models::{Material, SRC_IMPORT};

pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

fn row_to_material(row: &rusqlite::Row<'_>) -> rusqlite::Result<Material> {
    Ok(Material {
        id: row.get(0)?,
        title: row.get(1)?,
        source: row.get(2)?,
        role: row.get(3)?,
        rel_path: row.get(4)?,
        mime: row.get(5)?,
        sha256: row.get(6)?,
        version: row.get(7)?,
        created_at: row.get(8)?,
        tech_type: row.get(9)?,
        biz_type: row.get(10)?,
        persist: row.get(11)?,
        processing: row.get(12)?,
        parsed_rel: row.get(13)?,
        structured_json: row.get(14)?,
        parent_id: row.get(15)?,
        origin_work_id: row.get(16)?,
        size_bytes: row.get(17)?,
        status: row.get(18)?,
        change_summary: row.get(19)?,
        layer: row.get(20)?,
    })
}

const SELECT: &str = "SELECT id, title, source, role, rel_path, mime, sha256, version, created_at,
         tech_type, biz_type, persist, processing, parsed_rel, structured_json,
         parent_id, origin_work_id, size_bytes, status, change_summary, layer
         FROM materials";

pub fn insert_material(conn: &Connection, m: &Material) -> Result<()> {
    conn.execute(
        "INSERT INTO materials (
            id, title, source, role, rel_path, mime, sha256, version, created_at,
            tech_type, biz_type, persist, processing, parsed_rel, structured_json,
            parent_id, origin_work_id, size_bytes, status, change_summary, layer
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21)",
        params![
            m.id,
            m.title,
            m.source,
            m.role,
            m.rel_path,
            m.mime,
            m.sha256,
            m.version,
            m.created_at,
            m.tech_type,
            m.biz_type,
            m.persist,
            m.processing,
            m.parsed_rel,
            m.structured_json,
            m.parent_id,
            m.origin_work_id,
            m.size_bytes,
            m.status,
            m.change_summary,
            m.layer,
        ],
    )?;
    record_version(conn, m)?;
    Ok(())
}

fn record_version(conn: &Connection, m: &Material) -> Result<()> {
    conn.execute(
        "INSERT OR IGNORE INTO material_versions (
            id, material_id, version, created_by, created_at, change_summary,
            source_version, content_hash, rel_path
        ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)",
        params![
            format!("mv_{}_{}", m.id, m.version),
            m.id,
            m.version,
            "",
            m.created_at,
            m.change_summary,
            m.parent_id.as_ref().and_then(|_| Some(m.version.saturating_sub(1))),
            m.sha256,
            m.rel_path,
        ],
    )?;
    Ok(())
}

pub fn put_material_text(conn: &Connection, material_id: &str, body: &str) -> Result<()> {
    let t = chrono::Utc::now().to_rfc3339();
    conn.execute(
        "INSERT INTO material_text (material_id, version, body, updated_at) VALUES (?1,1,?2,?3)
         ON CONFLICT(material_id) DO UPDATE SET body=excluded.body, updated_at=excluded.updated_at",
        params![material_id, body, t],
    )?;
    let _ = conn.execute("DELETE FROM material_text_fts WHERE material_id = ?1", [material_id]);
    let _ = conn.execute(
        "INSERT INTO material_text_fts (material_id, body) VALUES (?1, ?2)",
        params![material_id, body],
    );
    conn.execute(
        "UPDATE materials SET processing = 'parsed', parsed_rel = ?1, status = 'parsed' WHERE id = ?2",
        params![crate::storage::StorageLayout::extracted_rel(material_id), material_id],
    )?;
    conn.execute("DELETE FROM material_chunks WHERE material_id = ?1", [material_id])?;
    for (i, (chunk, loc)) in chunk_text(body).into_iter().enumerate() {
        conn.execute(
            "INSERT INTO material_chunks (id, material_id, version, ordinal, body, locator)
             VALUES (?1,?2,1,?3,?4,?5)",
            params![
                format!("chk_{material_id}_{i}"),
                material_id,
                i as i32,
                chunk,
                loc
            ],
        )?;
    }
    Ok(())
}

fn chunk_text(body: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut buf = String::new();
    let mut n = 0i32;
    for para in body.split("\n\n") {
        let p = para.trim();
        if p.is_empty() {
            continue;
        }
        if !buf.is_empty() && buf.chars().count() + p.chars().count() > 800 {
            n += 1;
            out.push((buf.trim().to_string(), format!("chunk-{n}")));
            buf.clear();
        }
        if !buf.is_empty() {
            buf.push_str("\n\n");
        }
        buf.push_str(p);
    }
    if !buf.trim().is_empty() {
        n += 1;
        out.push((buf.trim().to_string(), format!("chunk-{n}")));
    }
    if out.is_empty() && !body.trim().is_empty() {
        out.push((body.chars().take(800).collect(), "chunk-1".into()));
    }
    out
}

pub fn get_by_sha256(conn: &Connection, sha: &str) -> Result<Option<Material>> {
    let mut stmt = conn.prepare(&format!("{SELECT} WHERE sha256 = ?1"))?;
    Ok(stmt.query_row([sha], row_to_material).optional()?)
}

pub fn latest_by_title_for_work(
    conn: &Connection,
    work_id: &str,
    title: &str,
) -> Result<Option<Material>> {
    let mut stmt = conn.prepare(&format!(
        "{SELECT} WHERE title = ?1 AND id IN (SELECT material_id FROM material_work WHERE work_id = ?2)
         ORDER BY version DESC LIMIT 1"
    ))?;
    Ok(stmt.query_row(params![title, work_id], row_to_material).optional()?)
}

pub fn set_material_role(conn: &Connection, id: &str, role: &str) -> Result<bool> {
    let n = conn.execute("UPDATE materials SET role = ?1 WHERE id = ?2", params![role, id])?;
    Ok(n > 0)
}

pub fn get_material(conn: &Connection, id: &str) -> Result<Option<Material>> {
    let mut stmt = conn.prepare(&format!("{SELECT} WHERE id = ?1"))?;
    Ok(stmt.query_row([id], row_to_material).optional()?)
}

pub fn link_work(conn: &Connection, material_id: &str, work_id: &str) -> Result<()> {
    conn.execute(
        "INSERT OR IGNORE INTO material_work (material_id, work_id, created_at) VALUES (?1, ?2, ?3)",
        params![material_id, work_id, crate::domain::now()],
    )?;
    Ok(())
}

pub fn link_case(conn: &Connection, material_id: &str, case_id: &str) -> Result<()> {
    conn.execute(
        "INSERT OR IGNORE INTO material_case (material_id, case_id, created_at) VALUES (?1, ?2, ?3)",
        params![material_id, case_id, crate::domain::now()],
    )?;
    Ok(())
}

/// Filing a work onto a case brings that work's materials with it.
pub fn file_work_materials_to_case(conn: &Connection, work_id: &str, case_id: &str) -> Result<()> {
    let mats = list_for_work(conn, work_id)?;
    for m in mats {
        conn.execute(
            "UPDATE materials SET persist = 'persistent' WHERE id = ?1",
            params![m.id],
        )?;
        link_case(conn, &m.id, case_id)?;
        crate::rels::link_objects(
            conn,
            crate::rels::KIND_MATERIAL,
            &m.id,
            crate::rels::REL_ATTACHED_TO,
            crate::rels::KIND_CASE,
            case_id,
        )?;
    }
    Ok(())
}

pub fn list_for_work(conn: &Connection, work_id: &str) -> Result<Vec<Material>> {
    let mut stmt = conn.prepare(&format!(
        "{SELECT} WHERE id IN (SELECT material_id FROM material_work WHERE work_id = ?1)
         ORDER BY created_at DESC"
    ))?;
    collect_materials(&mut stmt, work_id)
}

pub fn list_for_case(conn: &Connection, case_id: &str) -> Result<Vec<Material>> {
    let mut stmt = conn.prepare(&format!(
        "{SELECT} WHERE id IN (SELECT material_id FROM material_case WHERE case_id = ?1)
         ORDER BY created_at DESC"
    ))?;
    collect_materials(&mut stmt, case_id)
}

/// Not linked to any work or case (legacy uploads).
pub fn list_unclassified(conn: &Connection) -> Result<Vec<Material>> {
    let mut stmt = conn.prepare(&format!(
        "{SELECT} WHERE id NOT IN (SELECT material_id FROM material_work)
           AND id NOT IN (SELECT material_id FROM material_case)
         ORDER BY created_at DESC"
    ))?;
    let rows = stmt.query_map([], row_to_material)?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

fn collect_materials(
    stmt: &mut rusqlite::Statement<'_>,
    id: &str,
) -> Result<Vec<Material>> {
    let rows = stmt.query_map([id], row_to_material)?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

/// Copy-on-link: if hash exists, return it; otherwise caller writes file then insert.
pub fn get_or_insert(conn: &Connection, m: &Material) -> Result<Material> {
    if let Some(existing) = get_by_sha256(conn, &m.sha256)? {
        return Ok(existing);
    }
    insert_material(conn, m)?;
    Ok(m.clone())
}

fn walk_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            walk_files(&p, out);
        } else if p.is_file() {
            out.push(p);
        }
    }
}

fn skip_name(name: &str) -> bool {
    name.starts_with('.') || name == "Thumbs.db"
}

/// Import leftover `uploads/` files as unclassified materials. Idempotent on hash.
pub fn migrate_uploads(conn: &Connection, workspace: &Path) -> Result<usize> {
    let uploads = workspace.join("uploads");
    if !uploads.exists() {
        return Ok(0);
    }
    let mut files = Vec::new();
    walk_files(&uploads, &mut files);
    let mut created = 0usize;
    for path in files {
        let name = path
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        if skip_name(&name) {
            continue;
        }
        let bytes = match std::fs::read(&path) {
            Ok(b) => b,
            Err(e) => {
                tracing::warn!(path = %path.display(), error = %e, "skip unreadable upload");
                continue;
            }
        };
        let sha = sha256_hex(&bytes);
        if get_by_sha256(conn, &sha)?.is_some() {
            continue;
        }
        let rel = path
            .strip_prefix(workspace)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        let mime = mime_from_name(&name);
        let mut mat = Material::new(name, SRC_IMPORT, rel, mime, sha);
        mat.tech_type = infer_tech_type(&mat.mime).into();
        mat.biz_type = infer_biz_type(&mat.title, &mat.role).into();
        mat.size_bytes = bytes.len() as i64;
        insert_material(conn, &mat)?;
        created += 1;
    }
    Ok(created)
}

pub fn mime_from_name(name: &str) -> String {
    match Path::new(name)
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_lowercase()
        .as_str()
    {
        "pdf" => "application/pdf",
        "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "doc" => "application/msword",
        "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        "txt" => "text/plain",
        "md" => "text/markdown",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        _ => "application/octet-stream",
    }
    .to_string()
}

pub fn safe_filename(name: &str) -> String {
    let s = name.replace(['/', '\\', ':', '*', '?', '"', '<', '>', '|'], "_");
    if s.trim().is_empty() {
        "file".into()
    } else {
        s
    }
}

pub fn infer_tech_type(mime: &str) -> &'static str {
    let m = mime.to_lowercase();
    if m.starts_with("image/") {
        "IMAGE"
    } else if m.starts_with("audio/") {
        "AUDIO"
    } else if m.starts_with("video/") {
        "VIDEO"
    } else if m.contains("spreadsheet") || m.contains("excel") {
        "SPREADSHEET"
    } else {
        "DOCUMENT"
    }
}

pub fn infer_biz_type(name: &str, role: &str) -> &'static str {
    let n = name.to_lowercase();
    let r = role.to_lowercase();
    if n.contains("判决") || n.contains("裁定") || n.contains("judgment") || r == "judgment" {
        "JUDGMENT"
    } else if n.contains("合同") || n.contains("协议") || n.contains("contract") || r == "contract" {
        "CONTRACT"
    } else if n.contains("微信") || n.contains("聊天") || n.contains("chat") {
        "CHAT_RECORD"
    } else if r == "evidence" || n.contains("证据") {
        "EVIDENCE"
    } else if n.contains("意见") || n.contains("opinion") {
        "REPORT"
    } else {
        "DOCUMENT"
    }
}

pub fn infer_role(name: &str) -> &'static str {
    let n = name.to_lowercase();
    if n.contains("判决") || n.contains("裁定") || n.contains("judgment") {
        crate::models::ROLE_COURT_PROVIDED
    } else if n.contains("证据") || n.contains("流水") || n.contains("发票") {
        crate::models::ROLE_EVIDENCE
    } else if n.contains("起诉状") || n.contains("答辩状") {
        crate::models::ROLE_COURT_PROVIDED
    } else if n.contains("合同") || n.contains("协议") || n.contains("contract") {
        crate::models::ROLE_FACT_SOURCE
    } else if n.contains("法条") || n.contains("司法解释") {
        crate::models::ROLE_LEGAL_BASIS
    } else if n.contains("意见") || n.contains("提纲") || n.contains("报告") {
        crate::models::ROLE_FINAL_OUTPUT
    } else if n.contains("草稿") || n.contains("draft") {
        crate::models::ROLE_DRAFT
    } else if n.contains("微信") || n.contains("聊天") {
        crate::models::ROLE_FACT_SOURCE
    } else {
        crate::models::ROLE_WORKING_DOCUMENT
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::apply_schema;
    use crate::models::{Work, SRC_CHAT_INPUT};
    use crate::{insert_work, set_work_case};
    use crate::cases::insert_case;
    use crate::models::Case;

    fn mem() -> Connection {
        let c = Connection::open_in_memory().unwrap();
        apply_schema(&c).unwrap();
        c
    }

    #[test]
    fn hash_dedup_and_scope_isolation() {
        let conn = mem();
        let case_a = Case::new("案A");
        let case_b = Case::new("案B");
        insert_case(&conn, &case_a).unwrap();
        insert_case(&conn, &case_b).unwrap();
        let wa = Work::new_open("sa", "/tmp/a.jsonl");
        let wb = Work::new_open("sb", "/tmp/b.jsonl");
        insert_work(&conn, &wa).unwrap();
        insert_work(&conn, &wb).unwrap();
        set_work_case(&conn, &wa.id, &case_a.id).unwrap();
        set_work_case(&conn, &wb.id, &case_b.id).unwrap();

        let sha = sha256_hex(b"hello-contract");
        let mut m = Material::new("合同.pdf", SRC_CHAT_INPUT, "materials/x/合同.pdf", "application/pdf", &sha);
        m.role = "contract".into();
        let stored = get_or_insert(&conn, &m).unwrap();
        let again = get_or_insert(&conn, &m).unwrap();
        assert_eq!(stored.id, again.id);

        link_work(&conn, &stored.id, &wa.id).unwrap();
        link_case(&conn, &stored.id, &case_a.id).unwrap();

        assert_eq!(list_for_case(&conn, &case_a.id).unwrap().len(), 1);
        assert!(list_for_case(&conn, &case_b.id).unwrap().is_empty());
        assert_eq!(list_for_work(&conn, &wa.id).unwrap().len(), 1);
        assert!(list_for_work(&conn, &wb.id).unwrap().is_empty());
        assert!(list_unclassified(&conn).unwrap().is_empty());
    }

    #[test]
    fn migrate_uploads_unclassified_idempotent() {
        let dir = tempfile::tempdir().unwrap();
        let uploads = dir.path().join("uploads");
        std::fs::create_dir_all(&uploads).unwrap();
        std::fs::write(uploads.join("判决书.pdf"), b"%PDF-fake").unwrap();
        let conn = mem();
        let n1 = migrate_uploads(&conn, dir.path()).unwrap();
        let n2 = migrate_uploads(&conn, dir.path()).unwrap();
        assert_eq!(n1, 1);
        assert_eq!(n2, 0);
        let u = list_unclassified(&conn).unwrap();
        assert_eq!(u.len(), 1);
        assert_eq!(u[0].title, "判决书.pdf");
        assert_eq!(u[0].source, SRC_IMPORT);
    }

    #[test]
    fn set_role_persists() {
        let conn = mem();
        let m = Material::new(
            "合同.pdf",
            SRC_CHAT_INPUT,
            "materials/x/a.pdf",
            "application/pdf",
            "h-role",
        );
        insert_material(&conn, &m).unwrap();
        assert!(set_material_role(&conn, &m.id, crate::models::ROLE_EVIDENCE).unwrap());
        let got = get_material(&conn, &m.id).unwrap().unwrap();
        assert_eq!(got.role, crate::models::ROLE_EVIDENCE);
    }

    #[test]
    fn filing_work_brings_its_materials_to_the_case() {
        let conn = mem();
        let cse = Case::new("案A");
        insert_case(&conn, &cse).unwrap();
        let w = Work::new_open("s-file", "/tmp/file.jsonl");
        insert_work(&conn, &w).unwrap();
        let mut m = Material::new(
            "合同.pdf",
            SRC_CHAT_INPUT,
            "materials/x/合同.pdf",
            "application/pdf",
            "hash-file",
        );
        m.persist = crate::models::PERSIST_TEMPORARY.into();
        insert_material(&conn, &m).unwrap();
        link_work(&conn, &m.id, &w.id).unwrap();
        assert!(list_for_case(&conn, &cse.id).unwrap().is_empty());
        set_work_case(&conn, &w.id, &cse.id).unwrap();
        let on_case = list_for_case(&conn, &cse.id).unwrap();
        assert_eq!(on_case.len(), 1);
        assert_eq!(on_case[0].id, m.id);
        assert_eq!(on_case[0].persist, crate::models::PERSIST_PERSISTENT);
    }
}
