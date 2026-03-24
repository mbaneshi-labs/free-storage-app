//! API route handlers.

use axum::extract::Query;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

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

/// Validate that a path does not escape the user's home directory or the
/// current working directory.  Returns the canonicalized [`PathBuf`] on
/// success, or a `403 Forbidden` response on failure.
fn validate_path(raw: &Path) -> Result<PathBuf, (StatusCode, Json<Value>)> {
    // Reject raw `..` components before canonicalization so that even
    // non-existent traversal attempts are caught.
    for component in raw.components() {
        if matches!(component, std::path::Component::ParentDir) {
            return Err((
                StatusCode::FORBIDDEN,
                Json(json!({ "error": "path traversal is not allowed" })),
            ));
        }
    }

    // Canonicalize (resolves symlinks, `.`, and any remaining ambiguity).
    let canonical = raw.canonicalize().map_err(|_| {
        (
            StatusCode::FORBIDDEN,
            Json(json!({ "error": "path could not be resolved" })),
        )
    })?;

    let allowed = |root: PathBuf| canonical.starts_with(&root);

    // Allow anything under the user's home directory.
    if let Some(home) = dirs::home_dir() {
        if allowed(home) {
            return Ok(canonical);
        }
    }

    // Allow anything under the current working directory.
    if let Ok(cwd) = std::env::current_dir() {
        if allowed(cwd) {
            return Ok(canonical);
        }
    }

    Err((
        StatusCode::FORBIDDEN,
        Json(json!({ "error": "access denied: path is outside allowed directories" })),
    ))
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
    #[serde(default)]
    pub sort: fs_procs::filter::SortField,
}

