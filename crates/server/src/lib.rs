//! fs Web API Server
//!
//! Axum-based HTTP server providing REST API and SSE for the web frontend.

use color_eyre::eyre::Result;
use tower_http::cors::CorsLayer;

mod routes;
pub mod state;

/// Start the web server on the given port.
pub async fn run(port: u16) -> Result<()> {
    let app = axum::Router::new()
        .route("/api/health", axum::routing::get(routes::health))
        .route("/api/disks", axum::routing::get(routes::disks))
        .route("/api/system", axum::routing::get(routes::system))
        .route("/api/ps", axum::routing::get(routes::ps))
        .route("/api/stats", axum::routing::get(routes::stats))
        .route("/api/find", axum::routing::get(routes::find))
        .route("/api/usage", axum::routing::get(routes::usage))
        .route("/api/grep", axum::routing::get(routes::grep))
        .layer(CorsLayer::permissive());

    let addr = format!("127.0.0.1:{port}");
    tracing::info!("fs server listening on http://{addr}");

    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
