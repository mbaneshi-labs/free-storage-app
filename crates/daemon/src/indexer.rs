//! Incremental index updater — processes filesystem events into the database.

use crate::watcher::{FsEvent, FsEventKind};
use fs_core::models::FileCategory;
use rusqlite::Connection;
use tracing::{debug, warn};

/// Process a batch of filesystem events, updating the SQLite index.
///
/// - Created/modified files are stat'd and upserted.
/// - Deleted files are removed by path.
pub fn handle_events(conn: &Connection, events: &[FsEvent]) -> Result<(), rusqlite::Error> {
    let tx = conn.unchecked_transaction()?;

    for event in events {
        match event.kind {
            FsEventKind::Create | FsEventKind::Modify => {
                match stat_and_insert(&tx, event) {
                    Ok(_) => debug!(path = %event.path.display(), kind = ?event.kind, "Indexed"),
                    Err(e) => warn!(path = %event.path.display(), error = %e, "Failed to index"),
                }
            }
            FsEventKind::Delete => {
                let path_str = event.path.to_string_lossy();
                tx.execute("DELETE FROM files WHERE path = ?1", rusqlite::params![path_str.as_ref()])?;
                debug!(path = %event.path.display(), "Removed from index");
            }
        }
    }

    tx.commit()?;
    Ok(())
}

/// Stat a file and upsert it into the database.
fn stat_and_insert(conn: &Connection, event: &FsEvent) -> Result<(), Box<dyn std::error::Error>> {
    let metadata = std::fs::metadata(&event.path)?;
    let path = &event.path;

    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();

    let extension = path
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase());

    let category = if metadata.is_file() {
        extension.as_deref().map(FileCategory::from_extension)
    } else {
        None
    };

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

    let parent_path = path.parent().map(|p| p.to_string_lossy().into_owned());

    // Compute depth relative to root (approximate — we use component count)
    let depth = path.components().count().saturating_sub(1) as u32;

    let path_str = path.to_string_lossy();
    let cat_str = category.as_ref().map(|c| c.as_str());

    // Ensure we have a scan_id. Use the latest scan, or create a daemon scan record.
    let scan_id = get_or_create_daemon_scan(conn)?;

    conn.execute(
        "INSERT INTO files (path, name, extension, size, modified_at, created_at, is_dir, is_symlink, depth, parent_path, category, scan_id)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
         ON CONFLICT(path) DO UPDATE SET
            size = excluded.size,
            modified_at = excluded.modified_at,
            category = excluded.category,
            indexed_at = unixepoch()",
        rusqlite::params![
            path_str.as_ref(),
            name,
            extension,
            metadata.len() as i64,
            modified_at,
            created_at,
            metadata.is_dir() as i32,
            metadata.is_symlink() as i32,
            depth,
            parent_path,
            cat_str,
            scan_id,
        ],
    )?;

    Ok(())
}

/// Get the daemon's scan ID, creating one if it doesn't exist.
fn get_or_create_daemon_scan(conn: &Connection) -> Result<i64, rusqlite::Error> {
    // Look for an existing daemon scan
    let existing: Option<i64> = conn
        .query_row(
            "SELECT id FROM scans WHERE root_path = 'daemon' AND status = 'running' LIMIT 1",
            [],
            |row| row.get(0),
        )
        .ok();

    if let Some(id) = existing {
        return Ok(id);
    }

    let now = chrono::Utc::now().timestamp();
    conn.execute(
        "INSERT INTO scans (root_path, started_at, status) VALUES ('daemon', ?1, 'running')",
        rusqlite::params![now],
    )?;
    Ok(conn.last_insert_rowid())
}
