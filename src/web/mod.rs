//! Lightweight Axum HTTP keep-alive, health check, and runtime metrics server.
//! Replaces `app.py` (Flask/Gunicorn).

use crate::core::voice::VoiceEngine;
use crate::utils::sysinfo::{collect_snapshot, format_uptime};
use axum::extract::State;
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde_json::{json, Value};
use std::sync::Arc;
use std::time::Instant;
use tokio::net::TcpListener;
use tokio_util::sync::CancellationToken;
use tracing::info;

#[derive(Clone)]
pub struct WebState {
    pub started_at: Instant,
    pub voice: VoiceEngine,
    pub shutdown: CancellationToken,
}

pub fn build_router(state: Arc<WebState>) -> Router {
    Router::new()
        .route("/", get(|| async { "Hello from Multi MusicBot (Rust Edition)" }))
        .route("/health", get(health_handler))
        .route("/live", get(health_handler))
        .route("/ping", get(health_handler))
        .route("/metrics", get(metrics_handler))
        .with_state(state)
        .layer(axum::middleware::map_response(private_headers))
}

async fn private_headers(mut response: Response) -> Response {
    response.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response.headers_mut().insert(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    response
}

async fn health_handler(State(state): State<Arc<WebState>>) -> (StatusCode, Json<Value>) {
    let stopping = state.shutdown.is_cancelled();
    (if stopping { StatusCode::SERVICE_UNAVAILABLE } else { StatusCode::OK }, Json(json!({
        "ok": !stopping,
        "runtime": "rust",
        "lifecycle": if stopping { "stopping" } else { "running" },
        "uptime": format_uptime(state.started_at.elapsed().as_secs()),
        "active_voice_chats": state.voice.active_voice_chats().len(),
        "voice_native": cfg!(feature = "voice-native"),
    })))
}

async fn metrics_handler(
    State(state): State<Arc<WebState>>,
    headers: HeaderMap,
) -> impl IntoResponse {
    // Metrics leak host stats: require METRICS_TOKEN (header x-metrics-token).
    // Without the env var set, the endpoint is disabled.
    let expected = std::env::var("METRICS_TOKEN").unwrap_or_default();
    let provided = headers
        .get("x-metrics-token")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    if expected.is_empty() || provided != expected {
        return (StatusCode::FORBIDDEN, Json(json!({ "ok": false, "error": "metrics disabled or bad token" }))).into_response();
    }
    if state.shutdown.is_cancelled() {
        return (StatusCode::SERVICE_UNAVAILABLE, Json(json!({"ok": false, "error": "service stopping"}))).into_response();
    }
    let started_at = state.started_at;
    let snap = match tokio::task::spawn_blocking(move || collect_snapshot(started_at)).await {
        Ok(snapshot) => snapshot,
        Err(_) => return (StatusCode::SERVICE_UNAVAILABLE, Json(json!({"ok": false, "error": "metrics unavailable"}))).into_response(),
    };
    if state.shutdown.is_cancelled() {
        return (StatusCode::SERVICE_UNAVAILABLE, Json(json!({"ok": false, "error": "service stopping"}))).into_response();
    }
    Json(json!({
        "uptime_secs": snap.uptime_secs,
        "cpu_percent": snap.cpu_percent,
        "ram_used_mb": snap.ram_used_mb,
        "ram_total_mb": snap.ram_total_mb,
        "disk_used_gb": snap.disk_used_gb,
        "disk_total_gb": snap.disk_total_gb,
        "active_voice_chats": state.voice.active_voice_chats().len(),
        "active_video_chats": state.voice.active_video_chats().len(),
    }))
    .into_response()
}

pub async fn serve(port: u16, state: Arc<WebState>, shutdown: CancellationToken) -> anyhow::Result<()> {
    let addr = format!("0.0.0.0:{port}");
    let listener = TcpListener::bind(&addr).await?;
    info!("Axum health server listening on http://{addr}");
    axum::serve(listener, build_router(state))
        .with_graceful_shutdown(async move { shutdown.cancelled().await })
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    #[tokio::test]
    async fn shutdown_state_and_headers_are_observed_over_real_http() {
        let shutdown = CancellationToken::new();
        let state = Arc::new(WebState {
            started_at: Instant::now(), voice: VoiceEngine::new(), shutdown: shutdown.clone(),
        });
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let task = tokio::spawn(async move { axum::serve(listener, build_router(state)).await.unwrap(); });
        let client = reqwest::Client::builder().no_proxy().timeout(std::time::Duration::from_secs(3)).build().unwrap();
        let running = client.get(format!("http://{address}/health")).send().await.unwrap();
        assert_eq!(running.status(), StatusCode::OK);
        assert_eq!(running.headers()["cache-control"], "no-store");
        assert_eq!(running.headers()["x-content-type-options"], "nosniff");
        assert_eq!(running.json::<Value>().await.unwrap()["ok"], true);
        shutdown.cancel();
        let stopping = client.get(format!("http://{address}/health")).send().await.unwrap();
        assert_eq!(stopping.status(), StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(stopping.headers()["cache-control"], "no-store");
        let body = stopping.json::<Value>().await.unwrap();
        assert_eq!(body["ok"], false);
        assert_eq!(body["lifecycle"], "stopping");
        let denied = client.get(format!("http://{address}/metrics")).send().await.unwrap();
        assert_eq!(denied.status(), StatusCode::FORBIDDEN);
        assert_eq!(denied.headers()["cache-control"], "no-store");
        task.abort();
        let _ = task.await;
    }

    #[tokio::test]
    async fn health_endpoint_returns_ok() {
        let state = Arc::new(WebState {
            started_at: Instant::now(),
            voice: VoiceEngine::new(),
            shutdown: CancellationToken::new(),
        });
        let app = build_router(state);
        let resp = app
            .oneshot(Request::builder().uri("/health").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let bytes = resp.into_body().collect().await.unwrap().to_bytes();
        let val: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(val["ok"], true);
        assert_eq!(val["runtime"], "rust");
    }
}
