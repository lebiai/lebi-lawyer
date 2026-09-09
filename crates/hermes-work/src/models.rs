use serde::{Deserialize, Serialize};

pub const STATUS_OPEN: &str = "open";
pub const STATUS_DONE: &str = "done";
pub const STATUS_ARCHIVED: &str = "archived";

pub const KIND_CONTRACT: &str = "contract-review";
pub const KIND_CASE: &str = "case-analysis";
pub const KIND_MEMO: &str = "legal-memo";
pub const KIND_COMPLIANCE: &str = "regulation-check";
pub const KIND_LITIGATION: &str = "litigation-strategy";
pub const KIND_STATUTE: &str = "statute";

/// Industry skill to inject for this work kind. `statute` has none (engine tools).
pub fn skill_name_for_kind(kind: &str) -> Option<&'static str> {
    match kind {
        KIND_CONTRACT => Some("contract-review"),
        KIND_CASE => Some("case-analysis"),
        KIND_MEMO => Some("legal-memo"),
        KIND_COMPLIANCE => Some("regulation-check"),
        KIND_LITIGATION => Some("litigation-strategy"),
        _ => None,
    }
}

pub fn kind_label_zh(kind: &str) -> &str {
    match kind {
        KIND_CONTRACT => "合同审查",
        KIND_CASE => "裁判文书分析",
        KIND_MEMO => "法律备忘录",
        KIND_COMPLIANCE => "合规检查",
        KIND_LITIGATION => "诉讼策略",
        KIND_STATUTE => "查法条",
        _ => "",
    }
}

pub const WORK_TYPE_CHAT: &str = "chat";
pub const WORK_TYPE_CASE: &str = "case";

/// One unit of lawyer work. V1: one work owns one session JSONL.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Work {
    pub id: String,
    pub title: String,
    pub status: String,
    /// What kind of daily work this is. Empty = untyped (plain start).
    pub kind: String,
    /// `chat` (碎活) or `case` (案件工作). Document: Work type = CHAT | CASE.
    pub work_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub case_id: Option<String>,
    pub session_id: String,
    pub session_path: String,
    pub created_at: String,
    pub updated_at: String,
    pub last_active_at: String,
    /// When this work was first filed to a case. Empty if never filed.
    #[serde(default)]
    pub case_filed_at: String,
}

impl Work {
    pub fn new_open(session_id: impl Into<String>, session_path: impl Into<String>) -> Self {
        let now = chrono::Utc::now().to_rfc3339();
        Self {
            id: format!("wrk_{}", uuid::Uuid::new_v4().simple()),
            title: String::new(),
            status: STATUS_OPEN.to_string(),
            kind: String::new(),
            work_type: WORK_TYPE_CHAT.into(),
            case_id: None,
            session_id: session_id.into(),
            session_path: session_path.into(),
            created_at: now.clone(),
            updated_at: now.clone(),
            last_active_at: now,
            case_filed_at: String::new(),
        }
    }
}

pub const CASE_ACTIVE: &str = "active";
pub const CASE_CLOSED: &str = "closed";
pub const CASE_ARCHIVED: &str = "archived";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Case {
    pub id: String,
    pub title: String,
    pub status: String,
    pub parties_json: String,
    pub cause: String,
    pub state_json: String,
    /// 接案 / 事实调查 / 法律研究 / 证据准备 / 策略制定 / 文书制作 / 诉讼谈判 / 庭审 / 执行 / 归档
    pub stage: String,
    pub timeline_json: String,
    pub strategy_json: String,
    pub legal_issues_json: String,
    pub legal_basis_json: String,
    pub communications_json: String,
    pub created_at: String,
    pub updated_at: String,
}

impl Case {
    pub fn new(title: impl Into<String>) -> Self {
        let now = chrono::Utc::now().to_rfc3339();
        Self {
            id: format!("cse_{}", uuid::Uuid::new_v4().simple()),
            title: title.into(),
            status: CASE_ACTIVE.to_string(),
            parties_json: "[]".into(),
            cause: String::new(),
            state_json: "{}".into(),
            stage: String::new(),
            timeline_json: "[]".into(),
            strategy_json: "{}".into(),
            legal_issues_json: "[]".into(),
            legal_basis_json: "[]".into(),
            communications_json: "[]".into(),
            created_at: now.clone(),
            updated_at: now,
        }
    }
}

