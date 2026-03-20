# Database Design

## Location

| Platform | Path |
|---|---|
| macOS | `~/Library/Application Support/freestorage/index.db` |
| Linux | `~/.local/share/freestorage/index.db` |

Created automatically on first scan.

## SQLite Configuration

```sql
PRAGMA journal_mode = WAL;          -- concurrent reads during writes
PRAGMA synchronous = NORMAL;        -- safe with WAL, faster than FULL
PRAGMA foreign_keys = ON;
PRAGMA cache_size = -64000;         -- 64MB cache
PRAGMA mmap_size = 268435456;       -- 256MB memory-mapped I/O
PRAGMA temp_store = MEMORY;
```

## Schema

### `scans` — Scan history

```sql
CREATE TABLE scans (
    id           INTEGER PRIMARY KEY,
    root_path    TEXT NOT NULL,
    started_at   INTEGER NOT NULL,
    completed_at INTEGER,
    total_files  INTEGER,
    total_size   INTEGER,
    status       TEXT NOT NULL DEFAULT 'running'
    -- status: 'running', 'completed', 'failed', 'cancelled'
);
```

### `files` — Indexed file entries

```sql
CREATE TABLE files (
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
    -- category: 'document', 'image', 'video', 'audio', 'code', 'archive', 'cache', 'other'
    xxh3_hash   BLOB,
    -- 8 bytes, partial hash of first 16KB (NULL until dedup Phase 2)
    blake3_hash BLOB,
    -- 32 bytes, full file hash (NULL until dedup Phase 3)
    scan_id     INTEGER NOT NULL REFERENCES scans(id),
    indexed_at  INTEGER NOT NULL DEFAULT (unixepoch())
);
```

### `files_fts` — Full-text search index

```sql
CREATE VIRTUAL TABLE files_fts USING fts5(
    name,
    path,
    extension,
    content='files',
    content_rowid='id',
    tokenize='unicode61 remove_diacritics 2'
);

-- Keep FTS in sync
CREATE TRIGGER files_ai AFTER INSERT ON files BEGIN
    INSERT INTO files_fts(rowid, name, path, extension)
    VALUES (new.id, new.name, new.path, new.extension);
END;

CREATE TRIGGER files_ad AFTER DELETE ON files BEGIN
    INSERT INTO files_fts(files_fts, rowid, name, path, extension)
    VALUES ('delete', old.id, old.name, old.path, old.extension);
END;

CREATE TRIGGER files_au AFTER UPDATE ON files BEGIN
    INSERT INTO files_fts(files_fts, rowid, name, path, extension)
    VALUES ('delete', old.id, old.name, old.path, old.extension);
    INSERT INTO files_fts(rowid, name, path, extension)
    VALUES (new.id, new.name, new.path, new.extension);
END;
```

### `duplicate_groups` — Confirmed duplicate sets

```sql
CREATE TABLE duplicate_groups (
    id          INTEGER PRIMARY KEY,
    blake3_hash BLOB NOT NULL UNIQUE,
    file_size   INTEGER NOT NULL,
    file_count  INTEGER NOT NULL,
    wasted_bytes INTEGER NOT NULL
    -- wasted_bytes = (file_count - 1) * file_size
);

CREATE TABLE duplicate_members (
    id       INTEGER PRIMARY KEY,
    group_id INTEGER NOT NULL REFERENCES duplicate_groups(id) ON DELETE CASCADE,
    file_id  INTEGER NOT NULL REFERENCES files(id) ON DELETE CASCADE,
    UNIQUE(group_id, file_id)
);
```

## Indexes

```sql
CREATE INDEX idx_files_size     ON files(size);
CREATE INDEX idx_files_ext      ON files(extension);
CREATE INDEX idx_files_modified ON files(modified_at);
CREATE INDEX idx_files_parent   ON files(parent_path);
CREATE INDEX idx_files_category ON files(category);
CREATE INDEX idx_files_xxh3     ON files(xxh3_hash) WHERE xxh3_hash IS NOT NULL;
CREATE INDEX idx_files_scan     ON files(scan_id);
CREATE INDEX idx_dup_file       ON duplicate_members(file_id);
```

## Key Queries

### Search by name (FTS5)
```sql
SELECT f.* FROM files f
JOIN files_fts fts ON f.id = fts.rowid
WHERE files_fts MATCH ?
ORDER BY fts.rank
LIMIT ? OFFSET ?;
```

### Search by glob pattern
```sql
SELECT * FROM files WHERE path GLOB ? ORDER BY size DESC LIMIT ? OFFSET ?;
```

### Directory size aggregation
```sql
SELECT parent_path, SUM(size) as total_size, COUNT(*) as file_count
FROM files
WHERE parent_path LIKE ? || '%' AND is_dir = 0
GROUP BY parent_path
ORDER BY total_size DESC;
```

### Category breakdown
```sql
SELECT category, SUM(size) as total_size, COUNT(*) as file_count
FROM files WHERE is_dir = 0
GROUP BY category
ORDER BY total_size DESC;
```

### Duplicate candidates (Phase 1)
```sql
SELECT size, COUNT(*) as cnt
FROM files WHERE is_dir = 0 AND size > 0
GROUP BY size HAVING cnt > 1
ORDER BY size DESC;
```

### Treemap data
```sql
SELECT parent_path, SUM(size) as total_size
FROM files WHERE is_dir = 0 AND depth <= ?
GROUP BY parent_path
ORDER BY total_size DESC;
```

## Migration Strategy

- Schema version tracked via `PRAGMA user_version`
- Migrations are Rust functions in `core::db::migrations`
- Each migration: `fn migrate_vN_to_vN1(conn: &Connection) -> Result<()>`
- Applied sequentially on database open
- No external migration tool needed
