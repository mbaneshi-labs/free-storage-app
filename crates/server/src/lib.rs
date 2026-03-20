//! fs Web API Server
//!
//! Axum-based HTTP server providing REST API and SSE for the web frontend.

use color_eyre::eyre::Result;

mod routes;

/// Start the web server on the given port.
pub async fn run(port: u16) -> Result<()> {
    let app = axum::Router::new()
        .route("/api/health", axum::routing::get(routes::health));

    let addr = format!("127.0.0.1:{port}");
    tracing::info!("fs server listening on http://{addr}");

    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
