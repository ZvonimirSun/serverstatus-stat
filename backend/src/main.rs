mod config;
mod db;
mod models;
mod poller;
mod routes;

use std::path::PathBuf;
use std::sync::Arc;

use axum::Router;
use axum::http::{HeaderValue, Method};
use axum::routing::get;
use tokio::sync::{RwLock, broadcast};
use tower_http::cors::{Any, CorsLayer};
use tower_http::services::{ServeDir, ServeFile};
use tracing::info;
use tracing_subscriber::EnvFilter;

use crate::config::AppConfig;
use crate::db::Database;
use crate::poller::{AppState, spawn_poller};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("serverstatus_stat=info,tower_http=info")),
        )
        .init();

    let cfg = AppConfig::from_env();
    info!("starting serverstatus-stat with config: {:?}", cfg);

    let db = Database::open(&cfg.db_path)?;
    let (tx, _rx) = broadcast::channel::<String>(32);

    let state = AppState {
        db,
        latest: Arc::new(RwLock::new(None)),
        tx,
    };

    spawn_poller(cfg.clone(), state.clone());

    let cors = if cfg.cors_origin == "*" {
        CorsLayer::new()
            .allow_origin(Any)
            .allow_methods([Method::GET, Method::OPTIONS])
            .allow_headers(Any)
    } else {
        let origin = HeaderValue::from_str(&cfg.cors_origin)?;
        CorsLayer::new()
            .allow_origin(origin)
            .allow_methods([Method::GET, Method::OPTIONS])
            .allow_headers(Any)
    };

    let mut app = Router::new()
        .route("/api/health", get(routes::health))
        .route("/api/buckets", get(routes::get_buckets))
        .route("/api/snapshot", get(routes::get_snapshot))
        .route("/api/stream", get(routes::stream_snapshots))
        .route("/api/nodes/{name}/history", get(routes::get_node_history))
        .with_state(state)
        .layer(cors);

    if let Some(static_dir) = &cfg.static_dir {
        let index_path = PathBuf::from(static_dir).join("index.html");
        info!("serving static frontend from {}", static_dir);
        app = app.fallback_service(
            ServeDir::new(static_dir).not_found_service(ServeFile::new(index_path)),
        );
    }

    let listener = tokio::net::TcpListener::bind(&cfg.bind_addr).await?;
    info!("listening on http://{}", cfg.bind_addr);
    axum::serve(listener, app).await?;

    Ok(())
}
