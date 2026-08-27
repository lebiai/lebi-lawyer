//! hermes-core: agent loop, traits, and events.
//!
//! This crate defines the project's central abstractions. Everything else
//! (LLM providers, MCP transports, stores, UIs) implements or consumes the
//! traits declared here. It must not depend on any UI or transport-specific
//! library.

pub mod banner;
pub mod compaction;
pub mod error;
pub mod license;
pub mod message;
pub mod paths;
pub mod provider;
pub mod session;
pub mod style;
pub mod tool_host;
pub mod user_display;

pub use error::{Error, Result};
pub use license::{
    apply_token, can_use_main, dev_has_license_backup, dev_restore_license_backup,
    dev_simulate_expired, dev_tools_enabled, load_status, mark_nudge_seen, LicenseError,
    LicensePhase, LicenseStatus, LicenseUrgency, PRODUCT_ID, TRIAL_DAYS, WECHAT_CONTACT,
};
pub use message::{ContentBlock, ImageSource, Message, Role};
pub use paths::{
    data_path, data_root, ensure_data_root, maybe_migrate_from_legacy, project_data_dirname,
    DEFAULT_DATA_DIRNAME, ENV_DATA_DIR, PREVIOUS_DATA_DIRNAME, PRODUCT_NAME_EN, PRODUCT_NAME_ZH,
};
pub use provider::{
    Capabilities, CompletionRequest, CompletionResponse, LlmProvider, StopReason, StreamEvent,
    ToolSpec, Usage,
};
pub use session::{Session, SessionEvent, SessionMeta};
pub use user_display::{
    extract_upload_names, strip_embedded_uploads, title_from_question, upload_names_from_blocks,
    visible_user_question,
};
pub use tool_host::{NullToolHost, ToolCallOutcome, ToolHost};
