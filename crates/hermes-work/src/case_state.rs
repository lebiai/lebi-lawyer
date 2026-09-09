//! Compat case state block (`cases.state_json`).
//! Tables are the source of truth; this JSON is rebuilt from tables.
//! [`write_state_json`] writes facts/issues/decisions/tasks into those tables
//! and does not replace timeline / strategy / legal_basis / communications / parties / evidence.

use rusqlite::Connection;
use serde::{Deserialize, Serialize};

use crate::db::Result;

const MAX_LIST: usize = 20;
const MAX_DECISIONS: usize = 30;
const MAX_TASKS: usize = 30;
const MAX_ITEM: usize = 200;

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct CaseState {
    #[serde(default)]
    pub facts: Vec<String>,
    #[serde(default)]
    pub issues: Vec<String>,
    #[serde(default)]
    pub decisions: Vec<CaseDecision>,
    #[serde(default)]
    pub tasks: Vec<CaseTask>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct CaseDecision {
    #[serde(default)]
    pub id: String,
    pub text: String,
    #[serde(default)]
    pub at: String,
    #[serde(default)]
    pub reason: String,
    #[serde(default)]
    pub actor: String,
    /// When the decision row entered the case. Not shown on the page.
    #[serde(default)]
    pub created_at: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct CaseTask {
    #[serde(default)]
    pub id: String,
    pub title: String,
    #[serde(default = "open_status")]
    pub status: String,
    #[serde(default)]
    pub kind: String,
    /// When the task row entered the case. Not shown on the page.
    #[serde(default)]
    pub created_at: String,
}

fn open_status() -> String {
    "open".into()
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct CaseStatePatch {
    #[serde(default)]
    pub add_facts: Option<Vec<String>>,
    #[serde(default)]
    pub remove_facts: Option<Vec<String>>,
    #[serde(default)]
    pub confirm_facts: Option<Vec<String>>,
    #[serde(default)]
    pub add_issues: Option<Vec<String>>,
    #[serde(default)]
    pub remove_issues: Option<Vec<String>>,
    /// Decision texts to append.
    #[serde(default)]
    pub add_decisions: Option<Vec<String>>,
    /// Task titles to append (status=open).
    #[serde(default)]
    pub add_tasks: Option<Vec<String>>,
    /// Mark existing tasks done/open by title.
    #[serde(default)]
    pub set_task_status: Option<Vec<CaseTask>>,
    #[serde(default)]
    pub set_stage: Option<String>,
    #[serde(default)]
    pub add_timeline: Option<Vec<PatchTimeline>>,
    #[serde(default)]
    pub add_legal_basis: Option<Vec<PatchBasis>>,
    #[serde(default)]
    pub add_strategy: Option<Vec<PatchStrategy>>,
    #[serde(default)]
    pub add_communications: Option<Vec<PatchComm>>,
    /// Lawyer-stated facts: written as confirmed.
    #[serde(default)]
    pub add_stated_facts: Option<Vec<String>>,
    /// Lawyer said this file is evidence.
    #[serde(default)]
    pub add_evidence: Option<Vec<PatchEvidence>>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct PatchTimeline {
    #[serde(default)]
    pub occurred_at: String,
    #[serde(default)]
    pub body: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct PatchBasis {
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub citation: String,
    #[serde(default)]
    pub body: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct PatchStrategy {
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub body: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct PatchComm {
    #[serde(default)]
    pub occurred_at: String,
    #[serde(default)]
    pub channel: String,
    #[serde(default)]
    pub body: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct PatchEvidence {
    #[serde(default)]
    pub material_id: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub fact: String,
    #[serde(default)]
    pub stance: String,
}

impl CaseStatePatch {
    pub fn is_empty(&self) -> bool {
        fn none_or_empty(v: &Option<Vec<String>>) -> bool {
            v.as_ref().map(|x| x.is_empty()).unwrap_or(true)
        }
        none_or_empty(&self.add_facts)
            && none_or_empty(&self.remove_facts)
            && none_or_empty(&self.confirm_facts)
            && none_or_empty(&self.add_issues)
            && none_or_empty(&self.remove_issues)
            && none_or_empty(&self.add_decisions)
            && none_or_empty(&self.add_tasks)
            && self
                .set_task_status
                .as_ref()
                .map(|x| x.is_empty())
                .unwrap_or(true)
            && self
                .set_stage
                .as_ref()
                .map(|s| s.trim().is_empty())
                .unwrap_or(true)
            && self
                .add_timeline
                .as_ref()
                .map(|x| x.is_empty())
                .unwrap_or(true)
            && self
                .add_legal_basis
                .as_ref()
                .map(|x| x.is_empty())
                .unwrap_or(true)
            && self
                .add_strategy
                .as_ref()
                .map(|x| x.is_empty())
                .unwrap_or(true)
            && self
                .add_communications
                .as_ref()
                .map(|x| x.is_empty())
                .unwrap_or(true)
            && none_or_empty(&self.add_stated_facts)
            && self
                .add_evidence
                .as_ref()
                .map(|x| x.is_empty())
                .unwrap_or(true)
    }
}

pub fn parse_state(json: &str) -> CaseState {
    let raw = json.trim();
    if raw.is_empty() || raw == "{}" {
        return CaseState::default();
    }
    serde_json::from_str(raw).unwrap_or_default()
}

fn clip(s: &str) -> Option<String> {
    let t = s.trim();
    if t.is_empty() {
        return None;
    }
    let t: String = t.chars().take(MAX_ITEM).collect();
    Some(t)
}

fn append_unique(list: &mut Vec<String>, add: &[String], cap: usize) {
    for s in add {
        let Some(s) = clip(s) else { continue };
        if list.iter().any(|x| x == &s) {
            continue;
        }
        if list.len() >= cap {
            break;
        }
        list.push(s);
    }
}

fn remove_exact(list: &mut Vec<String>, remove: &[String]) {
    for s in remove {
        let t = s.trim();
        if t.is_empty() {
            continue;
        }
        list.retain(|x| x != t);
    }
}

pub fn merge_state(mut cur: CaseState, patch: &CaseStatePatch) -> CaseState {
    if let Some(v) = &patch.remove_facts {
        remove_exact(&mut cur.facts, v);
    }
    if let Some(v) = &patch.add_facts {
        append_unique(&mut cur.facts, v, MAX_LIST);
    }
    if let Some(v) = &patch.remove_issues {
        remove_exact(&mut cur.issues, v);
    }
    if let Some(v) = &patch.add_issues {
        append_unique(&mut cur.issues, v, MAX_LIST);
    }
    if let Some(v) = &patch.add_decisions {
        let now = chrono::Utc::now().to_rfc3339();
        for s in v {
            let Some(text) = clip(s) else { continue };
            if cur.decisions.iter().any(|d| d.text == text) {
                continue;
            }
            if cur.decisions.len() >= MAX_DECISIONS {
                break;
            }
            cur.decisions.push(CaseDecision {
                id: String::new(),
                text,
                at: now.clone(),
                reason: String::new(),
                actor: "律师".into(),
                created_at: now.clone(),
            });
        }
    }
    if let Some(v) = &patch.add_tasks {
        for s in v {
            let Some(title) = clip(s) else { continue };
            if cur.tasks.iter().any(|t| t.title == title) {
                continue;
            }
            if cur.tasks.len() >= MAX_TASKS {
                break;
            }
            cur.tasks.push(CaseTask {
                id: String::new(),
                title,
                status: "open".into(),
                kind: String::new(),
                created_at: String::new(),
            });
        }
    }
    if let Some(v) = &patch.set_task_status {
        for t in v {
            let Some(title) = clip(&t.title) else { continue };
            let status = if t.status.trim() == "done" {
                "done"
            } else {
                "open"
            };
            if let Some(ex) = cur.tasks.iter_mut().find(|x| x.title == title) {
                ex.status = status.into();
            }
        }
    }
    cur
}

pub fn replace_state(
    facts: Vec<String>,
    issues: Vec<String>,
    decisions: Vec<String>,
    tasks: Vec<CaseTask>,
) -> CaseState {
    let mut st = CaseState::default();
    append_unique(&mut st.facts, &facts, MAX_LIST);
    append_unique(&mut st.issues, &issues, MAX_LIST);
    let now = chrono::Utc::now().to_rfc3339();
    for s in decisions {
        let Some(text) = clip(&s) else { continue };
        if st.decisions.len() >= MAX_DECISIONS {
            break;
        }
        st.decisions.push(CaseDecision {
            id: String::new(),
            text,
            at: now.clone(),
            reason: String::new(),
            actor: "律师".into(),
            created_at: now.clone(),
        });
    }
    for t in tasks {
        let Some(title) = clip(&t.title) else { continue };
        if st.tasks.len() >= MAX_TASKS {
            break;
        }
        let status = if t.status.trim() == "done" {
            "done"
        } else {
            "open"
        };
        if st.tasks.iter().any(|x| x.title == title) {
            continue;
        }
        st.tasks.push(CaseTask {
            id: String::new(),
            title,
            status: status.into(),
            kind: t.kind,
            created_at: t.created_at,
        });
    }
    st
}

pub fn write_state_json(conn: &Connection, case_id: &str, state: &CaseState) -> Result<bool> {
    let stage: String = conn
        .query_row("SELECT stage FROM cases WHERE id = ?1", [case_id], |r| r.get(0))
        .unwrap_or_default();
    crate::case_model::replace_case_workspace(
        conn,
        case_id,
        &stage,
        &state.facts,
        &state.issues,
        &state.decisions,
        &state.tasks,
    )?;
    Ok(true)
}

pub fn merge_into_case(conn: &Connection, case_id: &str, patch: &CaseStatePatch) -> Result<CaseState> {
    crate::case_model::apply_case_patch(conn, case_id, patch)?;
    let next = crate::case_model::case_state_from_tables(conn, case_id)?;
    let mut run = crate::domain::AgentRun::new();
    run.case_id = Some(case_id.into());
    run.result = "case_state_updated".into();
    run.decisions_json = serde_json::to_string(&next.decisions).unwrap_or_else(|_| "[]".into());
    let _ = crate::domain::insert_agent_run(conn, &run);
    Ok(next)
}

pub fn snapshot_text(state: &CaseState) -> String {
    fn lines(label: &str, items: &[String]) -> String {
        if items.is_empty() {
            format!("- {label}：无")
        } else {
            format!(
                "- {label}：\n{}",
                items
                    .iter()
                    .map(|s| format!("  · {s}"))
                    .collect::<Vec<_>>()
                    .join("\n")
            )
        }
    }
    let mut out = Vec::new();
    out.push(lines("已掌握事实", &state.facts));
    out.push(lines("争议焦点", &state.issues));
    if state.decisions.is_empty() {
        out.push("- 已有决策：无".into());
    } else {
        out.push(format!(
            "- 已有决策：\n{}",
            state
                .decisions
                .iter()
                .map(|d| format!("  · {}", d.text))
                .collect::<Vec<_>>()
                .join("\n")
        ));
    }
    if state.tasks.is_empty() {
        out.push("- 待办：无".into());
    } else {
        out.push(format!(
            "- 待办：\n{}",
            state
                .tasks
                .iter()
                .map(|t| format!(
                    "  · [{}] {}",
                    if t.status == "done" { "完成" } else { "未完成" },
                    t.title
                ))
                .collect::<Vec<_>>()
                .join("\n")
        ));
    }
    out.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::apply_schema;
    use crate::models::Case;
    use crate::insert_case;

    #[test]
    fn merge_appends_without_clobber() {
        let mut cur = CaseState::default();
        cur.issues.push("加班费是否支持".into());
        let patch = CaseStatePatch {
            add_issues: Some(vec!["竞业限制补偿是否支付".into(), "加班费是否支持".into()]),
            add_decisions: Some(vec!["暂不提交聊天记录".into()]),
            add_tasks: Some(vec!["调取银行流水".into()]),
            ..Default::default()
        };
        let next = merge_state(cur, &patch);
        assert_eq!(next.issues.len(), 2);
        assert_eq!(next.decisions.len(), 1);
        assert_eq!(next.tasks[0].status, "open");
    }

    #[test]
    fn merge_persists_roundtrip() {
        let conn = rusqlite::Connection::open_in_memory().unwrap();
        apply_schema(&conn).unwrap();
        let case = Case::new("案");
        insert_case(&conn, &case).unwrap();
        let patch = CaseStatePatch {
            add_facts: Some(vec!["  未签书面合同  ".into()]),
            ..Default::default()
        };
        let st = merge_into_case(&conn, &case.id, &patch).unwrap();
        assert_eq!(st.facts, vec!["未签书面合同".to_string()]);
        let again = merge_into_case(&conn, &case.id, &patch).unwrap();
        assert_eq!(again.facts.len(), 1);
    }

    #[test]
    fn replace_deletes_removed_facts() {
        let conn = rusqlite::Connection::open_in_memory().unwrap();
        apply_schema(&conn).unwrap();
        let case = Case::new("案");
        insert_case(&conn, &case).unwrap();
        let st = CaseState {
            facts: vec!["A".into(), "B".into()],
            ..Default::default()
        };
        write_state_json(&conn, &case.id, &st).unwrap();
        assert_eq!(
            crate::case_model::list_case_facts(&conn, &case.id)
                .unwrap()
                .len(),
            2
        );
        let st2 = CaseState {
            facts: vec!["B".into()],
            ..Default::default()
        };
        write_state_json(&conn, &case.id, &st2).unwrap();
        let facts = crate::case_model::list_case_facts(&conn, &case.id).unwrap();
        assert_eq!(facts.len(), 1);
        assert_eq!(facts[0].1, "B");
    }
}
