//! Parallel directory walker using the `ignore` crate.
//!
//! This module wraps `ignore::WalkBuilder::build_parallel()` which is
//! what makes the finder as fast as `fd` — it walks the directory tree
//! across multiple threads while respecting `.gitignore` rules.

use std::path::{Path, PathBuf};
use std::sync::mpsc;

use ignore::WalkBuilder;

use crate::FindQuery;

/// An entry produced by the parallel walker.
#[derive(Debug)]
pub struct WalkEntry {
    /// Absolute or relative path of the entry.
    pub path: PathBuf,
    /// Depth relative to the search root.
    pub depth: usize,
    /// Metadata for the entry (may be `None` if stat failed).
    pub metadata: Option<std::fs::Metadata>,
}

/// Walk the directory tree in parallel, returning entries via a channel.
///
/// Configures `ignore::WalkBuilder` with the query's hidden, max_depth,
/// and no_ignore settings. Results are sent to the returned receiver.
pub fn walk(query: &FindQuery) -> Vec<WalkEntry> {
    let (tx, rx) = mpsc::channel();

    let mut builder = WalkBuilder::new(&query.path);
    builder.hidden(!query.hidden);
    builder.git_ignore(!query.no_ignore);
    builder.git_global(!query.no_ignore);
    builder.git_exclude(!query.no_ignore);

    if let Some(depth) = query.max_depth {
        builder.max_depth(Some(depth));
    }

    // Use parallel walker for speed
    let walker = builder.build_parallel();

    walker.run(|| {
        let tx = tx.clone();
        Box::new(move |result| {
            if let Ok(entry) = result {
                // Skip the root directory itself
                if entry.depth() == 0 {
                    return ignore::WalkState::Continue;
                }

                let path = entry.path().to_path_buf();
                let metadata = entry.metadata().ok();

                let _ = tx.send(WalkEntry {
                    path,
                    depth: entry.depth(),
                    metadata,
                });
            }
            ignore::WalkState::Continue
        })
    });

    // Drop the sender so the receiver can drain
    drop(tx);

    rx.into_iter().collect()
}

/// Walk the directory tree and return the root path (canonicalized if possible).
pub fn resolve_root(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
}
