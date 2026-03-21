//! Background service: filesystem watching, indexing, IPC.
//!
//! Provides a daemon that watches configured filesystem roots for changes,
//! keeps the SQLite search index updated in real time, and exposes a Unix
//! socket IPC interface for status queries and shutdown.

pub mod indexer;
pub mod ipc;
pub mod scheduler;
pub mod watcher;

use fs_core::config::Config;
use ipc::DaemonStatus;
use std::path::PathBuf;
use tokio::sync::watch;
use tracing::{error, info};

/// Errors that can occur in the daemon.
#[derive(Debug, thiserror::Error)]
pub enum DaemonError {
    #[error("Notify error: {0}")]
    Notify(#[from] notify::Error),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("SQLite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Index error: {0}")]
    Index(String),
    #[error("Daemon is not running")]
    NotRunning,
}

/// Start the daemon: filesystem watcher + IPC server + periodic scheduler.
///
/// This function blocks until a stop command is received via IPC or the
/// process is terminated.
pub async fn start(config: Config) -> Result<(), DaemonError> {
    let db_path = config.database.path.clone();
    let roots = config.scan.roots.clone();
    let excludes = config.scan.exclude.clone();
    let debounce_ms = config.watcher.debounce_ms;

    info!("Starting fs-daemon");

    // Open/create the database
    let _conn = fs_core::db::open(&db_path).map_err(|e| DaemonError::Index(e.to_string()))?;

    // Create the filesystem watcher
    let mut fs_watcher = watcher::FsWatcher::new(debounce_ms)?;
    fs_watcher.watch_roots(&roots)?;

    // Shutdown signal channel
    let (stop_tx, stop_rx) = watch::channel(false);

    // Spawn the IPC server
    let ipc_stop_rx = stop_rx.clone();
    let ipc_roots = roots.clone();
    let ipc_db_path = db_path.clone();
    let ipc_handle = tokio::spawn(async move {
        if let Err(e) = ipc::run_ipc_server(stop_tx, ipc_stop_rx, ipc_roots, ipc_db_path).await {
            error!(error = %e, "IPC server error");
        }
    });

    // Spawn the scheduler
    let sched_stop_rx = stop_rx.clone();
    let sched_db_path = db_path.clone();
    let sched_roots = roots.clone();
    let sched_excludes = excludes.clone();
    let sched_handle = tokio::spawn(async move {
        if let Err(e) =
            scheduler::run_scheduler(sched_stop_rx, sched_db_path, sched_roots, sched_excludes)
                .await
        {
            error!(error = %e, "Scheduler error");
        }
    });

    // Run the watcher loop on a blocking thread
    let watch_stop_rx = stop_rx.clone();
    let watch_db_path = db_path.clone();
    let watcher_handle = tokio::task::spawn_blocking(move || {
        watcher_loop(fs_watcher, watch_stop_rx, watch_db_path);
    });

    // Wait for any task to complete (usually IPC receiving a stop command)
    tokio::select! {
        _ = ipc_handle => {},
        _ = sched_handle => {},
        _ = watcher_handle => {},
    }

    info!("fs-daemon stopped");
    Ok(())
}

/// The main watcher loop: collect debounced events and process them.
fn watcher_loop(
    watcher: watcher::FsWatcher,
    stop_rx: watch::Receiver<bool>,
    db_path: PathBuf,
) {
    let conn = match rusqlite::Connection::open(&db_path) {
        Ok(c) => c,
        Err(e) => {
            error!(error = %e, "Failed to open database for watcher");
            return;
        }
    };

    // Configure connection for WAL mode
    let _ = conn.execute_batch(
        "PRAGMA journal_mode = WAL;
         PRAGMA synchronous = NORMAL;"
    );

    loop {
        // Check for stop signal
        if *stop_rx.borrow() {
            info!("Watcher loop stopping");
            break;
        }

        let events = watcher.collect_events();
        if events.is_empty() {
            continue;
        }

        info!(count = events.len(), "Processing filesystem events");
        if let Err(e) = indexer::handle_events(&conn, &events) {
            error!(error = %e, "Failed to process events");
        }
    }
}

/// Send a stop command to a running daemon via IPC.
pub fn stop() -> Result<(), DaemonError> {
    let status = ipc::send_command("stop")?;
    info!(status = %status.status, "Stop command sent");
    Ok(())
}

/// Query the status of a running daemon via IPC.
pub fn status() -> Result<DaemonStatus, DaemonError> {
    ipc::send_command("status")
}
