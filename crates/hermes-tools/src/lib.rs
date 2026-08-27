//! Built-in tools for the self-evolving agent.
//!
//! These run in-process (no MCP subprocess), are always available, and
//! enforce workspace-root boundaries for all file operations.

pub mod bash;
pub mod edit;
pub mod git;
pub mod glob;
pub mod grep;
pub mod http_defaults;
pub mod memory;
pub mod palace;
pub mod read;
pub mod safety;
pub mod skill;
pub mod skill_propose;
pub mod subagent;
pub mod think;
pub mod todo;
pub mod web;
pub mod web_cache;
pub mod web_fetch;
pub mod web_search;
pub mod write;
pub mod convert;
pub mod knowledge;
pub mod statute;
pub mod doc_find;
pub mod doc_list;
pub mod file_list;
pub mod file_ops;
pub mod file_preview;
pub mod file_search;
pub mod file_tree;
pub mod template_create;
pub mod template_delete;
pub mod template_get;
pub mod template_list;
pub mod template_render;
pub mod user_file_template;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use hermes_core::{Error, Result, ToolCallOutcome, ToolHost, ToolSpec};
use hermes_law_corpus::LawCorpus;
use hermes_memory::MemoryStore;
use hermes_skills::SkillStore;
use hermes_templates::TemplateStore;

pub use skill_propose::{ProposeContext, SessionMessages, SkillProposeQueue};
pub use subagent::SubagentContext;
pub use web::{SearchBackend, WebToolsContext};

const BASIC_TOOLS: &[&str] = &["read", "write", "edit", "bash", "glob", "grep", "git"];

pub struct BuiltinToolHost {
    workspace: PathBuf,
    memory_store: Option<Arc<dyn MemoryStore>>,
    skill_store: Option<Arc<dyn SkillStore>>,
    template_store: Option<Arc<dyn TemplateStore>>,
    knowledge_db: Option<Arc<Mutex<rusqlite::Connection>>>,
    /// Preinstalled national law corpus (法规库). Read-only; separate from knowledge_db.
    law_corpus: Option<Arc<LawCorpus>>,
    propose_ctx: Option<Arc<ProposeContext>>,
    subagent_ctx: Option<Arc<SubagentContext>>,
    web_ctx: Option<Arc<WebToolsContext>>,
    /// Per-session todo list (Claude Code-style single-write). Owned here so
    /// todos don't leak across sessions the way a process global would.
    todos: todo::TodoStore,
}

impl BuiltinToolHost {
    pub fn new(workspace: PathBuf) -> Self {
        Self {
            workspace,
            knowledge_db: None,
            law_corpus: None,
            memory_store: None,
            skill_store: None,
            template_store: None,
            propose_ctx: None,
            subagent_ctx: None,
            web_ctx: None,
            todos: todo::TodoStore::default(),
        }
    }

    pub fn with_knowledge_db(mut self, db: Arc<Mutex<rusqlite::Connection>>) -> Self {
        self.knowledge_db = Some(db);
        self
    }

    pub fn with_law_corpus(mut self, corpus: Arc<LawCorpus>) -> Self {
        self.law_corpus = Some(corpus);
        self
    }

    pub fn with_memory_store(mut self, store: Arc<dyn MemoryStore>) -> Self {
        self.memory_store = Some(store);
        self
    }

    pub fn with_skill_store(mut self, store: Arc<dyn SkillStore>) -> Self {
        self.skill_store = Some(store);
        self
    }

    pub fn with_propose_ctx(mut self, ctx: Arc<ProposeContext>) -> Self {
        self.propose_ctx = Some(ctx);
        self
    }

    pub fn with_subagent_ctx(mut self, ctx: Arc<SubagentContext>) -> Self {
        self.subagent_ctx = Some(ctx);
        self
    }

    pub fn with_web_ctx(mut self, ctx: Arc<WebToolsContext>) -> Self {
        self.web_ctx = Some(ctx);
        self
    }

