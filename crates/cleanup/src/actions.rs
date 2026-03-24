//! Cleanup actions: delete, move, copy, mkdir, rename.
//!
//! All destructive actions default to trash-based deletion (recoverable).
//! An [`ActionRecord`] is returned for each operation to support undo/logging.

use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;
use tracing::info;

use crate::{CleanupError, DuplicateGroup, Result};

/// Strategy for resolving a duplicate group.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum KeepStrategy {
    /// Keep the file with the newest modification time.
    Newest,
    /// Keep the file with the oldest modification time.
    Oldest,
    /// Keep the first file in the list (alphabetical by path).
    First,
}

/// A record of a completed action, for undo support and logging.
#[derive(Debug, Clone, Serialize)]
pub struct ActionRecord {
    /// What kind of action was performed.
    pub kind: ActionKind,
    /// Paths affected by this action.
    pub paths: Vec<PathBuf>,
    /// Total bytes freed or affected.
    pub bytes_affected: u64,
}

/// The kind of action that was performed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum ActionKind {
    /// Moved to system trash (recoverable).
    Trash,
    /// Permanently deleted (not recoverable).
    PermanentDelete,
    /// Moved/renamed.
    Move,
    /// Copied.
    Copy,
    /// Created directory.
    Mkdir,
}

/// Move files to the system trash (recoverable).
///
/// Uses the OS trash mechanism (Finder Trash on macOS, freedesktop on Linux).
/// Returns the number of bytes freed and which paths were trashed.
pub fn trash_paths(paths: &[PathBuf]) -> Result<ActionRecord> {
    let mut bytes_freed = 0u64;

    for path in paths {
        if !path.exists() {
            return Err(CleanupError::PathNotFound(path.clone()));
        }
        bytes_freed += path_size(path);
    }

    for path in paths {
        info!(path = %path.display(), "trashing");
        trash::delete(path).map_err(|e| {
            CleanupError::Io(std::io::Error::new(std::io::ErrorKind::Other, e.to_string()))
        })?;
    }

    Ok(ActionRecord {
        kind: ActionKind::Trash,
        paths: paths.to_vec(),
        bytes_affected: bytes_freed,
    })
}

/// Permanently delete files (not recoverable).
///
/// Prefer [`trash_paths`] for safety. This is for cases where the user
/// explicitly requests permanent deletion.
pub fn delete_permanent(paths: &[PathBuf]) -> Result<ActionRecord> {
    let mut bytes_freed = 0u64;

    for path in paths {
        if !path.exists() {
            return Err(CleanupError::PathNotFound(path.clone()));
        }
        bytes_freed += path_size(path);
    }

    for path in paths {
        info!(path = %path.display(), "permanently deleting");
        if path.is_dir() {
            fs::remove_dir_all(path)?;
        } else {
            fs::remove_file(path)?;
        }
    }

    Ok(ActionRecord {
        kind: ActionKind::PermanentDelete,
        paths: paths.to_vec(),
        bytes_affected: bytes_freed,
    })
}

/// Resolve a duplicate group by keeping one file and trashing the rest.
///
/// Returns an [`ActionRecord`] describing what was removed.
pub fn resolve_duplicates(group: &DuplicateGroup, strategy: KeepStrategy) -> Result<ActionRecord> {
    if group.paths.len() < 2 {
        return Ok(ActionRecord {
            kind: ActionKind::Trash,
            paths: vec![],
            bytes_affected: 0,
        });
    }

    let keep_idx = pick_keeper(&group.paths, strategy);
    let to_remove: Vec<PathBuf> = group
        .paths
        .iter()
        .enumerate()
        .filter(|(i, _)| *i != keep_idx)
        .map(|(_, p)| p.clone())
        .collect();

    trash_paths(&to_remove)
}

/// Move or rename a file/directory.
pub fn move_path(src: &Path, dst: &Path) -> Result<ActionRecord> {
    if !src.exists() {
        return Err(CleanupError::PathNotFound(src.to_path_buf()));
    }
    let size = path_size(src);

    // If dst is a directory, move src into it.
    let final_dst = if dst.is_dir() {
        dst.join(src.file_name().unwrap_or_default())
    } else {
        dst.to_path_buf()
    };

    info!(src = %src.display(), dst = %final_dst.display(), "moving");
    if fs::rename(src, &final_dst).is_err() {
        // Cross-device move: copy then delete.
        copy_recursive(src, &final_dst)?;
        if src.is_dir() {
            fs::remove_dir_all(src)?;
        } else {
            fs::remove_file(src)?;
        }
    }

    Ok(ActionRecord {
        kind: ActionKind::Move,
        paths: vec![src.to_path_buf(), final_dst],
        bytes_affected: size,
    })
}

/// Copy a file or directory.
pub fn copy_path(src: &Path, dst: &Path) -> Result<ActionRecord> {
    if !src.exists() {
        return Err(CleanupError::PathNotFound(src.to_path_buf()));
    }
    let size = path_size(src);

    let final_dst = if dst.is_dir() {
        dst.join(src.file_name().unwrap_or_default())
    } else {
        dst.to_path_buf()
    };

    info!(src = %src.display(), dst = %final_dst.display(), "copying");
    copy_recursive(src, &final_dst)?;

    Ok(ActionRecord {
        kind: ActionKind::Copy,
        paths: vec![src.to_path_buf(), final_dst],
        bytes_affected: size,
    })
}

