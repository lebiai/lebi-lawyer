use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};

use anyhow::{Context, Result};
use hermes_core::{LlmProvider, Session, SessionMeta, ToolHost, ToolSpec};
use hermes_llm::Config;
use hermes_mcp::{McpConfig, McpToolHost, ServerSpec};
use hermes_memory::{FsMemoryStore, LoadedMemory, MemoryStore};
use hermes_reflect::SkillCandidate;
use hermes_skills::{FsSkillStore, LoadedSkill, SkillStore};
use hermes_templates::TemplateStore;
use hermes_store::SessionWriter;
use hermes_tools::{BuiltinToolHost, CompositeToolHost, ProposeContext, SearchBackend, WebToolsContext};
use tokio::sync::Mutex;

use crate::industry_skills;

pub type Sessions = Arc<Mutex<HashMap<String, ActiveSession>>>;
pub type CancelTokens = Arc<Mutex<HashMap<String, tokio::sync::oneshot::Sender<()>>>>;
pub type ConfirmTokens =
    Arc<Mutex<HashMap<String, tokio::sync::oneshot::Sender<hermes_turn::ConfirmAction>>>>;
/// Session-scoped allowlist populated when the user clicks "Always Allow" on
/// a tool confirmation. Lives only for the lifetime of the GUI process; to
/// persist allow rules, the user edits `config.toml` directly.
pub type AlwaysAllowedTools = Arc<Mutex<HashSet<String>>>;
pub type ProposeMessages = Arc<RwLock<Vec<hermes_core::Message>>>;
pub type ProposeQueue = Arc<std::sync::Mutex<Vec<SkillCandidate>>>;

/// Shared LLM provider that can be hot-swapped after first-run setup.
pub type SharedProvider = Arc<RwLock<Arc<dyn LlmProvider>>>;

#[allow(dead_code)]
pub struct AppState {
    pub provider: SharedProvider,
    pub host: Arc<dyn ToolHost>,
    pub config: RwLock<Config>,
    pub skill_store: Arc<FsSkillStore>,
    pub knowledge_db: Arc<std::sync::Mutex<rusqlite::Connection>>,
    /// Work/Case/Material domain (lawyer first-class objects).
    pub work_db: Arc<std::sync::Mutex<rusqlite::Connection>>,
    /// Preinstalled 法规库 (optional if corpus file missing).
    pub law_corpus: Option<Arc<hermes_law_corpus::LawCorpus>>,
    pub template_store: Arc<dyn TemplateStore>,
    pub memory_store: Arc<FsMemoryStore>,
    pub sessions: Sessions,
    pub cancel_tokens: CancelTokens,
    pub confirm_tokens: ConfirmTokens,
    pub always_allowed_tools: AlwaysAllowedTools,
    pub tools: Mutex<Vec<ToolSpec>>,
    pub skills: Mutex<Vec<LoadedSkill>>,
    pub pinned_memories: Mutex<Vec<LoadedMemory>>,
    pub active_memories: Mutex<Vec<LoadedMemory>>,
    pub propose_messages: ProposeMessages,
    pub propose_queue: ProposeQueue,
    /// Same Arc as wired into tools — used to hot-swap after setup.
    pub propose_ctx: Arc<ProposeContext>,
    pub web_ctx: Arc<WebToolsContext>,
    /// Session id for the in-flight turn (case_update_state).
    pub turn_session: Arc<std::sync::Mutex<Option<String>>>,
}

#[allow(dead_code)]
pub struct ActiveSession {
    pub session: Session,
    pub writer: SessionWriter,
    pub path: PathBuf,
}

