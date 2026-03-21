//! Filesystem event watching using notify.

use crate::DaemonError;
use notify::{
    Config, Event, RecommendedWatcher, RecursiveMode, Watcher as NotifyWatcher,
    event::EventKind,
};
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;
use tracing::{debug, error, info, warn};

/// A filesystem event distilled from notify's raw events.
#[derive(Debug, Clone)]
pub struct FsEvent {
    pub path: PathBuf,
    pub kind: FsEventKind,
}

/// The kind of filesystem change observed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FsEventKind {
    Create,
    Modify,
    Delete,
}

/// Wraps `notify::RecommendedWatcher` with debouncing.
pub struct FsWatcher {
    _watcher: RecommendedWatcher,
    rx: mpsc::Receiver<Result<Event, notify::Error>>,
    debounce_ms: u64,
}

impl FsWatcher {
    /// Create a new watcher. Does not start watching any paths yet.
    pub fn new(debounce_ms: u64) -> Result<Self, DaemonError> {
        let (tx, rx) = mpsc::channel();

        let watcher = RecommendedWatcher::new(
            move |res| {
                let _ = tx.send(res);
            },
            Config::default(),
        )
        .map_err(DaemonError::Notify)?;

        Ok(Self {
            _watcher: watcher,
            rx,
            debounce_ms,
        })
    }

    /// Start watching the given roots recursively.
    pub fn watch_roots(&mut self, roots: &[PathBuf]) -> Result<(), DaemonError> {
        for root in roots {
            if root.exists() {
                info!(path = %root.display(), "Watching directory");
                self._watcher
                    .watch(root, RecursiveMode::Recursive)
                    .map_err(DaemonError::Notify)?;
            } else {
                warn!(path = %root.display(), "Watch root does not exist, skipping");
            }
        }
        Ok(())
    }

    /// Collect events with debouncing. Blocks for up to `debounce_ms`, then
    /// returns all accumulated events. Returns an empty vec on timeout with
    /// no events.
    pub fn collect_events(&self) -> Vec<FsEvent> {
        let mut raw_events = Vec::new();
        let debounce = Duration::from_millis(self.debounce_ms);

        // Wait for the first event (blocking)
        match self.rx.recv_timeout(debounce) {
            Ok(Ok(event)) => raw_events.push(event),
            Ok(Err(e)) => {
                error!(error = %e, "Watcher error");
                return Vec::new();
            }
            Err(mpsc::RecvTimeoutError::Timeout) => return Vec::new(),
            Err(mpsc::RecvTimeoutError::Disconnected) => return Vec::new(),
        }

        // Drain any additional events within the debounce window
        let drain_deadline = std::time::Instant::now() + debounce;
        loop {
            let remaining = drain_deadline.saturating_duration_since(std::time::Instant::now());
            if remaining.is_zero() {
                break;
            }
            match self.rx.recv_timeout(remaining) {
                Ok(Ok(event)) => raw_events.push(event),
                Ok(Err(e)) => {
                    debug!(error = %e, "Watcher error during drain");
                }
                Err(_) => break,
            }
        }

        // Convert notify events to our simplified FsEvent type
        let mut fs_events = Vec::new();
        for event in raw_events {
            let kind = match event.kind {
                EventKind::Create(_) => Some(FsEventKind::Create),
                EventKind::Modify(_) => Some(FsEventKind::Modify),
                EventKind::Remove(_) => Some(FsEventKind::Delete),
                _ => None,
            };

            if let Some(kind) = kind {
                for path in event.paths {
                    fs_events.push(FsEvent {
                        path,
                        kind,
                    });
                }
            }
        }

        // Deduplicate: keep only the last event per path
        let mut seen = std::collections::HashMap::new();
        for (i, event) in fs_events.iter().enumerate() {
            seen.insert(event.path.clone(), i);
        }
        let mut deduped: Vec<FsEvent> = seen
            .into_iter()
            .map(|(_, idx)| fs_events[idx].clone())
            .collect();
        deduped.sort_by(|a, b| a.path.cmp(&b.path));

        debug!(count = deduped.len(), "Collected filesystem events");
        deduped
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_watcher_creation() {
        let watcher = FsWatcher::new(500);
        assert!(watcher.is_ok(), "FsWatcher should be created without panic");
    }

    #[test]
    fn test_collect_events_timeout() {
        let watcher = FsWatcher::new(50).unwrap();
        // With nothing being watched, should return empty after timeout
        let events = watcher.collect_events();
        assert!(events.is_empty());
    }
}
