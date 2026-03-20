//! Filesystem watcher for incremental index updates.

use notify::{RecommendedWatcher, RecursiveMode, Watcher};
use std::path::Path;
use std::sync::mpsc;
use tracing::{debug, warn};

/// Filesystem change event.
#[derive(Debug, Clone)]
pub enum FsEvent {
    Created(String),
    Modified(String),
    Removed(String),
}

/// Start watching a directory for changes.
///
/// Returns a receiver that yields `FsEvent` items.
pub fn start(
    root: &Path,
) -> Result<(RecommendedWatcher, mpsc::Receiver<FsEvent>), WatchError> {
    let (tx, rx) = mpsc::channel();

    let mut watcher = notify::recommended_watcher(move |res: Result<notify::Event, notify::Error>| {
        match res {
            Ok(event) => {
                for path in event.paths {
                    let path_str = path.to_string_lossy().into_owned();
                    let fs_event = match event.kind {
                        notify::EventKind::Create(_) => FsEvent::Created(path_str),
                        notify::EventKind::Modify(_) => FsEvent::Modified(path_str),
                        notify::EventKind::Remove(_) => FsEvent::Removed(path_str),
                        _ => continue,
                    };
                    let _ = tx.send(fs_event);
                }
            }
            Err(err) => {
                warn!(error = %err, "Watcher error");
            }
        }
    })?;

    watcher.watch(root, RecursiveMode::Recursive)?;
    debug!(root = %root.display(), "Filesystem watcher started");

    Ok((watcher, rx))
}

#[derive(Debug, thiserror::Error)]
pub enum WatchError {
    #[error("Notify error: {0}")]
    Notify(#[from] notify::Error),
}
