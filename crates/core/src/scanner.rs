//! Simple filesystem walker for the indexer.
//!
//! Uses std::fs for a basic recursive walk. The high-performance parallel
//! walkers live in the `finder` (ignore crate) and `usage` (jwalk) crates.

use crate::models::{FileCategory, FileEntry};
use std::path::Path;
use tracing::debug;

/// Walk a directory tree, calling `on_entry` for each file/directory.
pub fn scan<F>(root: &Path, excludes: &[String], mut on_entry: F) -> Result<(), ScanError>
where
    F: FnMut(FileEntry),
{
    let root = root.canonicalize().map_err(ScanError::Io)?;
    let root_depth = root.components().count();
    debug!(root = %root.display(), "Starting scan");
    walk_dir(&root, root_depth, excludes, &mut on_entry)?;
    Ok(())
}

fn walk_dir<F>(
    dir: &Path,
    root_depth: usize,
    excludes: &[String],
    on_entry: &mut F,
) -> Result<(), ScanError>
where
    F: FnMut(FileEntry),
{
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) => {
            debug!(path = %dir.display(), error = %e, "Skipping directory");
            return Ok(());
        }
    };

    for entry in entries {
        let entry = match entry {
            Ok(e) => e,
            Err(e) => {
                debug!(error = %e, "Skipping entry");
                continue;
            }
        };

        let name = entry.file_name().to_string_lossy().into_owned();

        // Check excludes
        if excludes.iter().any(|ex| name == *ex) {
            continue;
        }

        let path = entry.path();
        let metadata = match entry.metadata() {
            Ok(m) => m,
            Err(e) => {
                debug!(path = %path.display(), error = %e, "Skipping: metadata error");
                continue;
            }
        };

        let extension = path.extension().map(|e| e.to_string_lossy().to_lowercase());
        let category = if metadata.is_file() {
            extension.as_deref().map(FileCategory::from_extension)
        } else {
            None
        };

        let depth = path.components().count().saturating_sub(root_depth) as u32;
        let parent_path = path.parent().map(|p| p.to_string_lossy().into_owned());

        let modified_at = metadata
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);

        let created_at = metadata
            .created()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs() as i64);

        let file_entry = FileEntry {
            id: None,
            path: path.clone(),
            name: name.clone(),
            extension,
            size: metadata.len(),
            modified_at,
            created_at,
            is_dir: metadata.is_dir(),
            is_symlink: metadata.is_symlink(),
            depth,
            parent_path,
            category,
        };

        on_entry(file_entry);

        if metadata.is_dir() && !metadata.is_symlink() {
            walk_dir(&path, root_depth, excludes, on_entry)?;
        }
    }

    Ok(())
}

#[derive(Debug, thiserror::Error)]
pub enum ScanError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}
