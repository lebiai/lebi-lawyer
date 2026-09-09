//! L1 domain objects: Person / Task / Decision / Output / AgentRun / Memory / Experience.

use hermes_work::{
    AgentRun, Decision, DomainMemory, Experience, Output, Person, Task, MEM_CASE, MEM_ORG,
    MEM_PERSONAL, PERSON_LOCAL, SRC_USER_EXPLICIT,
};
use serde::Serialize;
use tauri::State;

use crate::error::GuiError;
use crate::state::AppState;

use super::work::lock_db;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PersonDto {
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
    pub updated_at: String,
}

impl From<Person> for PersonDto {
    fn from(p: Person) -> Self {
        Self {
            id: p.id,
            name: p.name,
            role: p.role,
            practice_areas_json: p.practice_areas_json,
            preferred_courts_json: p.preferred_courts_json,
            preferences_json: p.preferences_json,
            specialties_json: p.specialties_json,
            analysis_habit: p.analysis_habit,
            doc_structure: p.doc_structure,
            expression: p.expression,
            updated_at: p.updated_at,
        }
    }
}

#[tauri::command]
pub async fn get_local_person(state: State<'_, AppState>) -> Result<PersonDto, GuiError> {
    let db = lock_db(&state)?;
    let p = hermes_work::ensure_local_person(&db).map_err(|e| GuiError::Internal(e.to_string()))?;
    Ok(PersonDto::from(p))
}