pub const SRC_UPLOAD: &str = "upload";
pub const SRC_CHAT_INPUT: &str = "chat_input";
pub const SRC_CASE_INPUT: &str = "case_input";
pub const SRC_AGENT_OUTPUT: &str = "agent_output";
pub const SRC_AI_DERIVED: &str = "ai_derived";
pub const SRC_IMPORT: &str = "import";
pub const SRC_EXTERNAL: &str = "external_import";
pub const SRC_SYSTEM: &str = "system_generated";

pub const PERSIST_TEMPORARY: &str = "temporary";
pub const PERSIST_PERSISTENT: &str = "persistent";

pub const PROC_RAW: &str = "raw";
pub const PROC_PARSED: &str = "parsed";
pub const PROC_STRUCTURED: &str = "structured";

pub const MAT_UPLOADED: &str = "uploaded";

pub const LAYER_INPUT: &str = "input";
pub const LAYER_WORKING: &str = "working";
pub const LAYER_OUTPUT: &str = "output";

pub const ROLE_CASE_BACKGROUND: &str = "CASE_BACKGROUND";
pub const ROLE_FACT_SOURCE: &str = "FACT_SOURCE";
pub const ROLE_EVIDENCE: &str = "EVIDENCE";
pub const ROLE_LEGAL_BASIS: &str = "LEGAL_BASIS";
pub const ROLE_REFERENCE: &str = "REFERENCE";
pub const ROLE_WORKING_DOCUMENT: &str = "WORKING_DOCUMENT";
pub const ROLE_DRAFT: &str = "DRAFT";
pub const ROLE_FINAL_OUTPUT: &str = "FINAL_OUTPUT";
pub const ROLE_CLIENT_PROVIDED: &str = "CLIENT_PROVIDED";
pub const ROLE_COURT_PROVIDED: &str = "COURT_PROVIDED";
pub const ROLE_OPPOSING: &str = "OPPOSING_PARTY_PROVIDED";
pub const ROLE_AI_GENERATED: &str = "AI_GENERATED";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Material {
    pub id: String,
    pub title: String,
    pub source: String,
    pub role: String,
    pub rel_path: String,
    pub mime: String,
    pub sha256: String,
    pub version: i32,
    pub created_at: String,
    pub tech_type: String,
    pub biz_type: String,
    /// `temporary` (Chat default) or `persistent`.
    pub persist: String,
    /// `raw` | `parsed` | `structured`
    pub processing: String,
    pub parsed_rel: String,
    pub structured_json: String,
    pub parent_id: Option<String>,
    pub origin_work_id: Option<String>,
    pub size_bytes: i64,
    /// uploaded | processing | parsed | indexed | classified | structured | verified | archived | deleted
    pub status: String,
    pub change_summary: String,
    /// input | working | output (Chat material layers)
    pub layer: String,
}

impl Material {
    pub fn new(
        title: impl Into<String>,
        source: impl Into<String>,
        rel_path: impl Into<String>,
        mime: impl Into<String>,
        sha256: impl Into<String>,
    ) -> Self {
        Self {
            id: format!("mat_{}", uuid::Uuid::new_v4().simple()),
            title: title.into(),
            source: source.into(),
            role: "other".into(),
            rel_path: rel_path.into(),
            mime: mime.into(),
            sha256: sha256.into(),
            version: 1,
            created_at: chrono::Utc::now().to_rfc3339(),
            tech_type: String::new(),
            biz_type: String::new(),
            persist: PERSIST_PERSISTENT.into(),
            processing: PROC_RAW.into(),
            parsed_rel: String::new(),
            structured_json: String::new(),
            parent_id: None,
            origin_work_id: None,
            size_bytes: 0,
            status: MAT_UPLOADED.into(),
            change_summary: String::new(),
            layer: LAYER_WORKING.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skill_follows_kind_except_statute() {
        assert_eq!(skill_name_for_kind(KIND_CONTRACT), Some("contract-review"));
        assert_eq!(skill_name_for_kind(KIND_CASE), Some("case-analysis"));
        assert_eq!(skill_name_for_kind(KIND_MEMO), Some("legal-memo"));
        assert_eq!(skill_name_for_kind(KIND_COMPLIANCE), Some("regulation-check"));
        assert_eq!(skill_name_for_kind(KIND_LITIGATION), Some("litigation-strategy"));
        assert_eq!(skill_name_for_kind(KIND_STATUTE), None);
        assert_eq!(skill_name_for_kind(""), None);
        assert_eq!(kind_label_zh(KIND_CONTRACT), "合同审查");
    }
}
