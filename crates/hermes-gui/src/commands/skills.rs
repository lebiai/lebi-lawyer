use serde::Serialize;
use tauri::State;

use hermes_skills::{SkillFrontmatter, SkillStore};

use crate::error::GuiError;
use crate::industry_skills;
use crate::marketing_skills;
use crate::state::AppState;

/// Skill list/detail payload for the lawyer UI.
///
/// Preinstalled (industry) skills: `editable=false`, `guide` filled, `body` empty.
/// User skills: `editable=true`, `body` filled, `guide` empty.
#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct SkillItem {
    pub name: String,
    pub description: String,
    pub triggers: Vec<String>,
    pub scope: String,
    /// `industry` | `user`
    pub origin: String,
    pub editable: bool,
    /// Model-facing body — only for user skills in the UI contract.
    pub body: String,
    /// User-facing intro + tutorial (GUIDE) — for industry skills.
    pub guide: String,
}

fn to_item(s: &hermes_skills::LoadedSkill) -> SkillItem {
    // Prefer frontmatter name; fall back to parent directory (install path).
    let name = {
        let fm = s.frontmatter.name.trim();
        if !fm.is_empty() {
            fm.to_string()
        } else {
            s.source
                .parent()
                .and_then(|p| p.file_name())
                .and_then(|n| n.to_str())
                .unwrap_or("")
                .to_string()
        }
    };

    if industry_skills::is_embedded(&name) {
        let guide = industry_skills::user_guide(&name)
            .map(|g| g.to_string())
            .filter(|g| !g.trim().is_empty())
            .or_else(|| {
                // Disk fallback (install_embedded writes GUIDE.md)
                let path = s.source.parent().map(|p| p.join("GUIDE.md"))?;
                std::fs::read_to_string(path).ok()
            })
            .unwrap_or_default();

        SkillItem {
            name,
            description: s.frontmatter.description.clone(),
            triggers: s.frontmatter.triggers.clone(),
            scope: format!("{:?}", s.scope),
            origin: "industry".into(),
            editable: false,
            body: String::new(),
            guide,
        }
    } else {
        // Optional GUIDE.md for user skills (e.g. marketing pack)
        let guide = s
            .source
            .parent()
            .map(|p| p.join("GUIDE.md"))
            .and_then(|path| std::fs::read_to_string(path).ok())
            .unwrap_or_default();
        SkillItem {
            name,
            description: s.frontmatter.description.clone(),
            triggers: s.frontmatter.triggers.clone(),
            scope: format!("{:?}", s.scope),
            origin: "user".into(),
            editable: true,
            body: s.body.clone(),
            guide,
        }
    }
}

fn parse_scope(scope: &str) -> hermes_skills::Scope {
    match scope {
        "Project" => hermes_skills::Scope::Project,
        _ => hermes_skills::Scope::User,
    }
}

fn reject_preinstalled(name: &str) -> Result<(), GuiError> {
    if industry_skills::is_embedded(name) {
        return Err(GuiError::Internal(
            "预装行业技能不可修改或删除。请新建「我的技能」进行自定义。".into(),
        ));
    }
    Ok(())
}

#[tauri::command]
pub fn list_skills(state: State<'_, AppState>) -> Result<Vec<SkillItem>, GuiError> {
    let skills = state
        .skill_store
        .list()
        .map_err(|e| GuiError::Internal(e.to_string()))?;
    Ok(skills.iter().map(to_item).collect())
}

#[tauri::command]
pub fn get_skill(state: State<'_, AppState>, name: String) -> Result<Option<SkillItem>, GuiError> {
    let skill = state
        .skill_store
        .get(&name)
        .map_err(|e| GuiError::Internal(e.to_string()))?;
    Ok(skill.as_ref().map(to_item))
}

#[tauri::command]
pub fn save_skill(
    state: State<'_, AppState>,
    name: String,
    description: String,
    triggers: Vec<String>,
    body: String,
    scope: String,
) -> Result<(), GuiError> {
    reject_preinstalled(&name)?;
    let fm = SkillFrontmatter {
        name,
        description,
        triggers,
        version: None,
        license: None,
        always_active: false,
        extra: Default::default(),
    };
    state
        .skill_store
        .put(parse_scope(&scope), fm, &body)
        .map_err(|e| GuiError::Internal(e.to_string()))?;
    Ok(())
}

#[tauri::command]
pub fn delete_skill(
    state: State<'_, AppState>,
    name: String,
    scope: String,
) -> Result<bool, GuiError> {
    reject_preinstalled(&name)?;
    state
        .skill_store
        .delete(parse_scope(&scope), &name)
        .map_err(|e| GuiError::Internal(e.to_string()))
}

/// Re-install embedded lawyer skills (content-diff overwrite) and return count written.
#[tauri::command]
pub async fn refresh_skills(state: State<'_, AppState>) -> Result<usize, GuiError> {
    let skills_root = hermes_core::data_path("skills");
    let n = industry_skills::install_embedded(&skills_root);
    if let Ok(list) = state.skill_store.list() {
        *state.skills.lock().await = list;
    }
    Ok(n)
}

/// Install 获客·营销技能包 into **user** skills (④). Does not touch legal preinstall list.
/// Returns number of files written/updated.
#[tauri::command]
pub async fn install_marketing_skills(state: State<'_, AppState>) -> Result<usize, GuiError> {
    let skills_root = hermes_core::data_path("skills");
    let n = marketing_skills::install_to_user_skills(&skills_root);
    // FsSkillStore::list rescans disk — refresh in-memory runtime skill list.
    if let Ok(list) = state.skill_store.list() {
        *state.skills.lock().await = list;
    }
    Ok(n)
}
