//! Shared runtime context for the `web_fetch` and `web_search` tools.
//!
//! Constructed once at startup and injected into [`crate::BuiltinToolHost`] via
//! `with_web_ctx()`, mirroring how [`crate::SubagentContext`] is wired. Carries:
//! - the LLM provider used for `web_fetch` prompt-extraction (typically the
//!   main provider, reused — see [`WebToolsContext::extract_model`]),
//! - the selected `web_search` backend and its API keys,
//! - the cache TTL applied to both tools.
//!
//! When no context is injected, both tools still work: `web_fetch` returns
//! cleaned markdown (no LLM extraction) and `web_search` uses the scraper
//! backend, both with a default cache TTL.

use std::sync::{Arc, RwLock};
use std::time::Duration;

use hermes_core::LlmProvider;

/// Default cache TTL when no context is configured.
pub const DEFAULT_CACHE_TTL_SECS: u64 = 900;

/// Which backend `web_search` uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SearchBackend {
    /// Scrape Brave Search HTML (no API key required). Default.
    #[default]
    Scraper,
    /// Tavily Search API — returns a synthesised answer plus clean results.
    Tavily,
    /// Brave Search API (structured JSON; requires a subscription token).
    BraveApi,
}

impl SearchBackend {
    /// Parse a config string. Unknown values fall back to [`SearchBackend::Scraper`].
    pub fn parse(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "tavily" => SearchBackend::Tavily,
            "brave_api" | "braveapi" | "brave" => SearchBackend::BraveApi,
            _ => SearchBackend::Scraper,
        }
    }
}

/// Runtime wiring for the web tools.
///
/// `extract_provider` is behind `RwLock` so the GUI can hot-swap the LLM client
/// after first-run API key setup without rebuilding the tool host.
pub struct WebToolsContext {
    /// Provider used for `web_fetch` prompt-extraction. Normally the same
    /// provider instance the main loop uses.
    pub extract_provider: Arc<RwLock<Arc<dyn LlmProvider>>>,
    /// Model id for extraction requests. Empty string → the provider's own
    /// default model (both providers honour a non-empty `req.model` and fall
    /// back to their constructed model when it is empty).
    pub extract_model: String,
    /// `max_tokens` budget for the extracted answer.
    pub extract_max_tokens: u32,
    /// Selected search backend.
    pub search_backend: SearchBackend,
    /// Tavily API key (empty → fall back to scraper).
    pub tavily_api_key: String,
    /// Brave Search API subscription token (empty → fall back to scraper).
    pub brave_api_key: String,
    /// Cache TTL in seconds for fetch/search results.
    pub cache_ttl_secs: u64,
}

impl WebToolsContext {
    /// Cache TTL as a [`Duration`].
    pub fn cache_ttl(&self) -> Duration {
        Duration::from_secs(self.cache_ttl_secs)
    }

    /// The effective search backend, downgraded to [`SearchBackend::Scraper`]
    /// when the selected API backend has no key configured.
    pub fn effective_backend(&self) -> SearchBackend {
        match self.search_backend {
            SearchBackend::Tavily if self.tavily_api_key.trim().is_empty() => {
                SearchBackend::Scraper
            }
            SearchBackend::BraveApi if self.brave_api_key.trim().is_empty() => {
                SearchBackend::Scraper
            }
            other => other,
        }
    }
}

/// Resolve the cache TTL from an optional context, falling back to the default.
pub fn ttl_or_default(ctx: Option<&WebToolsContext>) -> Duration {
    ctx.map(|c| c.cache_ttl())
        .unwrap_or_else(|| Duration::from_secs(DEFAULT_CACHE_TTL_SECS))
}

/// Stable marker so the GUI and the model treat web excerpts as unverified.
pub const WEB_UNVERIFIED_MARKER: &str = "【网页·未核验】";

const WEB_UNVERIFIED_BANNER: &str =
    "【网页·未核验】公开网络摘录，真实性未经核验；不得作为本案事实或官方规范。\n\n";

/// Prefix successful web_search / web_fetch payloads. Idempotent.
pub fn mark_unverified(content: impl AsRef<str>) -> String {
    let c = content.as_ref();
    if c.contains(WEB_UNVERIFIED_MARKER) {
        c.to_string()
    } else {
        format!("{WEB_UNVERIFIED_BANNER}{c}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mark_unverified_prefixes_once() {
        let once = mark_unverified("title: example");
        assert!(once.starts_with(WEB_UNVERIFIED_MARKER));
        let twice = mark_unverified(&once);
        assert_eq!(once.matches(WEB_UNVERIFIED_MARKER).count(), 1);
        assert_eq!(twice.matches(WEB_UNVERIFIED_MARKER).count(), 1);
    }
}
