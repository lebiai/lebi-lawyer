//! Developer-facing logging for hermes-gui.
//!
//! - **Stderr**: always (when a console exists)
//! - **File**: `~/.small-rust-hermes/logs/lebi.YYYY-MM-DD` (daily rolling)
//! - **Filter**: `HERMES_LOG` env (same as CLI), default  
//!   `info,hermes_gui=debug,hermes_tools=debug,hermes_turn=debug,hermes_llm=debug,hermes_store=debug`
//!
//! Keep the returned `WorkerGuard` alive for the process lifetime so the
//! non-blocking writer flushes on exit.

use std::path::PathBuf;
use std::sync::OnceLock;

use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::{fmt, layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

static LOG_GUARD: OnceLock<WorkerGuard> = OnceLock::new();
static LOG_DIR: OnceLock<PathBuf> = OnceLock::new();

/// Default filter: developers see step-level logs without drowning in hyper/tokio.
fn default_filter() -> EnvFilter {
    EnvFilter::new(
        "info,\
         hermes_gui=debug,\
         hermes_tools=debug,\
         hermes_turn=debug,\
         hermes_llm=debug,\
         hermes_store=debug,\
         hermes_files=debug,\
         hermes_convert=debug,\
         hermes_knowledge=debug,\
         hermes_memory=debug,\
         hermes_skills=debug",
    )
}

/// Initialize dual logging (stderr + rolling file). Safe to call once.
/// Returns the log directory path for startup diagnostics.
pub fn init_developer_logging() -> PathBuf {
    let log_dir = hermes_core::data_path("logs");
    let _ = std::fs::create_dir_all(&log_dir);
    let _ = LOG_DIR.set(log_dir.clone());

    let filter = EnvFilter::try_from_env("HERMES_LOG").unwrap_or_else(|_| default_filter());

    let file_appender = tracing_appender::rolling::daily(&log_dir, "lebi");
    let (non_blocking, guard) = tracing_appender::non_blocking(file_appender);
    let _ = LOG_GUARD.set(guard);

    let stderr_layer = fmt::layer()
        .with_writer(std::io::stderr)
        .with_target(true)
        .with_thread_ids(false)
        .with_ansi(true);

    let file_layer = fmt::layer()
        .with_writer(non_blocking)
        .with_target(true)
        .with_ansi(false)
        .with_thread_ids(true);

    // try_init: ignore if already set (tests / double main)
    let _ = tracing_subscriber::registry()
        .with(filter)
        .with(stderr_layer)
        .with(file_layer)
        .try_init();

    tracing::info!(
        path = %log_dir.display(),
        "developer logging initialized (file + stderr); set HERMES_LOG to override filter"
    );
    log_dir
}

/// Path to the logs directory (if init ran).
#[allow(dead_code)] // reserved for settings / diagnostic export
pub fn log_dir() -> Option<PathBuf> {
    LOG_DIR.get().cloned()
}
