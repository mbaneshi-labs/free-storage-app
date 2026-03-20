//! Duplicate file detection using three-phase hashing.
//!
//! Phase 1: Walk directory, group files by size (skip unique sizes).
//! Phase 2: For each size group, hash first 16KB with xxh3 (skip unique hashes).
//! Phase 3: For remaining candidates, full blake3 hash to confirm duplicates.

use crate::{DupeOptions, DupeProgress, DuplicateGroup};
use rayon::prelude::*;
use std::collections::HashMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

const PARTIAL_HASH_SIZE: usize = 16 * 1024; // 16KB

/// Walk the directory and collect file paths with their sizes.
fn walk_files(root: &Path, opts: &DupeOptions) -> Vec<(PathBuf, u64)> {
    let mut files = Vec::new();
    let walker = jwalk::WalkDir::new(root)
        .skip_hidden(false)
        .follow_links(false);

    let walker = if let Some(depth) = opts.max_depth {
        walker.max_depth(depth)
    } else {
        walker
    };

    let exclude_set = if !opts.exclude_patterns.is_empty() {
        let mut builder = globset::GlobSetBuilder::new();
        for pat in &opts.exclude_patterns {
            if let Ok(glob) = globset::Glob::new(pat) {
                builder.add(glob);
            }
        }
        builder.build().ok()
    } else {
        None
    };

    for entry in walker {
        let Ok(entry) = entry else { continue };
        let path = entry.path();

        // Skip directories
        if entry.file_type().is_dir() {
            continue;
        }
        // Skip symlinks
        if entry.file_type().is_symlink() {
            continue;
        }

        // Check excludes
        if let Some(ref set) = exclude_set {
            if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                if set.is_match(name) {
                    continue;
                }
            }
            if let Some(s) = path.to_str() {
                if set.is_match(s) {
                    continue;
                }
            }
        }

        // Get file size
        let Ok(meta) = fs::metadata(&path) else { continue };
        let size = meta.len();

        if size < opts.min_size {
            continue;
        }

        files.push((path, size));
    }

    files
}

/// Compute xxh3 hash of the first 16KB of a file.
fn xxh3_partial(path: &Path) -> Option<u64> {
    let mut file = fs::File::open(path).ok()?;
    let mut buf = vec![0u8; PARTIAL_HASH_SIZE];
    let n = file.read(&mut buf).ok()?;
    buf.truncate(n);
    Some(xxhash_rust::xxh3::xxh3_64(&buf))
}

/// Compute full blake3 hash of a file.
fn blake3_full(path: &Path) -> Option<blake3::Hash> {
    let mut file = fs::File::open(path).ok()?;
    let mut hasher = blake3::Hasher::new();
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf).ok()?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Some(hasher.finalize())
}

