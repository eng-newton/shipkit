mod config;
mod jobs;
mod routes;
mod state;
mod errors;
mod models;
mod services;


use crate::routes::{routes_private, routes_public};
use crate::state::AppState;

use axum::Router;
use sqlx::postgres::PgPoolOptions;
use std::net::SocketAddr;
use tower_http::{
    cors::{Any, CorsLayer},
    trace::TraceLayer,
};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // ── Load Environment Variables ─────────────────────────────────────────
    dotenvy::dotenv().ok();

    // ── Initialize Tracing Logger ──────────────────────────────────────────
    tracing_subscriber::registry()
        .with(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "backend_v1=debug,tower_http=info,sqlx=warn".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // ── Application Configuration ───────────────────────────────────────────
    let config = config::AppConfig::from_env()?;
    tracing::info!("Starting Neza Property Manager (NPM) backend on port: {}", config.port);

    // ── Database Connection Pool ────────────────────────────────────────────
    let db = PgPoolOptions::new()
        .max_connections(20)
        .connect(&config.database_url)
        .await?;

    tracing::info!("Successfully connected to PostgreSQL database.");

    // ── Background Workers ──────────────────────────────────────────────────
    // jobs::spawn_overdue_checker(db.clone());

    // ── Shared Application State ────────────────────────────────────────────
    let state = AppState {
        db: db.clone(),
        config: config.clone(),
    };

    // ── Global CORS Configuration ───────────────────────────────────────────
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    // ── Router Architecture ─────────────────────────────────────────────────
    // Pass `state.clone()` into the sub-routers so their state is bound BEFORE 
    // the governor rate limiter layers wrap them.
    let api_v1 = Router::new()
        .merge(routes_public(state.clone()))
        .merge(routes_private(state.clone()));

    // Assembly of global middleware tree
    let app = Router::new()
        .nest("/v1", api_v1)
        .layer(cors)
        .layer(TraceLayer::new_for_http());

    // ── Launch Web Server ───────────────────────────────────────────────────
    let addr = SocketAddr::from(([0, 0, 0, 0], config.port));
    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!("NPM Server running and listening live on http://{}", addr);

    axum::serve(listener, app).await?;

    Ok(())
}