//! Pretty file listing with metadata (eza replacement).
//!
//! Git status, icons, colors.

pub mod colors;
pub mod columns;
pub mod git;
pub mod icons;

use std::collections::HashMap;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use lscolors::LsColors;
use serde::{Deserialize, Serialize};

/// Errors that can occur during listing.
#[derive(Debug, thiserror::Error)]
pub enum ListError {
    /// An I/O error occurred.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

/// Result type for listing operations.
pub type Result<T> = std::result::Result<T, ListError>;

/// Sort field for directory listings.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SortField {
    /// Sort by name (directories first, then case-insensitive alphabetical).
    #[default]
    Name,
    /// Sort by file size (largest first).
    Size,
    /// Sort by last-modified time (newest first).
    Modified,
}

/// Options controlling how the listing is generated.
#[derive(Debug, Clone)]
pub struct ListOptions {
    /// Show long format with metadata columns.
    pub long: bool,
    /// Include hidden files (names starting with '.').
    pub all: bool,
    /// Show tree view.
    pub tree: bool,
    /// Maximum depth for tree view.
    pub level: usize,
    /// Sort field.
    pub sort: SortField,
    /// Show git status column.
    pub git: bool,
}

impl Default for ListOptions {
    fn default() -> Self {
        Self {
            long: false,
            all: false,
            tree: false,
            level: 3,
            sort: SortField::default(),
            git: false,
        }
    }
}

/// A single entry in a directory listing.
#[derive(Debug, Clone, Serialize)]
pub struct ListEntry {
    /// File or directory name.
    pub name: String,
    /// Full path.
    pub path: PathBuf,
    /// File size in bytes.
    pub size: u64,
    /// Last modified time as Unix timestamp.
    pub modified: i64,
    /// Whether this is a directory.
    pub is_dir: bool,
    /// Whether this is a symbolic link.
    pub is_symlink: bool,
    /// Permissions string like "drwxr-xr-x".
    pub permissions: String,
    /// Owner name.
    pub owner: String,
    /// Group name.
    pub group: String,
    /// Git status for this file, if available.
    pub git_status: Option<git::GitStatus>,
    /// Depth in tree (0 for top level).
    pub depth: u32,
}

/// List directory contents at `path` with the given options.
///
/// Returns a vector of `ListEntry` items sorted according to `opts.sort`.
/// When `opts.tree` is true, entries are returned in depth-first order with
/// the `depth` field set accordingly.
pub fn list(path: &Path, opts: &ListOptions) -> Result<Vec<ListEntry>> {
    let git_statuses = if opts.git {
        git::get_statuses(path)
    } else {
        None
    };

    let mut entries = if opts.tree {
        list_tree(path, opts, &git_statuses, 0)?
    } else {
        list_flat(path, opts, &git_statuses)?
    };

    if !opts.tree {
        sort_entries(&mut entries, opts.sort);
    }

    Ok(entries)
}

/// Format listing entries into displayable lines.
///
/// Returns a vector of formatted strings ready to print.
pub fn format_entries(entries: &[ListEntry], opts: &ListOptions) -> Vec<String> {
    let ls_colors = LsColors::from_env().unwrap_or_default();
    let mut lines = Vec::with_capacity(entries.len());

    for entry in entries {
        let colored_name = colors::colorize_with_fallback(
            &ls_colors,
            &entry.path,
            &entry.name,
            entry.is_dir,
            entry.is_symlink,
            columns::is_executable(&entry.path),
        );

        let tree_prefix = if opts.tree {
            tree_prefix_for(entry.depth)
        } else {
            String::new()
        };

        if opts.long {
            let git_col = if opts.git {
                let ch = entry
                    .git_status
                    .map(|s| s.as_char())
                    .unwrap_or(' ');
                format!(" {ch}")
            } else {
                String::new()
            };

            lines.push(format!(
                "{}{} {:>8} {:<8} {:>5} {:>12}{} {}{}",
                git_col,
                entry.permissions,
                entry.owner,
                entry.group,
                columns::format_size(entry.size),
                columns::format_date(entry.modified),
                "",
                tree_prefix,
                colored_name,
            ));
        } else {
            let git_col = if opts.git {
                let ch = entry
                    .git_status
                    .map(|s| s.as_char())
                    .unwrap_or(' ');
                format!("{ch} ")
            } else {
                String::new()
            };

            lines.push(format!("{}{}{}", git_col, tree_prefix, colored_name));
        }
    }

    lines
}

fn list_flat(
    path: &Path,
    opts: &ListOptions,
    git_statuses: &Option<HashMap<String, git::GitStatus>>,
) -> Result<Vec<ListEntry>> {
    let mut entries = Vec::new();
    for dir_entry in std::fs::read_dir(path)? {
        let dir_entry = dir_entry?;
        let name = dir_entry.file_name().to_string_lossy().into_owned();

        if !opts.all && name.starts_with('.') {
            continue;
        }

        if let Some(entry) = build_entry(&dir_entry.path(), &name, git_statuses, 0) {
            entries.push(entry);
        }
    }
    Ok(entries)
}