    pub fn with_template_store(mut self, store: Arc<dyn TemplateStore>) -> Self {
        self.template_store = Some(store);
        self
    }

    pub fn handles(&self, name: &str) -> bool {
        BASIC_TOOLS.contains(&name)
            || todo::handles(name)
            || file_ops::handles(name)
            || matches!(
                name,
                "think"
                    | "web_fetch"
                    | "web_search"
                    | "memory_search"
                    | "memory_save"
                    | "memory_delete"
                    | "palace_zones"
                    | "palace_read_zone"
                    | "palace_recall"
                    | "skill_list"
                    | "skill_read"
                    | "skill_read_file"
                    | "skill_create"
                    | "skill_install"
                    | "skill_delete"
                    | "propose_skill"
                    | "subagent"
                    | "convert"
                    | "doc_find"
                    | "doc_list"
                    | "knowledge_search"
                    | "knowledge_save"
                    | "knowledge_relate"
                    | "statute_search"
                    | "statute_get"
                    | "file_list"
                    | "file_tree"
                    | "file_search"
                    | "file_preview"
                    | "template_list"
                    | "template_get"
                    | "template_create"
                    | "template_render"
                    | "template_delete"
                    | "file_template_list"
                    | "file_template_get"
                    | "file_template_import"
                    | "file_template_render"
            )
            || user_file_template::handles(name)
    }
}

#[async_trait]
impl ToolHost for BuiltinToolHost {
    async fn list_tools(&self) -> Result<Vec<ToolSpec>> {
        let mut tools = vec![
            read::spec(),
            write::spec(),
            edit::spec(),
            bash::spec(),
            glob::spec(),
            grep::spec(),
            git::spec(),
            web_fetch::spec(),
            web_search::spec(),
            think::spec(),
        ];
        tools.extend(todo::specs());
        tools.push(file_list::spec());
        tools.push(file_tree::spec());
        tools.push(file_search::spec());
        tools.push(file_preview::spec());
        tools.extend(file_ops::specs());
        if self.template_store.is_some() {
            tools.push(template_list::spec());
            tools.push(template_get::spec());
            tools.push(template_create::spec());
            tools.push(template_render::spec());
            tools.push(template_delete::spec());
        }
        // User Word/Excel 模板库 — always available (local store, not MD templates)
        tools.push(user_file_template::list_spec());
        tools.push(user_file_template::get_spec());
        tools.push(user_file_template::import_spec());
        tools.push(user_file_template::render_spec());
        if self.memory_store.is_some() {
            tools.push(memory::spec());
            tools.push(memory::save_spec());
            tools.push(memory::delete_spec());
            tools.push(palace::zones_spec());
            tools.push(palace::read_zone_spec());
            tools.push(palace::recall_spec());
        }
        if self.skill_store.is_some() {
            tools.push(skill::list_spec());
            tools.push(skill::read_spec());
            tools.push(skill::read_file_spec());
            tools.push(skill::create_spec());
            tools.push(skill::install_spec());
            tools.push(skill::delete_spec());
        }
        if self.propose_ctx.is_some() {
            tools.push(skill_propose::spec());
        }
        if self.subagent_ctx.is_some() {
            tools.push(subagent::spec());
        }
        tools.push(convert::spec());
        tools.push(doc_list::spec());
        tools.push(doc_find::spec());
        if self.knowledge_db.is_some() {
            tools.push(knowledge::search_spec());
            tools.push(knowledge::save_spec());
            tools.push(knowledge::relate_spec());
        }
        if self.law_corpus.is_some() {
            tools.push(statute::search_spec());
            tools.push(statute::get_spec());
        }
        Ok(tools)
    }

