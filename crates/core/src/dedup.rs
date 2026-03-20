//! Duplicate file detection using three-phase hashing.
//!
//! Phase 1: Group files by exact size (free from existing metadata).
//! Phase 2: Hash first 16KB with xxh3 (fast, non-cryptographic).
//! Phase 3: Full blake3 hash for confirmed duplicates.

use rusqlite::Connection;
use std::collections::HashMap;
use std::io::Read;
use std::path::Path;
use tracing::info;

/// Size of partial hash read (16KB).
const PARTIAL_HASH_SIZE: usize = 16 * 1024;

/// Progress callback for dedup operations.
pub struct DedupProgress {
    pub phase: &'static str,
    pub processed: u64,
    pub total: u64,
}

/// Run the full three-phase duplicate detection.
pub fn detect_duplicates<F>(
    conn: &Connection,
    mut progress: F,
) -> Result<DedupStats, DedupError>
where
    F: FnMut(DedupProgress),
{
    // Phase 1: Group by size
    info!("Dedup Phase 1: Grouping by file size");
    let size_groups = find_size_groups(conn)?;
    let total_candidates: u64 = size_groups.values().map(|v| v.len() as u64).sum();
    info!(groups = size_groups.len(), candidates = total_candidates, "Size groups found");

    // Phase 2: Partial xxh3 hash
    info!("Dedup Phase 2: Partial xxh3 hashing");
    let mut processed: u64 = 0;
    let mut xxh3_groups: HashMap<(u64, u64), Vec<(i64, String)>> = HashMap::new();

    for (_size, files) in &size_groups {
        for (file_id, path) in files {
            let hash = match partial_xxh3_hash(Path::new(path)) {
                Ok(h) => h,
                Err(_) => continue,
            };

            // Store xxh3 hash in database
            let _ = conn.execute(
                "UPDATE files SET xxh3_hash = ?1 WHERE id = ?2",
                rusqlite::params![hash.to_le_bytes().as_slice(), file_id],
            );

            xxh3_groups
                .entry((_size.clone(), hash))
                .or_default()
                .push((*file_id, path.clone()));

            processed += 1;
            if processed % 100 == 0 {
                progress(DedupProgress {
                    phase: "xxh3",
                    processed,
                    total: total_candidates,
                });
            }
        }
    }

    // Filter to groups with actual collisions
    xxh3_groups.retain(|_, v| v.len() > 1);

    // Phase 3: Full blake3 hash
    info!("Dedup Phase 3: Full blake3 verification");
    let phase3_total: u64 = xxh3_groups.values().map(|v| v.len() as u64).sum();
    processed = 0;

    // Clear old duplicate data
    conn.execute("DELETE FROM duplicate_members", [])?;
    conn.execute("DELETE FROM duplicate_groups", [])?;

    let mut total_groups = 0u64;
    let mut total_wasted = 0u64;

    for ((_size, _xxh3), files) in &xxh3_groups {
        let mut blake3_map: HashMap<Vec<u8>, Vec<(i64, String)>> = HashMap::new();

        for (file_id, path) in files {
            let hash = match full_blake3_hash(Path::new(path)) {
                Ok(h) => h,
                Err(_) => continue,
            };

            let hash_bytes = hash.as_bytes().to_vec();

            // Store blake3 hash in database
            let _ = conn.execute(
                "UPDATE files SET blake3_hash = ?1 WHERE id = ?2",
                rusqlite::params![hash_bytes.as_slice(), file_id],
            );

            blake3_map
                .entry(hash_bytes)
                .or_default()
                .push((*file_id, path.clone()));

            processed += 1;
            if processed % 10 == 0 {
                progress(DedupProgress {
                    phase: "blake3",
                    processed,
                    total: phase3_total,
                });
            }
        }

        // Record confirmed duplicates
        for (hash, members) in &blake3_map {
            if members.len() <= 1 {
                continue;
            }

            let file_size = *_size;
            let file_count = members.len() as i64;
            let wasted = (file_count - 1) * file_size as i64;

            conn.execute(
                "INSERT INTO duplicate_groups (blake3_hash, file_size, file_count, wasted_bytes)
                 VALUES (?1, ?2, ?3, ?4)",
                rusqlite::params![hash.as_slice(), file_size as i64, file_count, wasted],
            )?;
            let group_id = conn.last_insert_rowid();

            for (file_id, _) in members {
                conn.execute(
                    "INSERT INTO duplicate_members (group_id, file_id) VALUES (?1, ?2)",
                    rusqlite::params![group_id, file_id],
                )?;
            }

            total_groups += 1;
            total_wasted += wasted as u64;
        }
    }

    info!(groups = total_groups, wasted_bytes = total_wasted, "Dedup complete");

    Ok(DedupStats {
        total_groups,
        total_wasted,
    })
}

/// Phase 1: Find files with duplicate sizes.
fn find_size_groups(conn: &Connection) -> Result<HashMap<u64, Vec<(i64, String)>>, DedupError> {
    let mut stmt = conn.prepare(
        "SELECT id, path, size FROM files
         WHERE is_dir = 0 AND size > 0
         AND size IN (
             SELECT size FROM files WHERE is_dir = 0 AND size > 0
             GROUP BY size HAVING COUNT(*) > 1
         )
         ORDER BY size DESC",
    )?;

    let mut groups: HashMap<u64, Vec<(i64, String)>> = HashMap::new();
    let mut rows = stmt.query([])?;
    while let Some(row) = rows.next()? {
        let id: i64 = row.get(0)?;
        let path: String = row.get(1)?;
        let size: i64 = row.get(2)?;
        groups.entry(size as u64).or_default().push((id, path));
    }

    Ok(groups)
}

/// Compute xxh3 hash of the first 16KB of a file.
fn partial_xxh3_hash(path: &Path) -> Result<u64, DedupError> {
    let mut file = std::fs::File::open(path)?;
    let mut buf = vec![0u8; PARTIAL_HASH_SIZE];
    let bytes_read = file.read(&mut buf)?;
    buf.truncate(bytes_read);
    Ok(xxhash_rust::xxh3::xxh3_64(&buf))
}

/// Compute blake3 hash of the entire file.
fn full_blake3_hash(path: &Path) -> Result<blake3::Hash, DedupError> {
    let mut file = std::fs::File::open(path)?;
    let mut hasher = blake3::Hasher::new();
    let mut buf = vec![0u8; 64 * 1024]; // 64KB buffer
    loop {
        let bytes_read = file.read(&mut buf)?;
        if bytes_read == 0 {
            break;
        }
        hasher.update(&buf[..bytes_read]);
    }
    Ok(hasher.finalize())
}

pub struct DedupStats {
    pub total_groups: u64,
    pub total_wasted: u64,
}

#[derive(Debug, thiserror::Error)]
pub enum DedupError {
    #[error("Database error: {0}")]
    Db(#[from] rusqlite::Error),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}
