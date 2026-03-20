//! Disk usage analytics and cleanup recommendations.

use crate::models::*;
use rusqlite::Connection;

/// Get overall disk usage statistics.
pub fn disk_stats(conn: &Connection) -> Result<DiskStats, AnalyzerError> {
    let total_files: u64 = conn.query_row(
        "SELECT COUNT(*) FROM files WHERE is_dir = 0",
        [],
        |row| row.get::<_, i64>(0),
    )? as u64;

    let total_dirs: u64 = conn.query_row(
        "SELECT COUNT(*) FROM files WHERE is_dir = 1",
        [],
        |row| row.get::<_, i64>(0),
    )? as u64;

    let total_size: u64 = conn.query_row(
        "SELECT COALESCE(SUM(size), 0) FROM files WHERE is_dir = 0",
        [],
        |row| row.get::<_, i64>(0),
    )? as u64;

    let categories = category_breakdown(conn)?;
    let largest_files = largest_files(conn, 20)?;
    let largest_dirs = largest_directories(conn, 20)?;

    Ok(DiskStats {
        total_files,
        total_dirs,
        total_size,
        categories,
        largest_files,
        largest_dirs,
    })
}

/// Get disk usage broken down by file category.
pub fn category_breakdown(conn: &Connection) -> Result<Vec<CategoryStats>, AnalyzerError> {
    let mut stmt = conn.prepare(
        "SELECT category, COALESCE(SUM(size), 0), COUNT(*)
         FROM files WHERE is_dir = 0 AND category IS NOT NULL
         GROUP BY category ORDER BY SUM(size) DESC",
    )?;

    let results = stmt
        .query_map([], |row| {
            let cat_str: String = row.get(0)?;
            Ok(CategoryStats {
                category: match cat_str.as_str() {
                    "document" => FileCategory::Document,
                    "image" => FileCategory::Image,
                    "video" => FileCategory::Video,
                    "audio" => FileCategory::Audio,
                    "code" => FileCategory::Code,
                    "archive" => FileCategory::Archive,
                    "cache" => FileCategory::Cache,
                    _ => FileCategory::Other,
                },
                total_size: row.get::<_, i64>(1)? as u64,
                file_count: row.get::<_, i64>(2)? as u64,
            })
        })?
        .filter_map(|r| r.ok())
        .collect();

    Ok(results)
}

/// Get the N largest files.
pub fn largest_files(conn: &Connection, n: usize) -> Result<Vec<FileEntry>, AnalyzerError> {
    let mut stmt = conn.prepare(
        "SELECT id, path, name, extension, size, modified_at, created_at,
                is_dir, is_symlink, depth, parent_path, category
         FROM files WHERE is_dir = 0
         ORDER BY size DESC LIMIT ?1",
    )?;

    let results = stmt
        .query_map(rusqlite::params![n as i64], |row| {
            crate::searcher::row_to_entry(row)
        })?
        .filter_map(|r| r.ok())
        .collect();

    Ok(results)
}

/// Get the N largest directories by total content size.
pub fn largest_directories(conn: &Connection, n: usize) -> Result<Vec<DirStats>, AnalyzerError> {
    let mut stmt = conn.prepare(
        "SELECT parent_path, SUM(size) as total_size, COUNT(*) as file_count
         FROM files WHERE is_dir = 0 AND parent_path IS NOT NULL
         GROUP BY parent_path
         ORDER BY total_size DESC LIMIT ?1",
    )?;

    let results = stmt
        .query_map(rusqlite::params![n as i64], |row| {
            let path_str: String = row.get(0)?;
            Ok(DirStats {
                path: path_str.into(),
                total_size: row.get::<_, i64>(1)? as u64,
                file_count: row.get::<_, i64>(2)? as u64,
            })
        })?
        .filter_map(|r| r.ok())
        .collect();

    Ok(results)
}

/// Generate treemap data for visualization.
pub fn treemap(conn: &Connection, root: &str, max_depth: u32) -> Result<TreemapNode, AnalyzerError> {
    // Get directory sizes
    let mut stmt = conn.prepare(
        "SELECT parent_path, SUM(size) as total_size
         FROM files WHERE is_dir = 0 AND depth <= ?1
         GROUP BY parent_path
         ORDER BY total_size DESC",
    )?;

    let rows: Vec<(String, u64)> = stmt
        .query_map(rusqlite::params![max_depth], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)? as u64))
        })?
        .filter_map(|r| r.ok())
        .collect();

    // Build tree structure
    let total_size: u64 = rows.iter().map(|(_, s)| s).sum();
    let children: Vec<TreemapNode> = rows
        .into_iter()
        .take(50) // Limit for visualization
        .map(|(path, size)| {
            let name = std::path::Path::new(&path)
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| path.clone());
            TreemapNode {
                name,
                path: path.clone(),
                size,
                children: vec![],
            }
        })
        .collect();

    Ok(TreemapNode {
        name: root.to_string(),
        path: root.to_string(),
        size: total_size,
        children,
    })
}

#[derive(Debug, thiserror::Error)]
pub enum AnalyzerError {
    #[error("Database error: {0}")]
    Db(#[from] rusqlite::Error),
}