    async fn call(&self, name: &str, args: serde_json::Value) -> Result<ToolCallOutcome> {
        match name {
            "read" => read::run(&self.workspace, args).await,
            "write" => write::run(&self.workspace, args).await,
            "edit" => edit::run(&self.workspace, args).await,
            "bash" => bash::run(&self.workspace, args).await,
            "glob" => glob::run(&self.workspace, args).await,
            "grep" => grep::run(&self.workspace, args).await,
            "git" => git::run(&self.workspace, args).await,
            "web_fetch" => web_fetch::run(&self.workspace, args, self.web_ctx.as_deref()).await,
            "web_search" => web_search::run(&self.workspace, args, self.web_ctx.as_deref()).await,
            "think" => think::run(args).await,
            "memory_search" => {
                let store = self.memory_store.as_ref().ok_or_else(|| {
                    Error::ToolHost("memory_search: no memory store configured".into())
                })?;
                memory::run(store.as_ref(), args).await
            }
            "memory_save" => {
                let store = self.memory_store.as_ref().ok_or_else(|| {
                    Error::ToolHost("memory_save: no memory store configured".into())
                })?;
                memory::save_run(store.as_ref(), args).await
            }
            "memory_delete" => {
                let store = self.memory_store.as_ref().ok_or_else(|| {
                    Error::ToolHost("memory_delete: no memory store configured".into())
                })?;
                memory::delete_run(store.as_ref(), args).await
            }
            "palace_zones" => {
                let store = self.memory_store.as_ref().ok_or_else(|| {
                    Error::ToolHost("palace_zones: no memory store configured".into())
                })?;
                palace::zones_run(store.as_ref()).await
            }
            "palace_read_zone" => {
                let store = self.memory_store.as_ref().ok_or_else(|| {
                    Error::ToolHost("palace_read_zone: no memory store configured".into())
                })?;
                palace::read_zone_run(store.as_ref(), args).await
            }
            "palace_recall" => {
                let store = self.memory_store.as_ref().ok_or_else(|| {
                    Error::ToolHost("palace_recall: no memory store configured".into())
                })?;
                palace::recall_run(store.as_ref(), args).await
            }
            "skill_list" => {
                let store = self.skill_store.as_ref().ok_or_else(|| {
                    Error::ToolHost("skill_list: no skill store configured".into())
                })?;
                skill::list_run(store.as_ref()).await
            }
            "skill_read" => {
                let store = self.skill_store.as_ref().ok_or_else(|| {
                    Error::ToolHost("skill_read: no skill store configured".into())
                })?;
                skill::read_run(store.as_ref(), args).await
            }
            "skill_read_file" => {
                let store = self.skill_store.as_ref().ok_or_else(|| {
                    Error::ToolHost("skill_read_file: no skill store configured".into())
                })?;
                skill::read_file_run(store.as_ref(), args).await
            }
            "skill_create" => {
                let store = self.skill_store.as_ref().ok_or_else(|| {
                    Error::ToolHost("skill_create: no skill store configured".into())
                })?;
                skill::create_run(store.as_ref(), args).await
            }
            "skill_install" => {
                let store = self.skill_store.as_ref().ok_or_else(|| {
                    Error::ToolHost("skill_install: no skill store configured".into())
                })?;
                skill::install_run(store.clone(), args).await
            }
            "skill_delete" => {
                let store = self.skill_store.as_ref().ok_or_else(|| {
                    Error::ToolHost("skill_delete: no skill store configured".into())
                })?;
                skill::delete_run(store.clone(), args).await
            }
            "propose_skill" => {
                let ctx = self.propose_ctx.as_ref().ok_or_else(|| {
                    Error::ToolHost("propose_skill: not wired up (provider/session missing)".into())
                })?;
                skill_propose::run(ctx, args).await
            }
            "subagent" => {
                let ctx = self.subagent_ctx.as_ref().ok_or_else(|| {
                    Error::ToolHost("subagent: not wired up (provider/turn config missing)".into())
                })?;
                subagent::run(ctx, args).await
            }
            n if todo::handles(n) => todo::run(&self.todos, &self.workspace, n, args).await,
            n if file_ops::handles(n) => file_ops::run(&self.workspace, n, args).await,
            "file_list" => file_list::run(&self.workspace, args).await,
            "file_tree" => file_tree::run(&self.workspace, args).await,
            "file_search" => file_search::run(&self.workspace, args).await,
            "file_preview" => file_preview::run(&self.workspace, args).await,
            "template_list" => {
                let store = self.template_store.as_ref().ok_or_else(|| {
                    Error::ToolHost("template_list: no template store configured".into())
                })?;
                template_list::run(store, args).await
            }
            "template_get" => {
                let store = self.template_store.as_ref().ok_or_else(|| {
                    Error::ToolHost("template_get: no template store configured".into())
                })?;
                template_get::run(store, args).await
            }
            "template_create" => {
                let store = self.template_store.as_ref().ok_or_else(|| {
                    Error::ToolHost("template_create: no template store configured".into())
                })?;
                template_create::run(store, args).await
            }
            "template_render" => {
                let store = self.template_store.as_ref().ok_or_else(|| {
                    Error::ToolHost("template_render: no template store configured".into())
                })?;
                template_render::run(store, args).await
            }
            "template_delete" => {
                let store = self.template_store.as_ref().ok_or_else(|| {
                    Error::ToolHost("template_delete: no template store configured".into())
                })?;
                template_delete::run(store, args).await
            }
            n if user_file_template::handles(n) => {
                let store = user_file_template::FileTemplateStore::standard()?;
                user_file_template::run(&self.workspace, &store, n, args).await
            }
            "knowledge_search" => {
                let db = self.knowledge_db.as_ref().ok_or_else(|| {
                    Error::ToolHost("knowledge_search: no knowledge db configured".into())
                })?;
                knowledge::search_run(db, args).await
            }
            "knowledge_save" => {
                let db = self.knowledge_db.as_ref().ok_or_else(|| {
                    Error::ToolHost("knowledge_save: no knowledge db configured".into())
                })?;
                knowledge::save_run(db, args).await
            }
            "knowledge_relate" => {
                let db = self.knowledge_db.as_ref().ok_or_else(|| {
                    Error::ToolHost("knowledge_relate: no knowledge db configured".into())
                })?;
                knowledge::relate_run(db, args).await
            }
            "statute_search" => {
                let corpus = self.law_corpus.as_ref().ok_or_else(|| {
                    Error::ToolHost("statute_search: 法规库未加载".into())
                })?;
                statute::search_run(corpus, args).await
            }
            "statute_get" => {
                let corpus = self.law_corpus.as_ref().ok_or_else(|| {
                    Error::ToolHost("statute_get: 法规库未加载".into())
                })?;
                statute::get_run(corpus, args).await
            }
            "convert" => convert::run(&self.workspace, args).await,
            "doc_list" => doc_list::run(&self.workspace, args).await,
            "doc_find" => doc_find::run(&self.workspace, args).await,
            _ => Err(Error::ToolHost(format!("unknown built-in tool: {name}"))),
        }
    }
}

/// Composite host: built-in tools first, then MCP tools.
pub struct CompositeToolHost {
    pub builtin: BuiltinToolHost,
    pub mcp: Option<Box<dyn ToolHost>>,
}

#[async_trait]
impl ToolHost for CompositeToolHost {
    async fn list_tools(&self) -> Result<Vec<ToolSpec>> {
        let mut tools = self.builtin.list_tools().await?;
        if let Some(mcp) = &self.mcp {
            tools.extend(mcp.list_tools().await?);
        }
        Ok(tools)
    }

    async fn call(&self, name: &str, args: serde_json::Value) -> Result<ToolCallOutcome> {
        if self.builtin.handles(name) {
            return self.builtin.call(name, args).await;
        }
        if name.contains("__") {
            if let Some(mcp) = &self.mcp {
                return mcp.call(name, args).await;
            }
        }
        Err(Error::ToolHost(format!(
            "unknown tool: {name}. Use one of the tools listed in your tool definitions."
        )))
    }
}
