use std::convert::Infallible;
use std::time::Duration;

use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::response::sse::{Event, KeepAlive, Sse};
use futures_util::stream::{self, Stream};
use serde::Deserialize;
use tokio_stream::StreamExt;
use tokio_stream::wrappers::BroadcastStream;

use crate::poller::{AppState, now_ts};

#[derive(Debug, Deserialize)]
pub struct HistoryQuery {
    #[serde(default = "default_range")]
    pub range: String,
}

fn default_range() -> String {
    "1h".to_string()
}

pub async fn health() -> impl IntoResponse {
    Json(serde_json::json!({ "status": "ok" }))
}

pub async fn get_buckets(State(state): State<AppState>) -> impl IntoResponse {
    let db = state.db.clone();
    let now = now_ts();
    let res = tokio::task::spawn_blocking(move || db.get_recent_ping_buckets(now, 60, 24)).await;

    match res {
        Ok(Ok(buckets)) => (
            StatusCode::OK,
            Json(serde_json::json!({
                "updated": now,
                "buckets": buckets
            })),
        )
            .into_response(),
        Ok(Err(e)) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": format!("{e:#}") })),
        )
            .into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": format!("{e:#}") })),
        )
            .into_response(),
    }
}

pub async fn get_snapshot(State(state): State<AppState>) -> impl IntoResponse {
    let guard = state.latest.read().await;
    match guard.as_ref() {
        Some(snap) => (StatusCode::OK, Json(serde_json::to_value(snap).unwrap())).into_response(),
        None => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(serde_json::json!({ "error": "warming up, waiting for first upstream fetch" })),
        )
            .into_response(),
    }
}

pub async fn get_node_history(
    State(state): State<AppState>,
    Path(name): Path<String>,
    Query(query): Query<HistoryQuery>,
) -> impl IntoResponse {
    let db = state.db.clone();
    let now = now_ts();
    let range = query.range;

    let res = tokio::task::spawn_blocking(move || db.get_node_history(&name, &range, now)).await;

    match res {
        Ok(Ok(history)) => (StatusCode::OK, Json(history)).into_response(),
        Ok(Err(e)) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": format!("{e:#}") })),
        )
            .into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": format!("{e:#}") })),
        )
            .into_response(),
    }
}

pub async fn stream_snapshots(
    State(state): State<AppState>,
) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let initial_json = {
        let guard = state.latest.read().await;
        guard
            .as_ref()
            .and_then(|s| serde_json::to_string(s).ok())
    };

    let rx = state.tx.subscribe();
    let live_stream = BroadcastStream::new(rx).filter_map(|msg| match msg {
        Ok(json) => Some(Ok(Event::default().event("snapshot").data(json))),
        Err(_) => None,
    });

    let initial_stream = stream::iter(
        initial_json
            .into_iter()
            .map(|json| Ok(Event::default().event("snapshot").data(json))),
    );

    Sse::new(initial_stream.chain(live_stream)).keep_alive(
        KeepAlive::new()
            .interval(Duration::from_secs(15))
            .text("ping"),
    )
}