impl AppState {
    /// `corpus_extras`: additional source paths for 法规库 (e.g. Tauri `$RESOURCE/law-corpus.sqlite`).
    pub async fn init_with_corpus_extras(corpus_extras: &[PathBuf]) -> Result<Self> {
        // Must run before load_default_or_create — config lives under data_root.
        hermes_core::maybe_migrate_from_legacy();
        let _ = hermes_core::ensure_data_root();

        let config = Config::load_default_or_create().context("loading config.toml")?;

        let provider_inner = config
            .build_active_provider()
            .context("building provider")?;
        let provider: SharedProvider = Arc::new(RwLock::new(provider_inner));

        let base = hermes_core::data_root();
        // Single source of truth: same path tools and uploads use.
        let workspace_root = config.workspace.root.clone();
        std::fs::create_dir_all(&workspace_root).with_context(|| {
            format!("creating workspace at {}", workspace_root.display())
        })?;
        // Lawyer material shortcuts (legacy uploads + 卷宗 + Material originals)
        for sub in ["uploads", "documents", "materials"] {
            let p = workspace_root.join(sub);
            std::fs::create_dir_all(&p).with_context(|| {
                format!("creating material dir at {}", p.display())
            })?;
        }

        let propose_messages: ProposeMessages = Arc::new(RwLock::new(Vec::new()));
        let propose_queue: ProposeQueue = Arc::new(std::sync::Mutex::new(Vec::new()));
        let propose_ctx = Arc::new(ProposeContext {
            provider: provider.clone(),
            messages: propose_messages.clone(),
            queue: propose_queue.clone(),
        });

        let skills_root = base.join("skills");
        let skill_store: Arc<FsSkillStore> = Arc::new(FsSkillStore::new(skills_root.clone(), None));

        // 编译期嵌入的律师技能 → 安装/升级到用户技能目录（打包后无需源码树）
        let n = industry_skills::install_embedded(&skills_root);
        if n > 0 {
            tracing::info!("installed/updated {n} lawyer skills from embedded pack");
        }

        // Initialize knowledge database
        let knowledge_path = base.join("knowledge.db");
        let knowledge_conn = hermes_knowledge::db::init_db(&knowledge_path)
            .context("failed to initialize knowledge database")?;
        let knowledge_db = Arc::new(std::sync::Mutex::new(knowledge_conn));

        let work_path = hermes_work::resolve_domain_db_path(&base);
        let work_conn = hermes_work::init_db(&work_path)
            .context("failed to initialize work database")?;
        {
            let sessions_dir = hermes_core::data_path("sessions");
            match hermes_work::migrate_sessions(&work_conn, &sessions_dir) {
                Ok(n) if n > 0 => tracing::info!(count = n, "migrated sessions into works"),
                Ok(_) => {}
                Err(e) => tracing::warn!(error = %e, "work session migrate failed"),
            }
            match hermes_work::migrate_uploads(&work_conn, &workspace_root) {
                Ok(n) if n > 0 => tracing::info!(count = n, "migrated uploads into materials"),
                Ok(_) => {}
                Err(e) => tracing::warn!(error = %e, "upload material migrate failed"),
            }
            let ident = hermes_knowledge::identity::load_identity();
            let areas = serde_json::to_string(&ident.practice_areas).unwrap_or_else(|_| "[]".into());
            let courts = serde_json::to_string(&ident.preferred_courts).unwrap_or_else(|_| "[]".into());
            if let Err(e) = hermes_work::import_identity_yaml(
                &work_conn,
                &ident.name,
                &ident.role,
                &areas,
                &courts,
                &ident.preferences.output_style,
                ident.preferences.detail_level,
            ) {
                tracing::warn!(error = %e, "import identity.yaml into Person");
            }
        }
        let work_db = Arc::new(std::sync::Mutex::new(work_conn));

        // Deploy + open read-only 法规库 (national corpus; separate from knowledge.db).
        // Sources: env / Tauri Resources (corpus_extras) / monorepo build path / exe-relative.
        let law_corpus = match hermes_law_corpus::ensure_deployed_with_extra(&base, corpus_extras) {
            Ok(path) => match hermes_law_corpus::LawCorpus::open(&path) {
                Ok(c) => {
                    match c.meta() {
                        Ok(m) => tracing::info!(
                            version = %m.pack_version,
                            laws = m.law_count,
                            articles = m.article_count,
                            path = %path.display(),
                            "law corpus ready"
                        ),
                        Err(e) => tracing::warn!("law corpus meta: {e}"),
                    }
                    Some(Arc::new(c)) // required: init fails if this path is not taken
                }
                Err(e) => {
                    return Err(e).context(
                        "法规库无法打开。请重新安装本应用；安装包必须包含法规库。",
                    );
                }
            },
            Err(e) => {
                return Err(e).context(
                    "法规库未找到。请重新安装「乐彼AI-超级律师」（安装包内含法规库），不要只拷贝单个可执行文件。",
                );
            }
        };

        let memory_store: Arc<FsMemoryStore> = Arc::new(FsMemoryStore::new(base.join("memories"), None));
        let template_store: Arc<dyn TemplateStore> = {
            let store = hermes_templates::FsTemplateStore::new(base.join("templates"), None);
            store.init_defaults().unwrap_or_else(|e| {
                tracing::warn!("template init: {e}");
            });
            let n = crate::industry_templates::ensure_law_templates(&store);
            if n > 0 {
                tracing::info!("installed {n} lawyer writing templates");
            }
            Arc::new(store)
        };

        let web_ctx = Arc::new(WebToolsContext {
            extract_provider: provider.clone(),
            extract_model: config.web.extract_model.clone(),
            extract_max_tokens: 2048,
            search_backend: SearchBackend::parse(&config.web.search_backend),
            tavily_api_key: config.web.tavily_api_key.clone(),
            brave_api_key: config.web.brave_api_key.clone(),
            cache_ttl_secs: config.web.cache_ttl_secs,
        });

        let inner = load_tool_host(
            &workspace_root,
            Some(knowledge_db.clone()),
            law_corpus.clone(),
            Some(skill_store.clone() as Arc<dyn SkillStore>),
            Some(template_store.clone() as Arc<dyn TemplateStore>),
            Some(memory_store.clone() as Arc<dyn MemoryStore>),
            Some(propose_ctx.clone()),
            Some(web_ctx.clone()),
        )
        .await?;
        let turn_session = Arc::new(std::sync::Mutex::new(None));
        let host: Arc<dyn ToolHost> = Arc::new(crate::work_tools::CaseStateHost {
            inner,
            work_db: work_db.clone(),
            session_id: turn_session.clone(),
        });
        let tools = host.list_tools().await.unwrap_or_default();

        let skills = skill_store.list().unwrap_or_default();
        let all_memories = memory_store.list_active().unwrap_or_default();
        let pinned: Vec<LoadedMemory> = all_memories
            .iter()
            .filter(|m| m.frontmatter.pinned)
            .cloned()
            .collect();

        Ok(Self {
            provider,
            host,
            config: RwLock::new(config),
            skill_store,
            knowledge_db,
            work_db,
            law_corpus,
            template_store,
            memory_store,
            sessions: Arc::new(Mutex::new(HashMap::new())),
            cancel_tokens: Arc::new(Mutex::new(HashMap::new())),
            confirm_tokens: Arc::new(Mutex::new(HashMap::new())),
            always_allowed_tools: Arc::new(Mutex::new(HashSet::new())),
            tools: Mutex::new(tools),
            skills: Mutex::new(skills),
            pinned_memories: Mutex::new(pinned),
            active_memories: Mutex::new(all_memories),
            propose_messages,
            propose_queue,
            propose_ctx,
            web_ctx,
            turn_session,
        })
    }

