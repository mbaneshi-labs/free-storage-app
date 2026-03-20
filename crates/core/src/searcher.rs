//! Search functionality: FTS5 full-text search, glob matching, and filtered queries.

use crate::models::{FileCategory, FileEntry, SearchQuery, SearchResult, SortField, SortOrder};
use rusqlite::Connection;

/// Search the file index with the given query and filters.
pub fn search(conn: &Connection, query: &SearchQuery) -> Result<Vec<SearchResult>, SearchError> {
    let limit = query.limit.unwrap_or(50).min(500);
    let offset = query.offset.unwrap_or(0);

    // Determine if this is a FTS query or a glob pattern
    if query.query.contains('*') || query.query.contains('?') {
        search_glob(conn, query, limit, offset)
    } else if !query.query.is_empty() {
        search_fts(conn, query, limit, offset)
    } else {
        search_filtered(conn, query, limit, offset)
    }
}

/// Full-text search using FTS5.
fn search_fts(
    conn: &Connection,
    query: &SearchQuery,
    limit: u64,
    offset: u64,
) -> Result<Vec<SearchResult>, SearchError> {
    let mut sql = String::from(
        "SELECT f.id, f.path, f.name, f.extension, f.size, f.modified_at, f.created_at,
                f.is_dir, f.is_symlink, f.depth, f.parent_path, f.category,
                fts.rank
         FROM files f
         JOIN files_fts fts ON f.id = fts.rowid
         WHERE files_fts MATCH ?1",
    );

    let mut params: Vec<Box<dyn rusqlite::types::ToSql>> = vec![Box::new(query.query.clone())];
    let mut param_idx = 2;

    append_filters(&mut sql, &mut params, &mut param_idx, query);
    append_sort(&mut sql, query, "fts.rank");
    sql.push_str(&format!(" LIMIT {limit} OFFSET {offset}"));

    let mut stmt = conn.prepare(&sql)?;
    let results = stmt
        .query_map(rusqlite::params_from_iter(params.iter().map(|p| p.as_ref())), |row| {
            Ok(SearchResult {
                entry: row_to_entry(row)?,
                rank: row.get(12)?,
            })
        })?
        .filter_map(|r| r.ok())
        .collect();

    Ok(results)
}

/// Glob pattern search.
fn search_glob(
    conn: &Connection,
    query: &SearchQuery,
    limit: u64,
    offset: u64,
) -> Result<Vec<SearchResult>, SearchError> {
    let mut sql = String::from(
        "SELECT id, path, name, extension, size, modified_at, created_at,
                is_dir, is_symlink, depth, parent_path, category
         FROM files
         WHERE name GLOB ?1",
    );

    let mut params: Vec<Box<dyn rusqlite::types::ToSql>> = vec![Box::new(query.query.clone())];
    let mut param_idx = 2;

    append_filters(&mut sql, &mut params, &mut param_idx, query);
    append_sort(&mut sql, query, "size DESC");
    sql.push_str(&format!(" LIMIT {limit} OFFSET {offset}"));

    let mut stmt = conn.prepare(&sql)?;
    let results = stmt
        .query_map(rusqlite::params_from_iter(params.iter().map(|p| p.as_ref())), |row| {
            Ok(SearchResult {
                entry: row_to_entry(row)?,
                rank: None,
            })
        })?
        .filter_map(|r| r.ok())
        .collect();

    Ok(results)
}

/// Filtered search without text query.
fn search_filtered(
    conn: &Connection,
    query: &SearchQuery,
    limit: u64,
    offset: u64,
) -> Result<Vec<SearchResult>, SearchError> {
    let mut sql = String::from(
        "SELECT id, path, name, extension, size, modified_at, created_at,
                is_dir, is_symlink, depth, parent_path, category
         FROM files WHERE 1=1",
    );

    let mut params: Vec<Box<dyn rusqlite::types::ToSql>> = vec![];
    let mut param_idx = 1;

    append_filters(&mut sql, &mut params, &mut param_idx, query);
    append_sort(&mut sql, query, "size DESC");
    sql.push_str(&format!(" LIMIT {limit} OFFSET {offset}"));

    let mut stmt = conn.prepare(&sql)?;
    let results = stmt
        .query_map(rusqlite::params_from_iter(params.iter().map(|p| p.as_ref())), |row| {
            Ok(SearchResult {
                entry: row_to_entry(row)?,
                rank: None,
            })
        })?
        .filter_map(|r| r.ok())
        .collect();

    Ok(results)
}

fn append_filters(
    sql: &mut String,
    params: &mut Vec<Box<dyn rusqlite::types::ToSql>>,
    idx: &mut usize,
    query: &SearchQuery,
) {
    if let Some(ref cat) = query.category {
        sql.push_str(&format!(" AND category = ?{idx}"));
        params.push(Box::new(cat.as_str().to_string()));
        *idx += 1;
    }
    if let Some(ref ext) = query.extension {
        sql.push_str(&format!(" AND extension = ?{idx}"));
        params.push(Box::new(ext.clone()));
        *idx += 1;
    }
    if let Some(min) = query.min_size {
        sql.push_str(&format!(" AND size >= ?{idx}"));
        params.push(Box::new(min as i64));
        *idx += 1;
    }
    if let Some(max) = query.max_size {
        sql.push_str(&format!(" AND size <= ?{idx}"));
        params.push(Box::new(max as i64));
        *idx += 1;
    }
    if let Some(after) = query.modified_after {
        sql.push_str(&format!(" AND modified_at >= ?{idx}"));
        params.push(Box::new(after));
        *idx += 1;
    }
    if let Some(before) = query.modified_before {
        sql.push_str(&format!(" AND modified_at <= ?{idx}"));
        params.push(Box::new(before));
        *idx += 1;
    }
}

fn append_sort(sql: &mut String, query: &SearchQuery, default: &str) {
    let order = match query.order {
        Some(SortOrder::Asc) => "ASC",
        _ => "DESC",
    };

    let sort = match query.sort {
        Some(SortField::Size) => format!("size {order}"),
        Some(SortField::Modified) => format!("modified_at {order}"),
        Some(SortField::Name) => format!("name {order}"),
        Some(SortField::Relevance) | None => default.to_string(),
    };

    sql.push_str(&format!(" ORDER BY {sort}"));
}

/// Convert a database row to a FileEntry.
pub fn row_to_entry(row: &rusqlite::Row<'_>) -> rusqlite::Result<FileEntry> {
    let path_str: String = row.get(1)?;
    let category_str: Option<String> = row.get(11)?;
    Ok(FileEntry {
        id: Some(row.get(0)?),
        path: path_str.into(),
        name: row.get(2)?,
        extension: row.get(3)?,
        size: row.get::<_, i64>(4)? as u64,
        modified_at: row.get(5)?,
        created_at: row.get(6)?,
        is_dir: row.get::<_, i32>(7)? != 0,
        is_symlink: row.get::<_, i32>(8)? != 0,
        depth: row.get::<_, i32>(9)? as u32,
        parent_path: row.get(10)?,
        category: category_str.map(|s| match s.as_str() {
            "document" => FileCategory::Document,
            "image" => FileCategory::Image,
            "video" => FileCategory::Video,
            "audio" => FileCategory::Audio,
            "code" => FileCategory::Code,
            "archive" => FileCategory::Archive,
            "cache" => FileCategory::Cache,
            _ => FileCategory::Other,
        }),
    })
}

#[derive(Debug, thiserror::Error)]
pub enum SearchError {
    #[error("Database error: {0}")]
    Db(#[from] rusqlite::Error),
}
