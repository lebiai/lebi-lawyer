//! HTTP/WebSocket server for Hermes agents — the Flutter client backend.
//!
//! `serve(port)` builds an [`AppState`] (mirroring `hermes-gui`), wires axum
//! routes, and serves. The chat WebSocket drives `hermes_turn::run_turn` and
//! streams [`events::ChatStreamEvent`]s back; management endpoints
//! (sessions/skills/memory/config/reflect) arrive in later milestones.

pub mod auth;
pub mod context;
pub mod error;
pub mod events;
pub mod routes;
pub mod state;

use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;

use anyhow::Result;
use axum::Router;

/// Initialize state, build the router behind the bearer-token auth layer, and
/// serve on `host:port`. `token` gates every `/api/v1/*` request (REST header
/// or `?token=` on the WS upgrade). Default `host` should be `127.0.0.1` —
/// expose on the LAN/internet with `--host 0.0.0.0` (token still required).
///
/// Tracing is left to the caller (`main.rs` or `hermes-cli`), which already
/// installs a subscriber before reaching here.
pub async fn serve(host: IpAddr, port: u16, token: Arc<String>) -> Result<()> {
    use std::sync::Mutex;
    use std::time::Instant;
    use axum::middleware::Next;

    /// Simple rate limiter state shared across all requests.
    struct RateState {
        window_start: Instant,
        count: u64,
    }

    let rate_state = Arc::new(Mutex::new(RateState {
        window_start: Instant::now(),
        count: 0,
    }));

    let state = Arc::new(state::AppState::init().await?);
    let app: Router = routes::build(state, token.clone());

    let app = app.layer(axum::middleware::from_fn(move |req: axum::http::Request<axum::body::Body>, next: Next| {
        let rate_state = rate_state.clone();
        async move {
            let should_block = {
                let mut guard = rate_state.lock().unwrap();
                if guard.window_start.elapsed().as_secs() >= 10 {
                    guard.window_start = Instant::now();
                    guard.count = 1;
                    false
                } else if guard.count >= 100 {
                    true
                } else {
                    guard.count += 1;
                    false
                }
            };
            if should_block {
                let body = axum::body::Body::from(
                    serde_json::to_vec(&serde_json::json!({"error": "rate limit exceeded (100 req / 10s)"}))
                        .unwrap_or_default(),
                );
                axum::response::Response::builder()
                    .status(axum::http::StatusCode::TOO_MANY_REQUESTS)
                    .header("content-type", "application/json")
                    .body(body)
                    .unwrap_or_else(|_| {
                        axum::response::Response::new(axum::body::Body::empty())
                    })
            } else {
                next.run(req).await
            }
        }
    }));

    let addr = SocketAddr::from((host, port));
    tracing::info!(%addr, rate_limit = "100 req / 10s", "hermes-server listening");
    tracing::info!(
        token = %token,
        "auth token (set this in the client's server settings; REST: Authorization header, WS: ?token=)"
    );
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}