/// Create a directory (and parent directories if needed).
pub fn mkdir(path: &Path) -> Result<ActionRecord> {
    info!(path = %path.display(), "creating directory");
    fs::create_dir_all(path)?;

    Ok(ActionRecord {
        kind: ActionKind::Mkdir,
        paths: vec![path.to_path_buf()],
        bytes_affected: 0,
    })
}

// ---------------------------------------------------------------------------
// Internal helpers
// ---------------------------------------------------------------------------

/// Get total size of a path (file size or recursive dir size).
fn path_size(path: &Path) -> u64 {
    if path.is_file() {
        path.metadata().map(|m| m.len()).unwrap_or(0)
    } else if path.is_dir() {
        jwalk::WalkDir::new(path)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_file())
            .map(|e| e.metadata().map(|m| m.len()).unwrap_or(0))
            .sum()
    } else {
        0
    }
}

/// Pick the index of the file to keep from a duplicate group.
fn pick_keeper(paths: &[PathBuf], strategy: KeepStrategy) -> usize {
    match strategy {
        KeepStrategy::First => 0,
        KeepStrategy::Newest => paths
            .iter()
            .enumerate()
            .max_by_key(|(_, p)| {
                p.metadata()
                    .and_then(|m| m.modified())
                    .unwrap_or(std::time::SystemTime::UNIX_EPOCH)
            })
            .map(|(i, _)| i)
            .unwrap_or(0),
        KeepStrategy::Oldest => paths
            .iter()
            .enumerate()
            .min_by_key(|(_, p)| {
                p.metadata()
                    .and_then(|m| m.modified())
                    .unwrap_or(std::time::SystemTime::UNIX_EPOCH)
            })
            .map(|(i, _)| i)
            .unwrap_or(0),
    }
}

/// Recursively copy a file or directory.
fn copy_recursive(src: &Path, dst: &Path) -> Result<()> {
    if src.is_file() {
        if let Some(parent) = dst.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::copy(src, dst)?;
    } else if src.is_dir() {
        fs::create_dir_all(dst)?;
        for entry in fs::read_dir(src)? {
            let entry = entry?;
            let src_child = entry.path();
            let dst_child = dst.join(entry.file_name());
            copy_recursive(&src_child, &dst_child)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mkdir_and_cleanup() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("a/b/c");
        let record = mkdir(&dir).unwrap();
        assert_eq!(record.kind, ActionKind::Mkdir);
        assert!(dir.exists());
    }

    #[test]
    fn test_copy_file() {
        let tmp = tempfile::tempdir().unwrap();
        let src = tmp.path().join("hello.txt");
        fs::write(&src, "hello world").unwrap();

        let dst = tmp.path().join("copy.txt");
        let record = copy_path(&src, &dst).unwrap();
        assert_eq!(record.kind, ActionKind::Copy);
        assert!(dst.exists());
        assert_eq!(fs::read_to_string(&dst).unwrap(), "hello world");
    }

    #[test]
    fn test_move_file() {
        let tmp = tempfile::tempdir().unwrap();
        let src = tmp.path().join("original.txt");
        fs::write(&src, "data").unwrap();

        let dst = tmp.path().join("moved.txt");
        let record = move_path(&src, &dst).unwrap();
        assert_eq!(record.kind, ActionKind::Move);
        assert!(!src.exists());
        assert!(dst.exists());
    }

    #[test]
    fn test_copy_directory() {
        let tmp = tempfile::tempdir().unwrap();
        let src_dir = tmp.path().join("src_dir");
        fs::create_dir_all(src_dir.join("sub")).unwrap();
        fs::write(src_dir.join("a.txt"), "a").unwrap();
        fs::write(src_dir.join("sub/b.txt"), "b").unwrap();

        let dst_dir = tmp.path().join("dst_dir");
        let record = copy_path(&src_dir, &dst_dir).unwrap();
        assert_eq!(record.kind, ActionKind::Copy);
        assert!(dst_dir.join("a.txt").exists());
        assert!(dst_dir.join("sub/b.txt").exists());
    }

    #[test]
    fn test_permanent_delete() {
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("delete_me.txt");
        fs::write(&file, "bye").unwrap();

        let record = delete_permanent(&[file.clone()]).unwrap();
        assert_eq!(record.kind, ActionKind::PermanentDelete);
        assert!(!file.exists());
    }

    #[test]
    fn test_move_not_found() {
        let result = move_path(Path::new("/nonexistent_12345"), Path::new("/tmp/dst"));
        assert!(result.is_err());
    }

    #[test]
    fn test_pick_keeper_first() {
        let paths = vec![PathBuf::from("/a"), PathBuf::from("/b")];
        assert_eq!(pick_keeper(&paths, KeepStrategy::First), 0);
    }
}
