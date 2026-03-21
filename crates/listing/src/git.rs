//! Git status integration for file listings.

use std::collections::HashMap;
use std::path::Path;

/// Git status for a single file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub enum GitStatus {
    /// File has been modified.
    Modified,
    /// File has been staged / added.
    Added,
    /// File has been deleted.
    Deleted,
    /// File is not tracked by git.
    Untracked,
    /// File is ignored by git.
    Ignored,
    /// File is clean (committed, no changes).
    Clean,
}

impl GitStatus {
    /// Short display character for this status.
    pub fn as_char(self) -> char {
        match self {
            Self::Modified => 'M',
            Self::Added => 'A',
            Self::Deleted => 'D',
            Self::Untracked => '?',
            Self::Ignored => '!',
            Self::Clean => ' ',
        }
    }
}

impl std::fmt::Display for GitStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_char())
    }
}

/// Discover the git repository containing `path` and return statuses for all
/// files in the working directory, keyed by their path relative to the repo workdir.
pub fn get_statuses(path: &Path) -> Option<HashMap<String, GitStatus>> {
    let repo = git2::Repository::discover(path).ok()?;
    let workdir = repo.workdir()?.to_path_buf();

    let statuses = repo
        .statuses(Some(
            git2::StatusOptions::new()
                .include_untracked(true)
                .recurse_untracked_dirs(true)
                .include_ignored(false),
        ))
        .ok()?;

    let mut map = HashMap::new();

    for entry in statuses.iter() {
        let Some(entry_path) = entry.path() else {
            continue;
        };
        let status = entry.status();
        let git_status = if status.intersects(
            git2::Status::INDEX_NEW | git2::Status::INDEX_MODIFIED | git2::Status::INDEX_RENAMED,
        ) {
            GitStatus::Added
        } else if status.intersects(git2::Status::INDEX_DELETED) {
            GitStatus::Deleted
        } else if status.intersects(git2::Status::WT_MODIFIED) {
            GitStatus::Modified
        } else if status.intersects(git2::Status::WT_DELETED) {
            GitStatus::Deleted
        } else if status.intersects(git2::Status::WT_NEW) {
            GitStatus::Untracked
        } else if status.intersects(git2::Status::IGNORED) {
            GitStatus::Ignored
        } else {
            GitStatus::Clean
        };

        // Store by the file name relative to workdir, and also store directory-level
        // statuses for convenience.
        let full_path = workdir.join(entry_path);
        let full_str = full_path.to_string_lossy().to_string();
        map.insert(full_str, git_status);
    }

    Some(map)
}

/// Look up the git status for a specific file path.
pub fn status_for_file(
    statuses: &Option<HashMap<String, GitStatus>>,
    file_path: &Path,
) -> GitStatus {
    let Some(map) = statuses else {
        return GitStatus::Clean;
    };

    let key = file_path.to_string_lossy().to_string();
    if let Some(&status) = map.get(&key) {
        return status;
    }

    // For directories, check if any child has a non-clean status.
    let prefix = if key.ends_with('/') {
        key.clone()
    } else {
        format!("{}/", key)
    };

    let mut found_any = false;
    for (k, v) in map {
        if k.starts_with(&prefix) {
            found_any = true;
            if *v != GitStatus::Clean {
                return *v;
            }
        }
    }

    if found_any {
        GitStatus::Clean
    } else {
        GitStatus::Clean
    }
}