fn list_tree(
    path: &Path,
    opts: &ListOptions,
    git_statuses: &Option<HashMap<String, git::GitStatus>>,
    current_depth: u32,
) -> Result<Vec<ListEntry>> {
    let mut entries = Vec::new();

    let mut children: Vec<_> = std::fs::read_dir(path)?
        .filter_map(|e| e.ok())
        .collect();

    // Sort children by name for consistent tree output
    children.sort_by(|a, b| a.file_name().cmp(&b.file_name()));

    for dir_entry in children {
        let name = dir_entry.file_name().to_string_lossy().into_owned();

        if !opts.all && name.starts_with('.') {
            continue;
        }

        let entry_path = dir_entry.path();
        if let Some(entry) = build_entry(&entry_path, &name, git_statuses, current_depth) {
            let is_dir = entry.is_dir;
            entries.push(entry);

            if is_dir && (current_depth + 1) < opts.level as u32 {
                if let Ok(sub_entries) =
                    list_tree(&entry_path, opts, git_statuses, current_depth + 1)
                {
                    entries.extend(sub_entries);
                }
            }
        }
    }

    Ok(entries)
}

fn build_entry(
    path: &Path,
    name: &str,
    git_statuses: &Option<HashMap<String, git::GitStatus>>,
    depth: u32,
) -> Option<ListEntry> {
    // Use symlink_metadata to not follow symlinks
    let metadata = std::fs::symlink_metadata(path).ok()?;
    let is_symlink = metadata.is_symlink();

    // For symlinks, also get the target metadata for size etc.
    let target_metadata = if is_symlink {
        std::fs::metadata(path).ok()
    } else {
        None
    };
    let effective_meta = target_metadata.as_ref().unwrap_or(&metadata);

    let modified = effective_meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);

    let git_status = git::status_for_file(git_statuses, path);
    let git_status = if matches!(git_status, git::GitStatus::Clean) {
        None
    } else {
        Some(git_status)
    };

    let canonical = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());

    Some(ListEntry {
        name: name.to_string(),
        path: canonical,
        size: effective_meta.size(),
        modified,
        is_dir: effective_meta.is_dir(),
        is_symlink,
        permissions: columns::format_permissions(&metadata),
        owner: columns::get_owner(&metadata),
        group: columns::get_group(&metadata),
        git_status,
        depth,
    })
}

fn sort_entries(entries: &mut [ListEntry], sort: SortField) {
    match sort {
        SortField::Size => entries.sort_by(|a, b| b.size.cmp(&a.size)),
        SortField::Modified => entries.sort_by(|a, b| b.modified.cmp(&a.modified)),
        SortField::Name => entries.sort_by(|a, b| {
            // Directories first, then by name
            b.is_dir.cmp(&a.is_dir).then_with(|| {
                a.name
                    .to_lowercase()
                    .cmp(&b.name.to_lowercase())
            })
        }),
    }
}

fn tree_prefix_for(depth: u32) -> String {
    if depth == 0 {
        return String::new();
    }
    let mut prefix = String::new();
    for _ in 0..depth.saturating_sub(1) {
        prefix.push_str("  ");
    }
    prefix.push_str("  ");
    prefix
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_own_crate_directory_contains_cargo_toml() {
        let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        let opts = ListOptions::default();
        let entries = list(crate_dir, &opts).expect("listing should succeed");

        let names: Vec<&str> = entries.iter().map(|e| e.name.as_str()).collect();
        assert!(
            names.contains(&"Cargo.toml"),
            "Cargo.toml should appear in listing of crate dir, got: {:?}",
            names
        );
        assert!(
            names.contains(&"src"),
            "src directory should appear in listing, got: {:?}",
            names
        );
    }

    #[test]
    fn hidden_files_excluded_by_default() {
        let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        let opts = ListOptions {
            all: false,
            ..Default::default()
        };
        let entries = list(crate_dir, &opts).expect("listing should succeed");
        for entry in &entries {
            assert!(
                !entry.name.starts_with('.'),
                "hidden file {} should not appear without --all",
                entry.name
            );
        }
    }

    #[test]
    fn long_format_produces_output() {
        let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        let opts = ListOptions {
            long: true,
            ..Default::default()
        };
        let entries = list(crate_dir, &opts).expect("listing should succeed");
        let lines = format_entries(&entries, &opts);
        assert!(!lines.is_empty(), "should produce formatted lines");
        // Long lines should contain permission strings
        for line in &lines {
            assert!(
                line.contains("rwx") || line.contains("r--") || line.contains("r-x") || line.contains("rw-"),
                "long format line should contain permission chars: {line}"
            );
        }
    }

    #[test]
    fn tree_view_produces_nested_output() {
        let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        let opts = ListOptions {
            tree: true,
            level: 2,
            ..Default::default()
        };
        let entries = list(crate_dir, &opts).expect("listing should succeed");
        // Should have entries at depth > 0 (files inside src/)
        let has_nested = entries.iter().any(|e| e.depth > 0);
        assert!(has_nested, "tree view should include nested entries");
    }

    #[test]
    fn format_size_works() {
        assert_eq!(columns::format_size(0), "   -");
        assert_eq!(columns::format_size(1024), "1.0 KiB");
        assert_eq!(columns::format_size(1_048_576), "1.0 MiB");
    }
}
