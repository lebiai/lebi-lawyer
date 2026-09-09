use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use tauri::State;
use toml_edit::{value, DocumentMut, Item, Table};

use hermes_llm::Config;

use crate::error::GuiError;
use crate::state::AppState;

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ConfigView {
    pub default_provider: String,
    pub model: String,
    pub max_tokens: u32,
    pub api_key_masked: String,
    pub base_url: String,
    pub reflect_min_turns: usize,
    pub reflect_auto_accept_memories: bool,
    pub context_model_limit: usize,
    pub permissions_allow: Vec<String>,
    pub permissions_deny: Vec<String>,
    pub workspace_root: String,
    pub ui_language: String,
    /// True when the active provider has no API key — show first-run wizard.
    pub needs_setup: bool,
}

fn mask_key(key: &str) -> String {
    if key.trim().is_empty() {
        "(未设置)".into()
    } else if key.len() <= 8 {
        "****".into()
    } else {
        format!("{}...{}", &key[..4], &key[key.len() - 4..])
    }
}

#[tauri::command]
pub fn get_config(state: State<'_, AppState>) -> Result<ConfigView, GuiError> {
    let cfg = state
        .config
        .read()
        .map_err(|e| GuiError::Config(format!("config lock: {e}")))?;
    let prov = cfg
        .active_provider()
        .map_err(|e| GuiError::Config(e.to_string()))?;
    Ok(ConfigView {
        default_provider: cfg.default_provider.clone(),
        model: prov.model.clone(),
        max_tokens: prov.max_tokens,
        api_key_masked: mask_key(&prov.api_key),
        base_url: prov.base_url.clone(),
        reflect_min_turns: cfg.reflect.min_turns,
        reflect_auto_accept_memories: cfg.reflect.auto_accept_memories,
        context_model_limit: cfg.context.model_limit,
        permissions_allow: cfg.permissions.allow.clone(),
        permissions_deny: cfg.permissions.deny.clone(),
        workspace_root: cfg.workspace.root.to_string_lossy().into_owned(),
        ui_language: cfg.ui.language.clone(),
        needs_setup: prov.api_key.trim().is_empty(),
    })
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfigUpdate {
    pub model: Option<String>,
    pub max_tokens: Option<u32>,
    pub base_url: Option<String>,
    /// `None` = keep existing. `Some("")` = delete. `Some(non-empty)` = replace.
    pub api_key: Option<String>,
    pub reflect_min_turns: Option<usize>,
    pub reflect_auto_accept_memories: Option<bool>,
    pub context_model_limit: Option<usize>,
    pub permissions_allow: Option<Vec<String>>,
    pub permissions_deny: Option<Vec<String>>,
    pub ui_language: Option<String>,
    pub default_provider: Option<String>,
}

#[tauri::command]
pub fn update_config(
    state: State<'_, AppState>,
    update: ConfigUpdate,
) -> Result<(), GuiError> {
    apply_config_update(&state, update)?;
    // Hot-reload so API key / model changes take effect without restart.
    state
        .reload_provider_from_disk()
        .map_err(|e| GuiError::Config(e.to_string()))?;
    Ok(())
}

/// First-run wizard: set API key (+ optional provider/model/base URL) and
/// reload the in-memory provider so chat works immediately.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetupRequest {
    pub api_key: String,
    pub default_provider: Option<String>,
    pub model: Option<String>,
    pub base_url: Option<String>,
    pub ui_language: Option<String>,
}

#[tauri::command]
pub fn complete_setup(
    state: State<'_, AppState>,
    setup: SetupRequest,
) -> Result<ConfigView, GuiError> {
    let key = setup.api_key.trim();
    if key.is_empty() {
        return Err(GuiError::Config("API Key 不能为空".into()));
    }

    // Lawyer default: DeepSeek only (Anthropic-compatible endpoint). Extra
    // providers stay in config for a later release, not in this wizard.
    apply_config_update(
        &state,
        ConfigUpdate {
            model: Some(
                setup
                    .model
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or_else(|| "deepseek-chat".into()),
            ),
            max_tokens: None,
            base_url: Some(
                setup
                    .base_url
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or_else(|| "https://api.deepseek.com/anthropic".into()),
            ),
            api_key: Some(key.to_string()),
            reflect_min_turns: None,
            reflect_auto_accept_memories: None,
            context_model_limit: None,
            permissions_allow: None,
            permissions_deny: None,
            ui_language: setup.ui_language.or_else(|| Some("zh-CN".into())),
            default_provider: Some("anthropic".into()),
        },
    )?;

    state
        .reload_provider_from_disk()
        .map_err(|e| GuiError::Config(e.to_string()))?;

    get_config(state)
}