/// Run the three-phase duplicate detection algorithm.
pub fn find_duplicates(
    root: &Path,
    opts: &DupeOptions,
    mut progress: impl FnMut(DupeProgress),
) -> Vec<DuplicateGroup> {
    // Phase 1: Group by size
    tracing::info!("Phase 1: Walking directory and grouping by size");
    let files = walk_files(root, opts);
    let total_files = files.len() as u64;

    progress(DupeProgress {
        phase: "sizing".to_string(),
        processed: 0,
        total: total_files,
    });

    let mut size_groups: HashMap<u64, Vec<PathBuf>> = HashMap::new();
    for (i, (path, size)) in files.into_iter().enumerate() {
        size_groups.entry(size).or_default().push(path);
        if (i + 1) % 1000 == 0 {
            progress(DupeProgress {
                phase: "sizing".to_string(),
                processed: (i + 1) as u64,
                total: total_files,
            });
        }
    }
    progress(DupeProgress {
        phase: "sizing".to_string(),
        processed: total_files,
        total: total_files,
    });

    // Keep only groups with 2+ files
    size_groups.retain(|_, paths| paths.len() >= 2);
    tracing::info!("{} size groups with potential duplicates", size_groups.len());

    // Phase 2: xxh3 partial hash
    let candidates: Vec<(u64, Vec<PathBuf>)> = size_groups.into_iter().collect();
    let total_phase2: u64 = candidates.iter().map(|(_, v)| v.len() as u64).sum();

    progress(DupeProgress {
        phase: "xxh3".to_string(),
        processed: 0,
        total: total_phase2,
    });

    // Collect all (size, path) pairs for parallel hashing
    let phase2_items: Vec<(u64, PathBuf)> = candidates
        .into_iter()
        .flat_map(|(size, paths)| paths.into_iter().map(move |p| (size, p)))
        .collect();

    let phase2_results: Vec<(u64, PathBuf, Option<u64>)> = phase2_items
        .into_par_iter()
        .map(|(size, path)| {
            let hash = xxh3_partial(&path);
            (size, path, hash)
        })
        .collect();

    progress(DupeProgress {
        phase: "xxh3".to_string(),
        processed: total_phase2,
        total: total_phase2,
    });

    // Group by (size, xxh3_hash)
    let mut xxh3_groups: HashMap<(u64, u64), Vec<PathBuf>> = HashMap::new();
    for (size, path, hash) in phase2_results {
        if let Some(h) = hash {
            xxh3_groups.entry((size, h)).or_default().push(path);
        }
    }
    xxh3_groups.retain(|_, paths| paths.len() >= 2);
    tracing::info!("{} xxh3 groups with potential duplicates", xxh3_groups.len());

    // Phase 3: Full blake3 hash
    let phase3_items: Vec<(u64, PathBuf)> = xxh3_groups
        .into_iter()
        .flat_map(|((size, _), paths)| paths.into_iter().map(move |p| (size, p)))
        .collect();

    let total_phase3 = phase3_items.len() as u64;
    progress(DupeProgress {
        phase: "blake3".to_string(),
        processed: 0,
        total: total_phase3,
    });

    let phase3_results: Vec<(u64, PathBuf, Option<blake3::Hash>)> = phase3_items
        .into_par_iter()
        .map(|(size, path)| {
            let hash = blake3_full(&path);
            (size, path, hash)
        })
        .collect();

    progress(DupeProgress {
        phase: "blake3".to_string(),
        processed: total_phase3,
        total: total_phase3,
    });

    // Group by (size, blake3_hash)
    let mut blake3_groups: HashMap<(u64, String), Vec<PathBuf>> = HashMap::new();
    for (size, path, hash) in phase3_results {
        if let Some(h) = hash {
            blake3_groups
                .entry((size, h.to_hex().to_string()))
                .or_default()
                .push(path);
        }
    }
    blake3_groups.retain(|_, paths| paths.len() >= 2);

    // Build result
    let mut groups: Vec<DuplicateGroup> = blake3_groups
        .into_iter()
        .map(|((file_size, hash), paths)| {
            let wasted_bytes = file_size * (paths.len() as u64 - 1);
            DuplicateGroup {
                hash,
                file_size,
                paths,
                wasted_bytes,
            }
        })
        .collect();

    // Sort by wasted space descending
    groups.sort_by(|a, b| b.wasted_bytes.cmp(&a.wasted_bytes));

    tracing::info!("Found {} duplicate groups", groups.len());
    groups
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn test_detect_duplicates() {
        let dir = tempfile::tempdir().unwrap();
        let content = b"hello world, this is duplicate content for testing purposes!";

        // Create 3 identical files
        for name in &["file1.txt", "file2.txt", "file3.txt"] {
            let path = dir.path().join(name);
            let mut f = fs::File::create(&path).unwrap();
            f.write_all(content).unwrap();
        }

        // Create a unique file
        let unique = dir.path().join("unique.txt");
        let mut f = fs::File::create(&unique).unwrap();
        f.write_all(b"this is unique content that differs").unwrap();

        let opts = DupeOptions {
            min_size: 1,
            max_depth: None,
            exclude_patterns: vec![],
        };

        let groups = find_duplicates(dir.path(), &opts, |_| {});

        assert_eq!(groups.len(), 1, "Should find exactly one duplicate group");
        assert_eq!(groups[0].paths.len(), 3, "Group should contain 3 files");
        assert_eq!(
            groups[0].wasted_bytes,
            content.len() as u64 * 2,
            "Wasted bytes = file_size * (count - 1)"
        );
    }

    #[test]
    fn test_min_size_filter() {
        let dir = tempfile::tempdir().unwrap();
        let content = b"hi";

        for name in &["a.txt", "b.txt"] {
            let path = dir.path().join(name);
            let mut f = fs::File::create(&path).unwrap();
            f.write_all(content).unwrap();
        }

        let opts = DupeOptions {
            min_size: 1000, // larger than our files
            max_depth: None,
            exclude_patterns: vec![],
        };

        let groups = find_duplicates(dir.path(), &opts, |_| {});
        assert!(groups.is_empty(), "Small files should be filtered out");
    }
}
