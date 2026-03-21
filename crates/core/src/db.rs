//! Database connection management, schema creation, and migrations.

use crate::models::FileCategory;
use rusqlite::Connection;
use std::path::{Path, PathBuf};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum DbError {
    #[error("SQLite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Pool error: {0}")]
    Pool(String),
}

/// Default database path for the current platform.
pub fn default_db_path() -> PathBuf {
    let data_dir = dirs::data_dir().unwrap_or_else(|| PathBuf::from("."));
    data_dir.join("freestorage").join("index.db")
}

/// Open or create the database at the given path.
#[must_use = "database connection should be used or explicitly closed"]
pub fn open(path: &Path) -> Result<Connection, DbError> {
    // Ensure parent directory exists
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let conn = Connection::open(path)?;
    configure(&conn)?;
    migrate(&conn)?;
    Ok(conn)
}

/// Apply SQLite PRAGMAs for optimal performance.
fn configure(conn: &Connection) -> Result<(), DbError> {
    conn.execute_batch(
        "
        PRAGMA journal_mode = WAL;
        PRAGMA synchronous = NORMAL;
        PRAGMA foreign_keys = ON;
        PRAGMA cache_size = -64000;
        PRAGMA mmap_size = 268435456;
        PRAGMA temp_store = MEMORY;
        ",
    )?;
    Ok(())
}

/// Run schema migrations.
fn migrate(conn: &Connection) -> Result<(), DbError> {
    let version: i32 = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;

    if version < 1 {
        migrate_v0_to_v1(conn)?;
    }

    Ok(())
}

/// Initial schema creation.
fn migrate_v0_to_v1(conn: &Connection) -> Result<(), DbError> {
    conn.execute_batch(
        "
        -- Scan history
        CREATE TABLE IF NOT EXISTS scans (
            id           INTEGER PRIMARY KEY,
            root_path    TEXT NOT NULL,
            started_at   INTEGER NOT NULL,
            completed_at INTEGER,
            total_files  INTEGER,
            total_size   INTEGER,
            status       TEXT NOT NULL DEFAULT 'running'
        );

        -- File entries
        CREATE TABLE IF NOT EXISTS files (
            id          INTEGER PRIMARY KEY,
            path        TEXT NOT NULL UNIQUE,
            name        TEXT NOT NULL,
            extension   TEXT,
            size        INTEGER NOT NULL,
            modified_at INTEGER NOT NULL,
            created_at  INTEGER,
            is_dir      INTEGER NOT NULL DEFAULT 0,
            is_symlink  INTEGER NOT NULL DEFAULT 0,
            depth       INTEGER NOT NULL,
            parent_path TEXT,
            category    TEXT,
            xxh3_hash   BLOB,
            blake3_hash BLOB,
            scan_id     INTEGER NOT NULL REFERENCES scans(id),
            indexed_at  INTEGER NOT NULL DEFAULT (unixepoch())
        );

        -- Full-text search (name + extension only; path search uses GLOB on index)
        CREATE VIRTUAL TABLE IF NOT EXISTS files_fts USING fts5(
            name,
            extension,
            content='files',
            content_rowid='id',
            tokenize='unicode61 remove_diacritics 2'
        );

        -- FTS sync triggers
        CREATE TRIGGER IF NOT EXISTS files_ai AFTER INSERT ON files BEGIN
            INSERT INTO files_fts(rowid, name, extension)
            VALUES (new.id, new.name, new.extension);
        END;

        CREATE TRIGGER IF NOT EXISTS files_ad AFTER DELETE ON files BEGIN
            INSERT INTO files_fts(files_fts, rowid, name, extension)
            VALUES ('delete', old.id, old.name, old.extension);
        END;

        -- Duplicate groups
        CREATE TABLE IF NOT EXISTS duplicate_groups (
            id          INTEGER PRIMARY KEY,
            blake3_hash BLOB NOT NULL UNIQUE,
            file_size   INTEGER NOT NULL,
            file_count  INTEGER NOT NULL,
            wasted_bytes INTEGER NOT NULL
        );

        CREATE TABLE IF NOT EXISTS duplicate_members (
            id       INTEGER PRIMARY KEY,
            group_id INTEGER NOT NULL REFERENCES duplicate_groups(id) ON DELETE CASCADE,
            file_id  INTEGER NOT NULL REFERENCES files(id) ON DELETE CASCADE,
            UNIQUE(group_id, file_id)
        );

        -- Indexes
        CREATE INDEX IF NOT EXISTS idx_files_size     ON files(size);
        CREATE INDEX IF NOT EXISTS idx_files_ext      ON files(extension);
        CREATE INDEX IF NOT EXISTS idx_files_modified  ON files(modified_at);
        CREATE INDEX IF NOT EXISTS idx_files_parent    ON files(parent_path);
        CREATE INDEX IF NOT EXISTS idx_files_category  ON files(category);
        CREATE INDEX IF NOT EXISTS idx_files_xxh3      ON files(xxh3_hash) WHERE xxh3_hash IS NOT NULL;
        CREATE INDEX IF NOT EXISTS idx_files_scan      ON files(scan_id);
        CREATE INDEX IF NOT EXISTS idx_dup_file        ON duplicate_members(file_id);

        PRAGMA user_version = 1;
        ",
    )?;

    Ok(())
}

/// Convert a FileCategory to its database string representation.
pub fn category_to_str(category: &FileCategory) -> &'static str {
    category.as_str()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_open_in_memory() {
        let conn = Connection::open_in_memory().unwrap();
        configure(&conn).unwrap();
        migrate(&conn).unwrap();

        let version: i32 = conn
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .unwrap();
        assert_eq!(version, 1);
    }

    #[test]
    fn test_default_db_path() {
        let path = default_db_path();
        assert!(path.ends_with("freestorage/index.db"));
    }
}