#[tauri::command]
pub async fn save_local_person(
    state: State<'_, AppState>,
    name: String,
    practice_areas_json: String,
    preferred_courts_json: String,
    preferences_json: String,
    specialties_json: Option<String>,
    analysis_habit: Option<String>,
    doc_structure: Option<String>,
    expression: Option<String>,
) -> Result<(), GuiError> {
    let db = lock_db(&state)?;
    let mut p = hermes_work::ensure_local_person(&db).map_err(|e| GuiError::Internal(e.to_string()))?;
    p.name = name;
    p.practice_areas_json = practice_areas_json;
    p.preferred_courts_json = preferred_courts_json;
    p.preferences_json = preferences_json;
    if let Some(s) = specialties_json {
        p.specialties_json = s;
    }
    if let Some(s) = analysis_habit {
        p.analysis_habit = s;
    }
    if let Some(s) = doc_structure {
        p.doc_structure = s;
    }
    if let Some(s) = expression {
        p.expression = s;
    }
    hermes_work::save_person(&db, &p).map_err(|e| GuiError::Internal(e.to_string()))?;
    Ok(())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskDto {
    pub id: String,
    pub title: String,
    pub status: String,
    pub kind: String,
    pub work_id: Option<String>,
    pub case_id: Option<String>,
    pub due_at: Option<String>,
    pub created_at: String,
}

impl From<Task> for TaskDto {
    fn from(t: Task) -> Self {
        Self {
            id: t.id,
            title: t.title,
            status: t.status,
            kind: t.kind,
            work_id: t.work_id,
            case_id: t.case_id,
            due_at: t.due_at,
            created_at: t.created_at,
        }
    }
}

#[tauri::command]
pub async fn list_domain_tasks(
    state: State<'_, AppState>,
    case_id: Option<String>,
    session_id: Option<String>,
) -> Result<Vec<TaskDto>, GuiError> {
    let db = lock_db(&state)?;
    let rows = if let Some(cid) = case_id.filter(|s| !s.is_empty()) {
        hermes_work::list_tasks_for_case(&db, &cid).map_err(|e| GuiError::Internal(e.to_string()))?
    } else if let Some(sid) = session_id.filter(|s| !s.is_empty()) {
        match hermes_work::work_by_session_id(&db, &sid)
            .map_err(|e| GuiError::Internal(e.to_string()))?
        {
            Some(w) => hermes_work::list_tasks_for_work(&db, &w.id)
                .map_err(|e| GuiError::Internal(e.to_string()))?,
            None => Vec::new(),
        }
    } else {
        Vec::new()
    };
    Ok(rows.into_iter().map(TaskDto::from).collect())
}

#[tauri::command]
pub async fn create_domain_task(
    state: State<'_, AppState>,
    title: String,
    kind: Option<String>,
    case_id: Option<String>,
    session_id: Option<String>,
    due_at: Option<String>,
) -> Result<TaskDto, GuiError> {
    let title = title.trim();
    if title.is_empty() {
        return Err(GuiError::Internal("请填写任务".into()));
    }
    let db = lock_db(&state)?;
    let mut t = Task::new(title);
    t.kind = kind.unwrap_or_default();
    t.case_id = case_id.filter(|s| !s.is_empty());
    t.due_at = due_at.filter(|s| !s.is_empty());
    if let Some(sid) = session_id.filter(|s| !s.is_empty()) {
        if let Some(w) = hermes_work::work_by_session_id(&db, &sid)
            .map_err(|e| GuiError::Internal(e.to_string()))?
        {
            t.work_id = Some(w.id);
            if t.case_id.is_none() {
                t.case_id = w.case_id;
            }
        }
    }
    hermes_work::insert_task(&db, &t).map_err(|e| GuiError::Internal(e.to_string()))?;
    Ok(TaskDto::from(t))
}

#[tauri::command]
pub async fn set_domain_task_status(
    state: State<'_, AppState>,
    id: String,
    status: String,
) -> Result<(), GuiError> {
    let db = lock_db(&state)?;
    let ok = hermes_work::set_task_status(&db, &id, &status)
        .map_err(|e| GuiError::Internal(e.to_string()))?;
    if !ok {
        return Err(GuiError::NotFound("找不到这条待办".into()));
    }
    Ok(())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DecisionDto {
    pub id: String,
    pub body: String,
    pub reason: String,
    pub actor: String,
    pub decided_at: String,
    pub case_id: Option<String>,
}

impl From<Decision> for DecisionDto {
    fn from(d: Decision) -> Self {
        Self {
            id: d.id,
            body: d.body,
            reason: d.reason,
            actor: d.actor,
            decided_at: d.decided_at,
            case_id: d.case_id,
        }
    }
}

#[tauri::command]
pub async fn list_domain_decisions(
    state: State<'_, AppState>,
    case_id: String,
) -> Result<Vec<DecisionDto>, GuiError> {
    let db = lock_db(&state)?;
    let rows = hermes_work::list_decisions_for_case(&db, &case_id)
        .map_err(|e| GuiError::Internal(e.to_string()))?;
    Ok(rows.into_iter().map(DecisionDto::from).collect())
}

#[tauri::command]
pub async fn create_domain_decision(
    state: State<'_, AppState>,
    body: String,
    reason: Option<String>,
    actor: Option<String>,
    case_id: Option<String>,
    session_id: Option<String>,
) -> Result<DecisionDto, GuiError> {
    let body = body.trim();
    if body.is_empty() {
        return Err(GuiError::Internal("请填写决定".into()));
    }
    let db = lock_db(&state)?;
    let mut d = Decision::new(body);
    d.reason = reason.unwrap_or_default();
    d.actor = actor.unwrap_or_else(|| "律师".into());
    d.case_id = case_id.filter(|s| !s.is_empty());
    if let Some(sid) = session_id.filter(|s| !s.is_empty()) {
        if let Some(w) = hermes_work::work_by_session_id(&db, &sid)
            .map_err(|e| GuiError::Internal(e.to_string()))?
        {
            d.work_id = Some(w.id);
            if d.case_id.is_none() {
                d.case_id = w.case_id;
            }
        }
    }
    hermes_work::insert_decision(&db, &d).map_err(|e| GuiError::Internal(e.to_string()))?;
    Ok(DecisionDto::from(d))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OutputDto {
    pub id: String,
    pub kind: String,
    pub title: String,
    pub material_id: Option<String>,
    pub work_id: Option<String>,
    pub case_id: Option<String>,
    pub created_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_rel_path: Option<String>,
}

impl From<Output> for OutputDto {
    fn from(o: Output) -> Self {
        Self {
            id: o.id,
            kind: o.kind,
            title: o.title,
            material_id: o.material_id,
            work_id: o.work_id,
            case_id: o.case_id,
            created_at: o.created_at,
            file_name: None,
            file_rel_path: None,
        }
    }
}

fn output_dto_with_file(db: &rusqlite::Connection, o: Output) -> OutputDto {
    let mut dto = OutputDto::from(o);
    if let Some(mid) = dto.material_id.as_deref().filter(|s| !s.is_empty()) {
        if let Ok(Some(m)) = hermes_work::get_material(db, mid) {
            dto.file_name = Some(m.title);
            dto.file_rel_path = Some(m.rel_path);
        }
    }
    dto
}

#[tauri::command]
pub async fn list_domain_outputs(
    state: State<'_, AppState>,
    case_id: String,
) -> Result<Vec<OutputDto>, GuiError> {
    let db = lock_db(&state)?;
    let rows = hermes_work::list_outputs_for_case(&db, &case_id)
        .map_err(|e| GuiError::Internal(e.to_string()))?;
    Ok(rows
        .into_iter()
        .map(|o| output_dto_with_file(&db, o))
        .collect())
}

#[tauri::command]
pub async fn create_domain_output(
    state: State<'_, AppState>,
    kind: String,
    title: String,
    material_id: Option<String>,
    case_id: Option<String>,
    session_id: Option<String>,
) -> Result<OutputDto, GuiError> {
    let title = title.trim();
    if title.is_empty() {
        return Err(GuiError::Internal("请填写成果名称".into()));
    }
    let db = lock_db(&state)?;
    let mut o = Output::new(kind, title);
    o.material_id = material_id.filter(|s| !s.is_empty());
    o.case_id = case_id.filter(|s| !s.is_empty());
    if let Some(sid) = session_id.filter(|s| !s.is_empty()) {
        if let Some(w) = hermes_work::work_by_session_id(&db, &sid)
            .map_err(|e| GuiError::Internal(e.to_string()))?
        {
            o.work_id = Some(w.id);
            if o.case_id.is_none() {
                o.case_id = w.case_id;
            }
        }
    }
    hermes_work::insert_output(&db, &o).map_err(|e| GuiError::Internal(e.to_string()))?;
    Ok(OutputDto::from(o))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentRunDto {
    pub id: String,
    pub work_id: Option<String>,
    pub task_id: Option<String>,
    pub case_id: Option<String>,
    pub result: String,
    pub created_at: String,
}

impl From<AgentRun> for AgentRunDto {
    fn from(r: AgentRun) -> Self {
        Self {
            id: r.id,
            work_id: r.work_id,
            task_id: r.task_id,
            case_id: r.case_id,
            result: r.result,
            created_at: r.created_at,
        }
    }
}

#[tauri::command]
pub async fn list_domain_agent_runs(
    state: State<'_, AppState>,
    case_id: String,
) -> Result<Vec<AgentRunDto>, GuiError> {
    let db = lock_db(&state)?;
    let rows = hermes_work::list_agent_runs_for_case(&db, &case_id)
        .map_err(|e| GuiError::Internal(e.to_string()))?;
    Ok(rows.into_iter().map(AgentRunDto::from).collect())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DomainMemoryDto {
    pub id: String,
    pub scope: String,
    pub scope_id: Option<String>,
    pub mem_type: String,
    pub content: String,
    pub importance: f64,
    pub confidence: f64,
    pub source: String,
    pub created_at: String,
}

impl From<DomainMemory> for DomainMemoryDto {
    fn from(m: DomainMemory) -> Self {
        Self {
            id: m.id,
            scope: m.scope,
            scope_id: m.scope_id,
            mem_type: m.mem_type,
            content: m.content,
            importance: m.importance,
            confidence: m.confidence,
            source: m.source,
            created_at: m.created_at,
        }
    }
}

fn parse_scope(s: &str) -> &'static str {
    match s {
        "organization" | "org" => MEM_ORG,
        "case" => MEM_CASE,
        _ => MEM_PERSONAL,
    }
}

#[tauri::command]
pub async fn list_domain_memories(
    state: State<'_, AppState>,
    scope: Option<String>,
    scope_id: Option<String>,
) -> Result<Vec<DomainMemoryDto>, GuiError> {
    let db = lock_db(&state)?;
    let rows = hermes_work::list_memories(
        &db,
        scope.as_deref().map(parse_scope),
        scope_id.as_deref().filter(|s| !s.is_empty()),
    )
    .map_err(|e| GuiError::Internal(e.to_string()))?;
    Ok(rows.into_iter().map(DomainMemoryDto::from).collect())
}

#[tauri::command]
pub async fn create_domain_memory(
    state: State<'_, AppState>,
    content: String,
    scope: String,
    scope_id: Option<String>,
    source: Option<String>,
    confidence: Option<f64>,
) -> Result<DomainMemoryDto, GuiError> {
    let content = content.trim();
    if content.is_empty() {
        return Err(GuiError::Internal("请填写记忆内容".into()));
    }
    let db = lock_db(&state)?;
    let mut m = DomainMemory::new(parse_scope(&scope), content, source.unwrap_or_else(|| SRC_USER_EXPLICIT.into()));
    m.scope_id = scope_id.filter(|s| !s.is_empty()).or_else(|| {
        if m.scope == MEM_PERSONAL {
            Some(PERSON_LOCAL.into())
        } else {
            None
        }
    });
    if let Some(c) = confidence {
        m.confidence = c.clamp(0.0, 1.0);
    }
    hermes_work::insert_memory(&db, &m).map_err(|e| GuiError::Internal(e.to_string()))?;
    Ok(DomainMemoryDto::from(m))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExperienceDto {
    pub id: String,
    pub scope: String,
    pub situation: String,
    pub approach: String,
    pub outcome: String,
    pub lesson: String,
    pub confidence: f64,
}

impl From<Experience> for ExperienceDto {
    fn from(e: Experience) -> Self {
        Self {
            id: e.id,
            scope: e.scope,
            situation: e.situation,
            approach: e.approach,
            outcome: e.outcome,
            lesson: e.lesson,
            confidence: e.confidence,
        }
    }
}

#[tauri::command]
pub async fn list_domain_experiences(
    state: State<'_, AppState>,
    scope: Option<String>,
) -> Result<Vec<ExperienceDto>, GuiError> {
    let db = lock_db(&state)?;
    let rows = hermes_work::list_experiences(&db, scope.as_deref().map(parse_scope))
        .map_err(|e| GuiError::Internal(e.to_string()))?;
    Ok(rows.into_iter().map(ExperienceDto::from).collect())
}

#[tauri::command]
pub async fn list_storage_layers(
    state: State<'_, AppState>,
) -> Result<Vec<(String, String, String)>, GuiError> {
    let db = lock_db(&state)?;
    hermes_work::storage_layers(&db).map_err(|e| GuiError::Internal(e.to_string()))
}
