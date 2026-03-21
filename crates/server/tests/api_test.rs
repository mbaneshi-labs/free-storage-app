//! Integration tests for the `fs-server` API endpoints.
//!
//! Uses `tower::ServiceExt` to drive requests against the router directly — no
//! TCP port is bound, so tests are fast and can run in parallel.

use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use tower::ServiceExt;

/// Path to the server crate directory — a known directory we can point queries at.
fn crate_dir() -> &'static str {
    env!("CARGO_MANIFEST_DIR")
}

/// Send a GET request to the API router and return (status, body string).
async fn get(uri: &str) -> (StatusCode, String) {
    let app = fs_server::api_router();
    let req = Request::builder()
        .uri(uri)
        .body(Body::empty())
        .unwrap();
    let resp = app.oneshot(req).await.unwrap();
    let status = resp.status();
    let body = resp.into_body().collect().await.unwrap().to_bytes();
    let text = String::from_utf8_lossy(&body).into_owned();
    (status, text)
}

// ── health ──────────────────────────────────────────────────────────────────

#[tokio::test]
async fn health_returns_ok() {
    let (status, body) = get("/api/health").await;
    assert_eq!(status, StatusCode::OK);

    let json: serde_json::Value = serde_json::from_str(&body).expect("valid JSON");
    assert_eq!(json["status"], "ok");
}

// ── disks ───────────────────────────────────────────────────────────────────

#[tokio::test]
async fn disks_returns_json_array() {
    let (status, body) = get("/api/disks").await;
    assert_eq!(status, StatusCode::OK);

    let json: serde_json::Value = serde_json::from_str(&body).expect("valid JSON");
    assert!(json.is_array(), "expected JSON array from /api/disks");
}

// ── system ──────────────────────────────────────────────────────────────────

#[tokio::test]
async fn system_returns_200() {
    let (status, body) = get("/api/system").await;
    assert_eq!(status, StatusCode::OK);

    let json: serde_json::Value = serde_json::from_str(&body).expect("valid JSON");
    assert!(
        json.get("hostname").is_some() || json.get("cpu").is_some(),
        "expected system snapshot fields, got: {json}"
    );
}

// ── find ────────────────────────────────────────────────────────────────────

#[tokio::test]
async fn find_rs_files_in_crate_dir() {
    let uri = format!("/api/find?pattern=*.rs&path={}", crate_dir());
    let (status, body) = get(&uri).await;
    assert_eq!(status, StatusCode::OK);

    let json: serde_json::Value = serde_json::from_str(&body).expect("valid JSON");
    assert!(json.is_array(), "expected JSON array from /api/find");
    assert!(
        !json.as_array().unwrap().is_empty(),
        "expected at least one .rs file in the server crate"
    );
}
