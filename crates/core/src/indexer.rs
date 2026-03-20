//! Scan-to-database pipeline with batched inserts and progress reporting.

use crate::models::{FileEntry, ScanProgress};
use crate::scanner;
use rusqlite::Connection;
use std::path::Path;
use tracing::info;

/// Batch size for SQLite inserts.
const BATCH_SIZE: usize = 5000;

/// Clear all indexed data for a fresh scan.
pub fn clear(conn: &Connection) -> Result<(), IndexError> {
    conn.execute_batch(
        "
        DELETE FROM duplicate_members;
        DELETE FROM duplicate_groups;
        DELETE FROM files;
        DELETE FROM files_fts;
        DELETE FROM scans;
        ",
    )?;
    Ok(())
}

/// Run a full scan and index the results into the database.
///
/// `progress_callback` is called every `BATCH_SIZE` files with current progress.
pub fn run_scan<F>(
    conn: &Connection,
    root: &Path,
    excludes: &[String],
    mut progress_callback: F,
) -> Result<i64, IndexError>
where
    F: FnMut(ScanProgress),
{
    let root_str = root.to_string_lossy().to_string();
    let now = chrono::Utc::now().timestamp();

    // Disable FTS triggers during bulk insert for massive speed boost.
    // We rebuild the FTS index after the scan completes.
    conn.execute_batch(
        "DROP TRIGGER IF EXISTS files_ai;
         DROP TRIGGER IF EXISTS files_ad;"
    )?;

    // Create scan record
    conn.execute(
        "INSERT INTO scans (root_path, started_at, status) VALUES (?1, ?2, 'running')",
        rusqlite::params![root_str, now],
    )?;
    let scan_id = conn.last_insert_rowid();

    let mut batch: Vec<FileEntry> = Vec::with_capacity(BATCH_SIZE);
    let mut files_scanned: u64 = 0;
    let mut bytes_scanned: u64 = 0;

    let result = scanner::scan(root, excludes, |entry| {
        bytes_scanned += entry.size;
        batch.push(entry);

        if batch.len() >= BATCH_SIZE {
            let current_dir = batch.last().and_then(|e| e.parent_path.clone());
            if let Err(e) = flush_batch(conn, &batch, scan_id) {
                tracing::error!(error = %e, "Failed to flush batch");
            }
            files_scanned += batch.len() as u64;
            batch.clear();

            progress_callback(ScanProgress {
                scan_id,
                files_scanned,
                bytes_scanned,
                current_dir,
            });
        }
    });

    // Flush remaining entries
    if !batch.is_empty() {
        flush_batch(conn, &batch, scan_id)?;
        files_scanned += batch.len() as u64;
    }

    // Update scan record
    let completed_at = chrono::Utc::now().timestamp();

    if let Err(e) = result {
        conn.execute(
            "UPDATE scans SET completed_at = ?1, status = 'failed' WHERE id = ?2",
            rusqlite::params![completed_at, scan_id],
        )?;
        return Err(IndexError::Scan(e));
    }

    conn.execute(
        "UPDATE scans SET completed_at = ?1, total_files = ?2, total_size = ?3, status = 'completed' WHERE id = ?4",
        rusqlite::params![completed_at, files_scanned as i64, bytes_scanned as i64, scan_id],
    )?;

    // Rebuild FTS index from scratch and re-create triggers
    info!("Rebuilding FTS index...");
    conn.execute_batch(
        "INSERT INTO files_fts(files_fts) VALUES('rebuild');

         CREATE TRIGGER IF NOT EXISTS files_ai AFTER INSERT ON files BEGIN
             INSERT INTO files_fts(rowid, name, extension)
             VALUES (new.id, new.name, new.extension);
         END;

         CREATE TRIGGER IF NOT EXISTS files_ad AFTER DELETE ON files BEGIN
             INSERT INTO files_fts(files_fts, rowid, name, extension)
             VALUES ('delete', old.id, old.name, old.extension);
         END;"
    )?;

    info!(scan_id, files_scanned, bytes_scanned, "Scan completed");
    Ok(scan_id)
}

/// Insert a batch of file entries in a single transaction.
fn flush_batch(conn: &Connection, batch: &[FileEntry], scan_id: i64) -> Result<(), IndexError> {
    let tx = conn.unchecked_transaction()?;

    {
        let mut stmt = tx.prepare_cached(
            "INSERT OR IGNORE INTO files (path, name, extension, size, modified_at, created_at, is_dir, is_symlink, depth, parent_path, category, scan_id)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
        )?;

        for entry in batch {
            stmt.execute(rusqlite::params![
                entry.path.to_string_lossy().as_ref(),
                entry.name,
                entry.extension,
                entry.size as i64,
                entry.modified_at,
                entry.created_at,
                entry.is_dir as i32,
                entry.is_symlink as i32,
                entry.depth,
                entry.parent_path,
                entry.category.as_ref().map(|c| c.as_str()),
                scan_id,
            ])?;
        }
    }

    tx.commit()?;
    Ok(())
}

#[derive(Debug, thiserror::Error)]
pub enum IndexError {
    #[error("Database error: {0}")]
    Db(#[from] rusqlite::Error),
    #[error("Scan error: {0}")]
    Scan(#[from] scanner::ScanError),
}
