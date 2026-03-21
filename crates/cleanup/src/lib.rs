//! Cleanup recommendations and duplicate detection.
//!
//! Three-phase hashing: size -> xxh3 -> blake3.

pub mod actions;
pub mod dedup;
pub mod recommendations;

use serde::Serialize;
use std::path::{Path, PathBuf};
use thiserror::Error;

/// Errors that can occur during cleanup operations.
#[derive(Debug, Error)]
pub enum CleanupError {
    #[error("Path not found: {0}")]
    PathNotFound(PathBuf),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, CleanupError>;

/// Options for duplicate detection.
#[derive(Debug, Clone)]
pub struct DupeOptions {
    /// Minimum file size to consider (skip smaller files). Default: 1.
    pub min_size: u64,
    /// Maximum directory depth to traverse.
    pub max_depth: Option<usize>,
    /// Glob patterns to exclude.
    pub exclude_patterns: Vec<String>,
}

impl Default for DupeOptions {
    fn default() -> Self {
        Self {
            min_size: 1,
            max_depth: None,
            exclude_patterns: vec![],
        }
    }
}

/// Progress update during duplicate detection.
#[derive(Debug, Clone)]
pub struct DupeProgress {
    /// Current phase: "sizing", "xxh3", or "blake3".
    pub phase: String,
    /// Number of items processed in this phase.
    pub processed: u64,
    /// Total items in this phase.
    pub total: u64,
}

/// A group of duplicate files sharing the same content.
#[derive(Debug, Clone, Serialize)]
pub struct DuplicateGroup {
    /// Blake3 hash as hex string.
    pub hash: String,
    /// Size of each file in the group.
    pub file_size: u64,
    /// Paths of all duplicate files.
    pub paths: Vec<PathBuf>,
    /// Bytes wasted by duplicates: file_size * (count - 1).
    pub wasted_bytes: u64,
}

/// A cleanup recommendation.
#[derive(Debug, Clone, Serialize)]
pub struct Recommendation {
    /// Path to the file or directory.
    pub path: PathBuf,
    /// Human-readable reason for the recommendation.
    pub reason: String,
    /// Size in bytes (file size or directory total).
    pub size: u64,
    /// Kind of recommendation.
    pub kind: RecommendationKind,
}

/// The kind of cleanup recommendation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum RecommendationKind {
    /// File larger than 100MB.
    LargeFile,
    /// File not modified in over 1 year.
    OldFile,
    /// Known cache/build directory.
    CacheDir,
}

/// Find duplicate files under the given path using three-phase hashing.
///
/// Returns duplicate groups sorted by wasted space (descending).
///
/// # Phases
/// 1. Walk directory, group files by size (skip unique sizes)
/// 2. For each size group, hash first 16KB with xxh3 (skip unique hashes)
/// 3. For remaining candidates, full blake3 hash to confirm
pub fn find_duplicates(
    path: &Path,
    opts: DupeOptions,
    progress: impl FnMut(DupeProgress),
) -> Result<Vec<DuplicateGroup>> {
    if !path.exists() {
        return Err(CleanupError::PathNotFound(path.to_path_buf()));
    }
    Ok(dedup::find_duplicates(path, &opts, progress))
}

/// Generate cleanup recommendations for a directory.
///
/// Finds: files > 100MB, files not modified in 1+ year,
/// known cache directories (node_modules, .cache, __pycache__, target, .build, DerivedData).
pub fn recommend(path: &Path) -> Result<Vec<Recommendation>> {
    recommendations::recommend(path)
}

/// Format bytes as a human-readable string.
pub fn format_size(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = 1024 * KB;
    const GB: u64 = 1024 * MB;

    if bytes >= GB {
        format!("{:.1} GB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.1} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.1} KB", bytes as f64 / KB as f64)
    } else {
        format!("{bytes} B")
    }
}
