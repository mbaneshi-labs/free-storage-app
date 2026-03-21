//! Disk usage analysis (dust replacement).
//!
//! Parallel size computation with treemap data.

pub mod display;
pub mod tree;
pub mod walker;

use std::path::Path;
use tree::DiskTree;

/// Error type for usage analysis operations.
#[derive(Debug, thiserror::Error)]
pub enum UsageError {
    /// The target path does not exist or is not accessible.
    #[error("path not found or inaccessible: {0}")]
    PathNotFound(String),

    /// An I/O error occurred during traversal.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

/// Options controlling usage analysis behavior.
#[derive(Debug, Clone)]
pub struct UsageOptions {
    /// Maximum tree depth to report (0 = root only).
    pub max_depth: usize,
    /// Whether to include hidden files and directories.
    pub include_hidden: bool,
}

impl Default for UsageOptions {
    fn default() -> Self {
        Self {
            max_depth: 3,
            include_hidden: false,
        }
    }
}

/// Analyze disk usage for the given path and return a `DiskTree`.
///
/// Walks the directory tree in parallel using `jwalk` + `rayon`,
/// accumulates sizes per directory, and builds a hierarchical tree
/// sorted by size (largest first).
///
/// # Errors
///
/// Returns `UsageError::PathNotFound` if the path does not exist or
/// is not a directory.
#[must_use = "analysis results should not be discarded"]
pub fn analyze(path: &Path, opts: UsageOptions) -> Result<DiskTree, UsageError> {
    if !path.exists() {
        return Err(UsageError::PathNotFound(
            path.to_string_lossy().into_owned(),
        ));
    }
    if !path.is_dir() {
        return Err(UsageError::PathNotFound(format!(
            "{} is not a directory",
            path.display()
        )));
    }

    tracing::info!("analyzing disk usage for {}", path.display());

    let tree = walker::walk(path, &opts);

    tracing::info!(
        "analysis complete: {} total bytes",
        tree.size
    );

    Ok(tree)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn analyze_own_crate_directory() {
        // Analyze the crate's own directory — it must have some size.
        let crate_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let opts = UsageOptions {
            max_depth: 2,
            include_hidden: false,
        };
        let tree = analyze(&crate_dir, opts).expect("should analyze own crate dir");

        assert!(tree.size > 0, "total size should be > 0");
        assert!(
            !tree.name.is_empty(),
            "root node should have a name"
        );
    }

    #[test]
    fn analyze_nonexistent_path() {
        let path = PathBuf::from("/tmp/fs_usage_nonexistent_path_12345");
        let opts = UsageOptions::default();
        let result = analyze(&path, opts);
        assert!(result.is_err());
    }

    #[test]
    fn tree_sort_and_depth_limit() {
        let mut tree = crate::tree::DiskTree::new("root".into(), PathBuf::from("/"), 100);
        let child_a = crate::tree::DiskTree::new("a".into(), PathBuf::from("/a"), 30);
        let mut child_b = crate::tree::DiskTree::new("b".into(), PathBuf::from("/b"), 70);
        let grandchild = crate::tree::DiskTree::new("c".into(), PathBuf::from("/b/c"), 70);
        child_b.children.push(grandchild);
        tree.children.push(child_a);
        tree.children.push(child_b);

        tree.sort_by_size();
        assert_eq!(tree.children[0].name, "b"); // largest first

        tree.limit_depth(1);
        assert!(tree.children[0].children.is_empty()); // grandchild removed
    }

    #[test]
    fn display_format_produces_output() {
        let crate_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let opts = UsageOptions {
            max_depth: 1,
            include_hidden: false,
        };
        let tree = analyze(&crate_dir, opts).expect("should analyze");
        let output = crate::display::format_tree(&tree);
        assert!(!output.is_empty());
        assert!(output.contains('%'));
    }
}