    pub fn model(&self) -> String {
        self.config
            .read()
            .ok()
            .and_then(|c| c.active_provider().ok().map(|p| p.model.clone()))
            .unwrap_or_else(|| "claude-sonnet-4-20250514".into())
    }

    pub fn max_tokens(&self) -> u32 {
        self.config
            .read()
            .ok()
            .and_then(|c| c.active_provider().ok().map(|p| p.max_tokens))
            .unwrap_or(16_384)
    }

    pub fn workspace_root(&self) -> String {
        self.config
            .read()
            .map(|c| c.workspace.root.to_string_lossy().into_owned())
            .unwrap_or_else(|_| {
                dirs::home_dir()
                    .map(|h| {
                        hermes_core::data_root()
                            .join("workspace")
                            .to_string_lossy()
                            .into_owned()
                    })
                    .unwrap_or_default()
            })
    }

    /// Whether the active provider has a non-empty API key (first-run gate).
    pub fn needs_setup(&self) -> bool {
        self.config
            .read()
            .ok()
            .and_then(|c| c.active_provider().ok().map(|p| p.api_key.trim().is_empty()))
            .unwrap_or(true)
    }

    /// Reload config from disk, rebuild provider, and hot-swap into all Arc slots.
    pub fn reload_provider_from_disk(&self) -> Result<()> {
        let path = Config::default_path()?;
        let new_cfg = Config::load_from(&path)?;
        let new_provider = new_cfg.build_active_provider()?;

        {
            let mut guard = self
                .provider
                .write()
                .map_err(|e| anyhow::anyhow!("provider lock: {e}"))?;
            *guard = new_provider.clone();
        }
        // propose_ctx.provider and web_ctx.extract_provider are the same SharedProvider Arc
        // when wired from init — but web_ctx uses the same clone. Both point to same RwLock.
        // propose_ctx.provider IS self.provider (cloned Arc), web_ctx.extract_provider IS too.
        // So writing self.provider is enough for all three.

        {
            let mut guard = self
                .config
                .write()
                .map_err(|e| anyhow::anyhow!("config lock: {e}"))?;
            *guard = new_cfg;
        }
        Ok(())
    }
}

