//! Task scheduling for periodic maintenance operations.
//!
//! Runs a full reconciliation scan every hour to keep the index in sync
//! with the actual filesystem state.

use crate::DaemonError;
use rusqlite::Connection;
use std::path::PathBuf;
use std::sync::atomic::{AtomicI64, Ordering};
use tokio::sync::watch;
use tracing::{error, info};

/// How often to run a full reconciliation (in seconds).
const RECONCILE_INTERVAL_SECS: u64 = 3600; // 1 hour

/// Tracks the last time a full scan was performed.
static LAST_SCAN_TIME: AtomicI64 = AtomicI64::new(0);

/// Returns the timestamp of the last full reconciliation scan.
pub fn last_scan_time() -> i64 {
    LAST_SCAN_TIME.load(Ordering::Relaxed)
}

/// Run the periodic scheduler loop. Performs a full reconciliation scan
/// every `RECONCILE_INTERVAL_SECS`.
pub async fn run_scheduler(
    mut stop_rx: watch::Receiver<bool>,
    db_path: PathBuf,
    roots: Vec<PathBuf>,
    excludes: Vec<String>,
) -> Result<(), DaemonError> {
    info!("Scheduler started (reconciliation every {}s)", RECONCILE_INTERVAL_SECS);

    loop {
        tokio::select! {
            _ = tokio::time::sleep(std::time::Duration::from_secs(RECONCILE_INTERVAL_SECS)) => {
                info!("Running scheduled reconciliation scan");
                if let Err(e) = run_reconciliation(&db_path, &roots, &excludes) {
                    error!(error = %e, "Reconciliation scan failed");
                } else {
                    let now = chrono::Utc::now().timestamp();
                    LAST_SCAN_TIME.store(now, Ordering::Relaxed);
                    info!("Reconciliation scan completed");
                }
            }
            _ = stop_rx.changed() => {
                if *stop_rx.borrow() {
                    info!("Scheduler shutting down");
                    break;
                }
            }
        }
    }

    Ok(())
}

/// Perform a full reconciliation: run the core indexer scan for each root.
fn run_reconciliation(
    db_path: &PathBuf,
    roots: &[PathBuf],
    excludes: &[String],
) -> Result<(), DaemonError> {
    let conn = Connection::open(db_path).map_err(DaemonError::Sqlite)?;

    // Configure connection
    conn.execute_batch(
        "PRAGMA journal_mode = WAL;
         PRAGMA synchronous = NORMAL;"
    ).map_err(DaemonError::Sqlite)?;

    for root in roots {
        if !root.exists() {
            continue;
        }
        info!(root = %root.display(), "Reconciling");
        fs_core::indexer::run_scan(&conn, root, excludes, |_progress| {
            // Scheduler runs silently — no progress reporting needed
        })
        .map_err(|e| DaemonError::Index(e.to_string()))?;
    }

    Ok(())
}