/// List running processes, sorted by the given field.
pub async fn ps(Query(params): Query<PsParams>) -> impl IntoResponse {
    blocking(move || {
        let opts = fs_procs::ListOptions {
            sort: params.sort,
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
    let path = expand_tilde(&params.path);
    let path = match validate_path(&path) {
        Ok(p) => p,
        Err(e) => return Err(e),
    };
    blocking(move || fs_codestats::count(&path).map_err(|e| e.to_string())).await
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
    let path = expand_tilde(&params.path);
    let path = match validate_path(&path) {
        Ok(p) => p,
        Err(e) => return Err(e),
    };
    blocking(move || {
        let query = fs_finder::FindQuery {
            pattern: params.pattern,
            path,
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
    let path = expand_tilde(&params.path);
    let path = match validate_path(&path) {
        Ok(p) => p,
        Err(e) => return Err(e),
    };
    blocking(move || {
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
    let path = expand_tilde(&params.path);
    let path = match validate_path(&path) {
        Ok(p) => p,
        Err(e) => return Err(e),
    };
    blocking(move || {
        let query = fs_grep::GrepQuery {
            pattern: params.pattern,
            path,
            case_insensitive: false,
            file_type: None,
            context_before: 0,
            context_after: 0,
        };
        fs_grep::search(query).map_err(|e| e.to_string())
    })
    .await
}

// ---------------------------------------------------------------------------
// GET /api/cleanup/recommend?path=~
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
pub struct CleanupRecommendParams {
    #[serde(default = "default_home")]
    pub path: String,
}

fn default_home() -> String {
    "~".into()
}

/// Expand `~` to the user's home directory.
fn expand_tilde(p: &str) -> std::path::PathBuf {
    if p.starts_with('~') {
        if let Some(home) = dirs::home_dir() {
            return home.join(p.strip_prefix("~/").unwrap_or(&p[1..]));
        }
    }
    std::path::PathBuf::from(p)
}

/// Get cleanup recommendations for a directory.
pub async fn cleanup_recommend(
    Query(params): Query<CleanupRecommendParams>,
) -> impl IntoResponse {
    let path = expand_tilde(&params.path);
    let path = match validate_path(&path) {
        Ok(p) => p,
        Err(e) => return Err(e),
    };
    blocking(move || fs_cleanup::recommend(&path).map_err(|e| e.to_string())).await
}

// ---------------------------------------------------------------------------
// GET /api/cleanup/dupes?path=.
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
pub struct CleanupDupesParams {
    #[serde(default = "default_dot")]
    pub path: String,
}

/// Find duplicate files under a directory.
pub async fn cleanup_dupes(Query(params): Query<CleanupDupesParams>) -> impl IntoResponse {
    let path = expand_tilde(&params.path);
    let path = match validate_path(&path) {
        Ok(p) => p,
        Err(e) => return Err(e),
    };
    blocking(move || {
        let opts = fs_cleanup::DupeOptions::default();
        fs_cleanup::find_duplicates(&path, opts, |_progress| {}).map_err(|e| e.to_string())
    })
    .await
}

// ---------------------------------------------------------------------------
// GET /api/ls?path=.&long=true&all=false&git=false
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
pub struct LsParams {
    #[serde(default = "default_dot")]
    pub path: String,
    #[serde(default)]
    pub long: bool,
    #[serde(default)]
    pub all: bool,
    #[serde(default)]
    pub git: bool,
}

/// List directory contents.
pub async fn ls(Query(params): Query<LsParams>) -> impl IntoResponse {
    let path = expand_tilde(&params.path);
    let path = match validate_path(&path) {
        Ok(p) => p,
        Err(e) => return Err(e),
    };
    blocking(move || {
        let opts = fs_listing::ListOptions {
            long: params.long,
            all: params.all,
            git: params.git,
            ..Default::default()
        };
        fs_listing::list(&path, &opts).map_err(|e| e.to_string())
    })
    .await
}

// ---------------------------------------------------------------------------
// GET /api/cat?path=src/main.rs
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
pub struct CatParams {
    pub path: String,
}

/// Preview a file with syntax highlighting.
pub async fn cat(Query(params): Query<CatParams>) -> impl IntoResponse {
    let path = expand_tilde(&params.path);
    let path = match validate_path(&path) {
        Ok(p) => p,
        Err(e) => return Err(e),
    };
    blocking(move || {
        let opts = fs_preview::PreviewOptions::default();
        fs_preview::highlight(&path, opts).map_err(|e| e.to_string())
    })
    .await
}

// ---------------------------------------------------------------------------
// POST /api/files/move
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
pub struct MoveParams {
    pub from: String,
    pub to: String,
}

/// Move or rename a file/directory.
pub async fn files_move(Json(params): Json<MoveParams>) -> impl IntoResponse {
    let src = expand_tilde(&params.from);
    let src = match validate_path(&src) {
        Ok(p) => p,
        Err(e) => return Err(e),
    };
    let dst = expand_tilde(&params.to);
    // Validate dst parent exists and is allowed.
    let dst_parent = dst.parent().unwrap_or(&dst).to_path_buf();
    if dst_parent.exists() {
        if let Err(e) = validate_path(&dst_parent) {
            return Err(e);
        }
    }
    blocking(move || {
        fs_cleanup::actions::move_path(&src, &dst).map_err(|e| e.to_string())
    })
    .await
}

// ---------------------------------------------------------------------------
// POST /api/files/copy
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
pub struct CopyParams {
    pub from: String,
    pub to: String,
}

/// Copy a file/directory.
pub async fn files_copy(Json(params): Json<CopyParams>) -> impl IntoResponse {
    let src = expand_tilde(&params.from);
    let src = match validate_path(&src) {
        Ok(p) => p,
        Err(e) => return Err(e),
    };
    let dst = expand_tilde(&params.to);
    let dst_parent = dst.parent().unwrap_or(&dst).to_path_buf();
    if dst_parent.exists() {
        if let Err(e) = validate_path(&dst_parent) {
            return Err(e);
        }
    }
    blocking(move || {
        fs_cleanup::actions::copy_path(&src, &dst).map_err(|e| e.to_string())
    })
    .await
}

// ---------------------------------------------------------------------------
// DELETE /api/files
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
pub struct DeleteParams {
    pub paths: Vec<String>,
    #[serde(default)]
    pub permanent: bool,
}

/// Delete files/directories (trash by default, permanent if requested).
pub async fn files_delete(Json(params): Json<DeleteParams>) -> impl IntoResponse {
    let mut validated = Vec::new();
    for p in &params.paths {
        let path = expand_tilde(p);
        match validate_path(&path) {
            Ok(p) => validated.push(p),
            Err(e) => return Err(e),
        }
    }
    let permanent = params.permanent;
    blocking(move || {
        if permanent {
            fs_cleanup::actions::delete_permanent(&validated).map_err(|e| e.to_string())
        } else {
            fs_cleanup::actions::trash_paths(&validated).map_err(|e| e.to_string())
        }
    })
    .await
}

// ---------------------------------------------------------------------------
// POST /api/files/mkdir
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
pub struct MkdirParams {
    pub path: String,
}

/// Create a directory (including parents).
pub async fn files_mkdir(Json(params): Json<MkdirParams>) -> impl IntoResponse {
    let path = expand_tilde(&params.path);
    let parent = path.parent().unwrap_or(&path).to_path_buf();
    if parent.exists() {
        if let Err(e) = validate_path(&parent) {
            return Err(e);
        }
    }
    blocking(move || {
        fs_cleanup::actions::mkdir(&path).map_err(|e| e.to_string())
    })
    .await
}

// ---------------------------------------------------------------------------
// POST /api/files/rename
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
pub struct RenameParams {
    pub path: String,
    pub new_name: String,
}

/// Rename a file/directory (same directory, new name).
pub async fn files_rename(Json(params): Json<RenameParams>) -> impl IntoResponse {
    let src = expand_tilde(&params.path);
    let src = match validate_path(&src) {
        Ok(p) => p,
        Err(e) => return Err(e),
    };
    let dst = src
        .parent()
        .map(|p| p.join(&params.new_name))
        .unwrap_or_else(|| PathBuf::from(&params.new_name));
    blocking(move || {
        fs_cleanup::actions::move_path(&src, &dst).map_err(|e| e.to_string())
    })
    .await
}

// ---------------------------------------------------------------------------
// POST /api/cleanup/exec
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
pub struct CleanupExecParams {
    pub paths: Vec<String>,
    #[serde(default)]
    pub permanent: bool,
}

/// Execute cleanup on recommended paths.
pub async fn cleanup_exec(Json(params): Json<CleanupExecParams>) -> impl IntoResponse {
    let mut validated = Vec::new();
    for p in &params.paths {
        let path = expand_tilde(p);
        match validate_path(&path) {
            Ok(p) => validated.push(p),
            Err(e) => return Err(e),
        }
    }
    let permanent = params.permanent;
    blocking(move || {
        if permanent {
            fs_cleanup::actions::delete_permanent(&validated).map_err(|e| e.to_string())
        } else {
            fs_cleanup::actions::trash_paths(&validated).map_err(|e| e.to_string())
        }
    })
    .await
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_path_rejects_etc_passwd() {
        let result = validate_path(Path::new("/etc/passwd"));
        assert!(result.is_err());
        let (status, body) = result.unwrap_err();
        assert_eq!(status, StatusCode::FORBIDDEN);
        let msg = body.0["error"].as_str().unwrap();
        assert!(
            msg.contains("outside allowed directories"),
            "unexpected error message: {msg}"
        );
    }

    #[test]
    fn validate_path_rejects_traversal() {
        let result = validate_path(Path::new("/home/../etc/passwd"));
        assert!(result.is_err());
        let (status, _) = result.unwrap_err();
        assert_eq!(status, StatusCode::FORBIDDEN);
    }

    #[test]
    fn validate_path_accepts_home_subdir() {
        // The user's home directory should be allowed.
        if let Some(home) = dirs::home_dir() {
            let result = validate_path(&home);
            assert!(result.is_ok(), "home dir should be allowed: {home:?}");
        }
    }

    #[test]
    fn validate_path_rejects_root() {
        let result = validate_path(Path::new("/"));
        assert!(result.is_err());
        let (status, _) = result.unwrap_err();
        assert_eq!(status, StatusCode::FORBIDDEN);
    }
}
