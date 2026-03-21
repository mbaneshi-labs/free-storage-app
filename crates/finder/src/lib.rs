//! Fast parallel file finder (fd replacement).
//!
//! Uses `ignore` crate for .gitignore-aware parallel walking, with
//! pattern matching via `regex` or `globset` (auto-detected).

pub mod filter;
pub mod walker;

use serde::Serialize;
use std::path::PathBuf;

use filter::{matches_extension, matches_file_type, PatternMatcher};
use walker::WalkEntry;

/// Errors that can occur during a find operation.
#[derive(Debug, thiserror::Error)]
pub enum FinderError {
    /// Invalid pattern (regex or glob compilation failed).
    #[error("invalid pattern: {0}")]
    Pattern(String),

    /// I/O error while walking.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

/// The type of file to filter for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FileType {
    /// Match any entry.
    #[default]
    Any,
    /// Match regular files only.
    File,
    /// Match directories only.
    Dir,
    /// Match symlinks only.
    Symlink,
}

impl FileType {
    /// Parse a file type from a CLI short code.
    pub fn from_str_code(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "f" | "file" => Self::File,
            "d" | "dir" | "directory" => Self::Dir,
            "l" | "link" | "symlink" => Self::Symlink,
            _ => Self::Any,
        }
    }
}

/// A query describing what to find.
#[derive(Debug, Clone)]
pub struct FindQuery {
    /// Optional search pattern (regex or glob, auto-detected).
    pub pattern: Option<String>,
    /// Root directory to search.
    pub path: PathBuf,
    /// File type filter.
    pub file_type: FileType,
    /// Extension filter (e.g., "rs", "py").
    pub extension: Option<String>,
    /// Maximum directory depth.
    pub max_depth: Option<usize>,
    /// Include hidden files and directories.
    pub hidden: bool,
    /// Disable `.gitignore` filtering.
    pub no_ignore: bool,
}

impl Default for FindQuery {
    fn default() -> Self {
        Self {
            pattern: None,
            path: PathBuf::from("."),
            file_type: FileType::Any,
            extension: None,
            max_depth: None,
            hidden: false,
            no_ignore: false,
        }
    }
}

/// A single find result.
#[derive(Debug, Clone, Serialize)]
pub struct FindResult {
    /// Path of the matched entry.
    pub path: PathBuf,
    /// Depth relative to search root.
    pub depth: usize,
    /// Whether the entry is a directory.
    pub is_dir: bool,
    /// Whether the entry is a symlink.
    pub is_symlink: bool,
}

/// Find files matching the given query.
///
/// This is the main entry point for the finder crate. It walks the
/// directory tree in parallel using the `ignore` crate's `WalkBuilder`
/// and applies pattern, type, and extension filters.
///
/// # Examples
/// ```no_run
/// use fs_finder::{find, FindQuery};
/// use std::path::PathBuf;
///
/// let query = FindQuery {
///     pattern: Some("*.rs".into()),
///     path: PathBuf::from("."),
///     ..Default::default()
/// };
/// let results = find(query).unwrap();
/// for r in results {
///     println!("{}", r.path.display());
/// }
/// ```
#[must_use = "find results should not be discarded"]
pub fn find(query: FindQuery) -> Result<Vec<FindResult>, FinderError> {
    // Compile pattern matcher once, up front
    let matcher = query
        .pattern
        .as_deref()
        .map(PatternMatcher::new)
        .transpose()?;

    tracing::debug!(
        path = %query.path.display(),
        pattern = ?query.pattern,
        file_type = ?query.file_type,
        extension = ?query.extension,
        max_depth = ?query.max_depth,
        hidden = query.hidden,
        "starting find"
    );

    // Walk the tree in parallel
    let entries: Vec<WalkEntry> = walker::walk(&query);

    // Filter results
    let results: Vec<FindResult> = entries
        .into_iter()
        .filter(|entry| {
            // Type filter
            if let Some(ref meta) = entry.metadata {
                if !matches_file_type(&entry.path, &query.file_type, meta) {
                    return false;
                }
            }

            // Extension filter
            if let Some(ref ext) = query.extension {
                if !matches_extension(&entry.path, ext) {
                    return false;
                }
            }

            // Pattern filter (applied to file name only)
            if let Some(ref m) = matcher {
                let name = entry
                    .path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("");
                if !m.is_match(name) {
                    return false;
                }
            }

            true
        })
        .map(|entry| {
            let is_dir = entry
                .metadata
                .as_ref()
                .is_some_and(|m| m.is_dir());
            let is_symlink = entry
                .path
                .symlink_metadata()
                .is_ok_and(|m| m.is_symlink());
            FindResult {
                path: entry.path,
                depth: entry.depth,
                is_dir,
                is_symlink,
            }
        })
        .collect();

    tracing::debug!(count = results.len(), "find complete");
    Ok(results)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_rs_files_in_own_crate() {
        let crate_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let query = FindQuery {
            pattern: Some("*.rs".into()),
            path: crate_dir,
            file_type: FileType::File,
            ..Default::default()
        };
        let results = find(query).unwrap();
        let names: Vec<String> = results
            .iter()
            .filter_map(|r| r.path.file_name().and_then(|n| n.to_str()).map(String::from))
            .collect();
        assert!(
            names.contains(&"lib.rs".to_string()),
            "expected lib.rs in results, got: {names:?}"
        );
        assert!(
            names.contains(&"walker.rs".to_string()),
            "expected walker.rs in results, got: {names:?}"
        );
        assert!(
            names.contains(&"filter.rs".to_string()),
            "expected filter.rs in results, got: {names:?}"
        );
    }

    #[test]
    fn find_with_extension_filter() {
        let crate_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let query = FindQuery {
            extension: Some("toml".into()),
            path: crate_dir,
            file_type: FileType::File,
            ..Default::default()
        };
        let results = find(query).unwrap();
        let names: Vec<String> = results
            .iter()
            .filter_map(|r| r.path.file_name().and_then(|n| n.to_str()).map(String::from))
            .collect();
        assert!(
            names.contains(&"Cargo.toml".to_string()),
            "expected Cargo.toml in results, got: {names:?}"
        );
    }

    #[test]
    fn find_directories_only() {
        let crate_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let query = FindQuery {
            path: crate_dir,
            file_type: FileType::Dir,
            ..Default::default()
        };
        let results = find(query).unwrap();
        assert!(
            results.iter().all(|r| r.is_dir),
            "expected only directories in results"
        );
        let names: Vec<String> = results
            .iter()
            .filter_map(|r| r.path.file_name().and_then(|n| n.to_str()).map(String::from))
            .collect();
        assert!(
            names.contains(&"src".to_string()),
            "expected src/ in results, got: {names:?}"
        );
    }
}
