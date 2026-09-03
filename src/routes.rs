use axum::{
    extract::State,
    routing::get,
    Json, Router,
};
use crate::services::governor::{relaxed_limit, strict_limit};
use crate::state::AppState;

/// Publicly accessible endpoints
pub fn routes_public(state: AppState) -> Router {
    Router::new()
        .route("/", get(public_welcome_handler))
        .with_state(state)
        .layer(relaxed_limit())
}

/// Private / authenticated endpoints
pub fn routes_private(state: AppState) -> Router {
    Router::new()
        .route("/api/v1/status", get(private_status_handler))
        .with_state(state)
        .layer(strict_limit())
}

// ── Handlers ─────────────────────────────────────────────────────────────

async fn public_welcome_handler() -> &'static str {
    "Welcome to Neza Property Manager (NPM) Public API Gateway!"
}

async fn private_status_handler(
    State(_state): State<AppState>,
) -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "status": "success",
        "message": "Authenticated access granted to NPM system engine."
    }))
}