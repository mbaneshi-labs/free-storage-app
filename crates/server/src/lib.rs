//! fs Web API Server
//!
//! Axum-based HTTP server providing REST API and SSE for the web frontend.
//! Serves the SvelteKit static build embedded via rust-embed, plus API routes.

use axum::body::Body;
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use color_eyre::eyre::Result;
use rust_embed::Embed;
use tower_http::cors::CorsLayer;

mod routes;
pub mod state;

/// Embed the frontend build directory into the binary.
/// Falls back gracefully if the directory doesn't exist at compile time.
#[derive(Embed)]
#[folder = "../../frontend/build/"]
#[prefix = ""]
struct FrontendAssets;

/// Build the API router (without static file fallback).
///
/// This is useful for integration tests that only need the API routes.
pub fn api_router() -> axum::Router {
    axum::Router::new()
        // Read-only endpoints.
        .route("/api/health", axum::routing::get(routes::health))
        .route("/api/disks", axum::routing::get(routes::disks))
        .route("/api/system", axum::routing::get(routes::system))
        .route("/api/ps", axum::routing::get(routes::ps))
        .route("/api/stats", axum::routing::get(routes::stats))
        .route("/api/find", axum::routing::get(routes::find))
        .route("/api/usage", axum::routing::get(routes::usage))
        .route("/api/grep", axum::routing::get(routes::grep))
        .route("/api/cleanup/recommend", axum::routing::get(routes::cleanup_recommend))
        .route("/api/cleanup/dupes", axum::routing::get(routes::cleanup_dupes))
        .route("/api/ls", axum::routing::get(routes::ls))
        .route("/api/cat", axum::routing::get(routes::cat))
        // File operation endpoints.
        .route("/api/files/move", axum::routing::post(routes::files_move))
        .route("/api/files/copy", axum::routing::post(routes::files_copy))
        .route("/api/files", axum::routing::delete(routes::files_delete))
        .route("/api/files/mkdir", axum::routing::post(routes::files_mkdir))
        .route("/api/files/rename", axum::routing::post(routes::files_rename))
        .route("/api/cleanup/exec", axum::routing::post(routes::cleanup_exec))
        .layer(CorsLayer::permissive())
}

/// Start the web server on the given port.
pub async fn run(port: u16) -> Result<()> {
    let app = api_router()
        // Static frontend (SPA fallback)
        .fallback(static_handler);

    let addr = format!("127.0.0.1:{port}");
    eprintln!("fs server listening on http://{addr}");

    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

/// Serve embedded static files, with SPA fallback to index.html.
async fn static_handler(uri: axum::http::Uri) -> impl IntoResponse {
    let path = uri.path().trim_start_matches('/');

    // Try exact path first
    if let Some(file) = FrontendAssets::get(path) {
        let mime = mime_guess::from_path(path).first_or_octet_stream();
        return Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, mime.as_ref())
            .body(Body::from(file.data.to_vec()))
            .unwrap_or_else(|_| {
                Response::new(Body::from("Internal server error"))
            });
    }

    // SPA fallback: serve index.html for non-file routes
    if let Some(index) = FrontendAssets::get("index.html") {
        return Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, "text/html")
            .body(Body::from(index.data.to_vec()))
            .unwrap_or_else(|_| {
                Response::new(Body::from("Internal server error"))
            });
    }

    // No frontend build available
    Response::builder()
        .status(StatusCode::NOT_FOUND)
        .header(header::CONTENT_TYPE, "text/plain")
        .body(Body::from("Not found. Run 'cd frontend && npm run build' to build the web UI."))
        .unwrap_or_else(|_| {
            Response::new(Body::from("Not found"))
        })
}