async fn load_tool_host(
    workspace_root: &Path,
    knowledge_db: Option<Arc<std::sync::Mutex<rusqlite::Connection>>>,
    law_corpus: Option<Arc<hermes_law_corpus::LawCorpus>>,
    skill_store: Option<Arc<dyn SkillStore>>,
    template_store: Option<Arc<dyn TemplateStore>>,
    memory_store: Option<Arc<dyn MemoryStore>>,
    propose_ctx: Option<Arc<ProposeContext>>,
    web_ctx: Option<Arc<WebToolsContext>>,
) -> Result<Arc<dyn ToolHost>> {
    let mut builtin = BuiltinToolHost::new(workspace_root.to_path_buf());
    if let Some(db) = knowledge_db {
        builtin = builtin.with_knowledge_db(db);
    }
    if let Some(corpus) = law_corpus {
        builtin = builtin.with_law_corpus(corpus);
    }
    if let Some(store) = skill_store {
        builtin = builtin.with_skill_store(store);
    }
    if let Some(store) = memory_store {
        builtin = builtin.with_memory_store(store);
    }
    if let Some(ctx) = propose_ctx {
        builtin = builtin.with_propose_ctx(ctx);
    }
    if let Some(ctx) = web_ctx {
        builtin = builtin.with_web_ctx(ctx);
    }
    if let Some(store) = template_store {
        builtin = builtin.with_template_store(store);
    }

    let mut cfg = McpConfig::load_default().unwrap_or_else(|_| McpConfig {
        servers: Default::default(),
    });
    rewrite_filesystem_servers(&mut cfg, workspace_root);

    let mcp: Option<Box<dyn ToolHost>> = if cfg.servers.is_empty() {
        None
    } else {
        match McpToolHost::connect_all(&cfg).await {
            Ok(h) => Some(Box::new(h)),
            Err(e) => {
                tracing::warn!("MCP connect failed: {e}");
                None
            }
        }
    };

    Ok(Arc::new(CompositeToolHost { builtin, mcp }))
}

fn rewrite_filesystem_servers(cfg: &mut McpConfig, workspace_root: &Path) {
    for spec in cfg.servers.values_mut() {
        if let ServerSpec::Stdio { args, .. } = spec {
            let is_fs_server = args
                .iter()
                .any(|a| a.contains("@modelcontextprotocol/server-filesystem"));
            if !is_fs_server {
                continue;
            }
            let pkg_idx = args
                .iter()
                .position(|a| a.contains("@modelcontextprotocol/server-filesystem"));
            if let Some(idx) = pkg_idx {
                args.truncate(idx + 1);
                args.push(workspace_root.to_string_lossy().into_owned());
            }
        }
    }
}

pub fn session_path_for(meta: &SessionMeta) -> Result<PathBuf> {
    let stamp = meta.created_at.format("%Y-%m-%dT%H-%M-%S");
    let short_id = &meta.id[..8.min(meta.id.len())];
    Ok(hermes_core::data_path("sessions")
        .join(format!("{stamp}-{short_id}.jsonl")))
}
