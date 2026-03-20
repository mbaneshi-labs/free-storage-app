//! Cleanup recommendations based on file analysis.
//!
//! Identifies large files, old files, and known cache directories.

use crate::{CleanupError, Recommendation, Result};
use std::path::Path;
use std::time::{Duration, SystemTime};

/// Known cache/build directory names that are safe to clean.
const CACHE_DIRS: &[&str] = &[
    "node_modules",
    ".cache",
    "__pycache__",
    "target",
    ".build",
    "DerivedData",
];

/// Threshold for "large" files: 100 MB.
const LARGE_FILE_THRESHOLD: u64 = 100 * 1024 * 1024;

/// Threshold for "old" files: 1 year.
const OLD_FILE_SECS: u64 = 365 * 24 * 60 * 60;

/// Scan a directory and generate cleanup recommendations.
pub fn recommend(root: &Path) -> Result<Vec<Recommendation>> {
    if !root.exists() {
        return Err(CleanupError::PathNotFound(root.to_path_buf()));
    }

    let mut recommendations = Vec::new();
    let now = SystemTime::now();
    let one_year_ago = now - Duration::from_secs(OLD_FILE_SECS);

    let walker = jwalk::WalkDir::new(root)
        .skip_hidden(false)
        .follow_links(false);

    for entry in walker {
        let Ok(entry) = entry else { continue };
        let path = entry.path();

        if entry.file_type().is_dir() {
            // Check for known cache directories
            if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                if CACHE_DIRS.contains(&name) {
                    let size = dir_size(&path);
                    if size > 0 {
                        recommendations.push(Recommendation {
                            path: path.clone(),
                            reason: format!("Cache/build directory: {name}"),
                            size,
                            kind: crate::RecommendationKind::CacheDir,
                        });
                    }
                }
            }
            continue;
        }

        if entry.file_type().is_symlink() {
            continue;
        }

        let Ok(meta) = std::fs::metadata(&path) else {
            continue;
        };
        let size = meta.len();

        // Large files
        if size >= LARGE_FILE_THRESHOLD {
            recommendations.push(Recommendation {
                path: path.clone(),
                reason: format!(
                    "Large file ({})",
                    format_size(size)
                ),
                size,
                kind: crate::RecommendationKind::LargeFile,
            });
        }

        // Old files (not modified in 1+ year)
        if let Ok(modified) = meta.modified() {
            if modified < one_year_ago {
                recommendations.push(Recommendation {
                    path: path.clone(),
                    reason: "Not modified in over 1 year".to_string(),
                    size,
                    kind: crate::RecommendationKind::OldFile,
                });
            }
        }
    }

    // Sort by size descending
    recommendations.sort_by(|a, b| b.size.cmp(&a.size));
    Ok(recommendations)
}

/// Calculate total size of a directory (non-recursive walk since jwalk handles it).
fn dir_size(path: &Path) -> u64 {
    let mut total = 0u64;
    let walker = jwalk::WalkDir::new(path)
        .skip_hidden(false)
        .follow_links(false);
    for entry in walker {
        let Ok(entry) = entry else { continue };
        if entry.file_type().is_file() {
            if let Ok(meta) = std::fs::metadata(entry.path()) {
                total += meta.len();
            }
        }
    }
    total
}

/// Format bytes into human-readable string.
fn format_size(bytes: u64) -> String {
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
