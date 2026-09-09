//! Lawyer-desktop work domain.
//!
//! A [`Work`] is what the lawyer sees in 「今天的工作」.
//! The chat JSONL is only the transcript (`session_path`), not the product object.

mod case_model;
mod case_state;
mod cases;
mod db;
mod domain;
mod materials;
mod models;
mod rels;
mod storage;

pub use case_state::{
    merge_into_case, merge_state, parse_state, replace_state, snapshot_text, write_state_json,
    CaseDecision, CaseState, CaseStatePatch, CaseTask,
};
pub use cases::{get_case, insert_case, list_cases, update_case_identity};
pub use db::{
    delete_by_session_path, init_db, insert_work, list_works, list_works_for_case, migrate_sessions,
    set_work_case, set_work_kind_by_session_id, set_work_status_by_session_id, touch_by_session_id,
    update_title_by_session_path, work_by_id, work_by_session_id, work_for_session_path, WorkError,
};
pub use domain::{
    add_material_rel, ensure_local_org, ensure_local_person, get_case_snapshot, get_person,
    person_turn_prompt,
    confirm_material_as_knowledge, import_identity_yaml, insert_agent_run, insert_case_communication, insert_case_evidence,
    insert_case_fact, insert_case_issue, insert_case_legal_basis, insert_case_party,
    insert_case_strategy, insert_case_timeline, insert_decision, insert_experience, insert_memory,
    insert_output, insert_task, link_knowledge, list_agent_runs_for_case, list_outputs_for_work,
    ensure_output_for_work, latest_output_title_by_work, list_case_communications,
    list_case_evidence, list_case_facts, list_case_issues, list_case_legal_basis, list_case_parties,
    list_case_strategy, list_case_timeline, list_decisions_for_case, list_experiences, list_memories,
    list_outputs_for_case, list_tasks_for_case, list_tasks_for_work, memories_for_context,
    memory_rank, memory_source_weight, promote_material_to_case, rebuild_case_snapshot,
    remember_material_as_memory, replace_case_parties, replace_case_workspace, replace_facts_issues,
    set_task_status, sync_memory_index, upsert_memory_index, apply_case_patch,
    confirm_case_fact, delete_case_board_item, record_case_evidence,
    rebuild_derived_case, save_case_workspace, load_case_workspace, save_person, set_case_stage,
    case_state_from_tables, search_memories_fts, storage_layers, sync_from_case_state,
    write_case_snapshot, AgentRun, CaseWorkspaceView, CaseWorkspaceWrite, CaseEvidenceWrite,
    CaseFactRow, CaseIssueRow, CasePartyRow, CaseTimelineRow, CaseLegalBasisRow, CaseStrategyRow,
    CaseCommunicationRow, CaseEvidenceRow,
    Decision, DomainMemory, Experience, Output, Person, Task, MEM_CASE, MEM_ORG, MEM_PERSONAL,
    ORG_LOCAL, PERSON_LOCAL, SRC_DECISION_DERIVED, SRC_IMPORTED, SRC_INFERRED, SRC_USER_EXPLICIT,
};
pub use materials::{
    get_by_sha256, get_material, get_or_insert, infer_biz_type, infer_role, infer_tech_type,
    insert_material, latest_by_title_for_work, link_case, link_work, list_for_case, list_for_work,
    list_unclassified, migrate_uploads, mime_from_name, put_material_text, safe_filename,
    set_material_role, sha256_hex,
};
pub use models::{
    kind_label_zh, skill_name_for_kind, Case, Material, Work, CASE_ACTIVE, CASE_ARCHIVED,
    CASE_CLOSED, KIND_CASE, KIND_COMPLIANCE, KIND_CONTRACT, KIND_LITIGATION, KIND_MEMO, KIND_STATUTE,
    LAYER_INPUT, LAYER_OUTPUT, LAYER_WORKING, MAT_UPLOADED, PERSIST_PERSISTENT, PERSIST_TEMPORARY,
    PROC_PARSED, PROC_RAW, PROC_STRUCTURED, ROLE_AI_GENERATED, ROLE_CASE_BACKGROUND, ROLE_DRAFT,
    ROLE_EVIDENCE, ROLE_FACT_SOURCE, ROLE_FINAL_OUTPUT, ROLE_LEGAL_BASIS, ROLE_REFERENCE,
    ROLE_CLIENT_PROVIDED, ROLE_OPPOSING, ROLE_WORKING_DOCUMENT, SRC_AGENT_OUTPUT, SRC_AI_DERIVED, SRC_CASE_INPUT, SRC_CHAT_INPUT,
    SRC_EXTERNAL, SRC_IMPORT, SRC_SYSTEM, SRC_UPLOAD, STATUS_ARCHIVED, STATUS_DONE, STATUS_OPEN,
    WORK_TYPE_CASE, WORK_TYPE_CHAT,
};
pub use rels::{
    link_material_contradicts_fact, link_material_references_statute, link_material_supports_fact,
    link_material_to_task, link_objects, list_related, KIND_AGENT_RUN, KIND_OUTPUT, KIND_WORK,
    REL_ATTACHED_TO, REL_CONTRADICTS,
    REL_DERIVED_FROM, REL_GENERATED_FROM, REL_REFERENCES, REL_RELATED_TO, REL_REPLACES, REL_SUPPORTS,
    REL_VERSION_OF,
};
pub use storage::{
    ext_of, resolve_domain_db_path, StorageLayout, LAYER_CACHE, LAYER_DERIVED, LAYER_INDEX,
    LAYER_SOT,
};