#[tauri::command]
pub fn clear_api_key(state: State<'_, AppState>) -> Result<ConfigView, GuiError> {
    apply_config_update(
        &state,
        ConfigUpdate {
            model: None,
            max_tokens: None,
            base_url: None,
            api_key: Some(String::new()),
            reflect_min_turns: None,
            reflect_auto_accept_memories: None,
            context_model_limit: None,
            permissions_allow: None,
            permissions_deny: None,
            ui_language: None,
            default_provider: None,
        },
    )?;
    state
        .reload_provider_from_disk()
        .map_err(|e| GuiError::Config(e.to_string()))?;
    get_config(state)
}

fn apply_config_update(state: &AppState, update: ConfigUpdate) -> Result<(), GuiError> {
    let path = Config::default_path().map_err(|e| GuiError::Config(e.to_string()))?;
    let raw = std::fs::read_to_string(&path)
        .map_err(|e| GuiError::Config(format!("reading {}: {e}", path.display())))?;
    let mut doc: DocumentMut = raw
        .parse()
        .map_err(|e: toml_edit::TomlError| GuiError::Config(format!("parsing config.toml: {e}")))?;

    if let Some(provider_name) = update.default_provider.as_ref() {
        let name = provider_name.trim();
        if name != "anthropic" && name != "openai" {
            return Err(GuiError::Config(format!(
                "unsupported provider: {name}. Expected anthropic or openai"
            )));
        }
        doc["default_provider"] = value(name);
    }

    let active = {
        let cfg = state
            .config
            .read()
            .map_err(|e| GuiError::Config(format!("config lock: {e}")))?;
        update
            .default_provider
            .as_ref()
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|| cfg.default_provider.clone())
    };

    {
        let provider_table = ensure_table(doc.as_table_mut(), "providers");
        let provider_entry = ensure_table(provider_table, &active);

        if let Some(model) = update.model {
            provider_entry["model"] = value(model);
        }
        if let Some(max_tokens) = update.max_tokens {
            provider_entry["max_tokens"] = value(max_tokens as i64);
        }
        if let Some(base_url) = update.base_url {
            if !base_url.trim().is_empty() {
                provider_entry["base_url"] = value(base_url);
            }
        }
        if let Some(api_key) = update.api_key {
            // Empty string = delete. Non-empty = replace.
            provider_entry["api_key"] = value(api_key.trim());
        }
    }

    if let Some(min_turns) = update.reflect_min_turns {
        let reflect = ensure_table(doc.as_table_mut(), "reflect");
        reflect["min_turns"] = value(min_turns as i64);
    }
    if let Some(auto) = update.reflect_auto_accept_memories {
        let reflect = ensure_table(doc.as_table_mut(), "reflect");
        reflect["auto_accept_memories"] = value(auto);
    }
    if let Some(limit) = update.context_model_limit {
        let context = ensure_table(doc.as_table_mut(), "context");
        context["model_limit"] = value(limit as i64);
    }
    if let Some(allow) = update.permissions_allow {
        let perms = ensure_table(doc.as_table_mut(), "permissions");
        perms["allow"] = value(toml_edit::Array::from_iter(allow));
    }
    if let Some(deny) = update.permissions_deny {
        let perms = ensure_table(doc.as_table_mut(), "permissions");
        perms["deny"] = value(toml_edit::Array::from_iter(deny));
    }
    if let Some(language) = update.ui_language {
        let lang = language.trim();
        if lang != "en-US" && lang != "zh-CN" {
            return Err(GuiError::Config(format!(
                "unsupported UI language: {lang}. Expected en-US or zh-CN"
            )));
        }
        let ui = ensure_table(doc.as_table_mut(), "ui");
        ui["language"] = value(lang);
    }

    write_atomically_600(&path, doc.to_string().as_bytes())
}

fn ensure_table<'a>(parent: &'a mut Table, key: &str) -> &'a mut Table {
    if !parent.contains_key(key) {
        parent.insert(key, Item::Table(Table::new()));
    }
    parent[key].as_table_mut().expect("ensured table")
}

fn write_atomically_600(path: &PathBuf, bytes: &[u8]) -> Result<(), GuiError> {
    let dir = path.parent().ok_or_else(|| {
        GuiError::Config(format!("config path has no parent: {}", path.display()))
    })?;
    let tmp = dir.join(format!(
        ".{}.tmp",
        path.file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "config.toml".into())
    ));
    std::fs::write(&tmp, bytes)
        .map_err(|e| GuiError::Config(format!("writing temp file: {e}")))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600))
            .map_err(|e| GuiError::Config(format!("chmod 600: {e}")))?;
    }
    std::fs::rename(&tmp, path)
        .map_err(|e| GuiError::Config(format!("rename into place: {e}")))?;
    Ok(())
}
