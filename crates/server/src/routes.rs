//! API route handlers.

use axum::extract::Query;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

/// Wrap a sync + Send closure in `spawn_blocking` and map errors to 500.
async fn blocking<F, T>(f: F) -> Result<Json<T>, (StatusCode, Json<Value>)>
where
    F: FnOnce() -> Result<T, String> + Send + 'static,
    T: serde::Serialize + Send + 'static,
{
    match tokio::task::spawn_blocking(f).await {
        Ok(Ok(val)) => Ok(Json(val)),
        Ok(Err(msg)) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": msg })),
        )),
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": format!("task panicked: {e}") })),
        )),
    }
}

// ---------------------------------------------------------------------------
// GET /api/health
// ---------------------------------------------------------------------------

/// Health check endpoint.
pub async fn health() -> Json<Value> {
    Json(json!({
        "status": "ok",
        "version": env!("CARGO_PKG_VERSION")
    }))
}

// ---------------------------------------------------------------------------
// GET /api/disks
// ---------------------------------------------------------------------------

/// List all mounted filesystems.
pub async fn disks() -> impl IntoResponse {
    blocking(|| fs_disks::mounts().map_err(|e| e.to_string())).await
}

// ---------------------------------------------------------------------------
// GET /api/system
// ---------------------------------------------------------------------------

/// Take a point-in-time system snapshot (CPU, memory, network, etc.).
pub async fn system() -> impl IntoResponse {
    blocking(|| fs_system::snapshot().map_err(|e| e.to_string())).await
}

// ---------------------------------------------------------------------------
// GET /api/ps?sort=cpu
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
pub struct PsParams {
    #[serde(default = "default_sort")]
    pub sort: String,
}

fn default_sort() -> String {
    "cpu".into()
}

/// List running processes, sorted by the given field.
pub async fn ps(Query(params): Query<PsParams>) -> impl IntoResponse {
    blocking(move || {
        let opts = fs_procs::ListOptions {
            sort: fs_procs::filter::SortField::from_str(&params.sort),
            ..Default::default()
        };
        fs_procs::list(&opts).map_err(|e| e.to_string())
    })
    .await
}

// ---------------------------------------------------------------------------
// GET /api/stats?path=.
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
pub struct StatsParams {
    #[serde(default = "default_dot")]
    pub path: String,
}

fn default_dot() -> String {
    ".".into()
}

/// Count code statistics (lines of code, comments, blanks per language).
pub async fn stats(Query(params): Query<StatsParams>) -> impl IntoResponse {
    blocking(move || {
        let path = std::path::PathBuf::from(&params.path);
        fs_codestats::count(&path).map_err(|e| e.to_string())
    })
    .await
}

// ---------------------------------------------------------------------------
// GET /api/find?pattern=*.rs&path=.&type=f&extension=rs&max_depth=5&hidden=false
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
pub struct FindParams {
    pub pattern: Option<String>,
    #[serde(default = "default_dot")]
    pub path: String,
    #[serde(rename = "type")]
    pub file_type: Option<String>,
    pub extension: Option<String>,
    pub max_depth: Option<usize>,
    #[serde(default)]
    pub hidden: bool,
}

/// Find files matching a pattern.
pub async fn find(Query(params): Query<FindParams>) -> impl IntoResponse {
    blocking(move || {
        let query = fs_finder::FindQuery {
            pattern: params.pattern,
            path: std::path::PathBuf::from(&params.path),
            file_type: params
                .file_type
                .as_deref()
                .map(fs_finder::FileType::from_str_code)
                .unwrap_or_default(),
            extension: params.extension,
            max_depth: params.max_depth,
            hidden: params.hidden,
            ..Default::default()
        };
        fs_finder::find(query).map_err(|e| e.to_string())
    })
    .await
}

// ---------------------------------------------------------------------------
// GET /api/usage?path=.&depth=3
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
pub struct UsageParams {
    #[serde(default = "default_dot")]
    pub path: String,
    #[serde(default = "default_depth")]
    pub depth: usize,
}

fn default_depth() -> usize {
    3
}

/// Analyze disk usage for a directory tree.
pub async fn usage(Query(params): Query<UsageParams>) -> impl IntoResponse {
    blocking(move || {
        let path = std::path::PathBuf::from(&params.path);
        let opts = fs_usage::UsageOptions {
            max_depth: params.depth,
            ..Default::default()
        };
        fs_usage::analyze(&path, opts).map_err(|e| e.to_string())
    })
    .await
}

// ---------------------------------------------------------------------------
// GET /api/grep?pattern=todo&path=.
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
pub struct GrepParams {
    pub pattern: String,
    #[serde(default = "default_dot")]
    pub path: String,
}

/// Search file contents for a regex pattern.
pub async fn grep(Query(params): Query<GrepParams>) -> impl IntoResponse {
    blocking(move || {
        let query = fs_grep::GrepQuery {
            pattern: params.pattern,
            path: std::path::PathBuf::from(&params.path),
            case_insensitive: false,
            file_type: None,
            context_before: 0,
            context_after: 0,
        };
        fs_grep::search(query).map_err(|e| e.to_string())
    })
    .await
}
