//! Tree structure for hierarchical disk usage data.

use serde::Serialize;
use std::path::PathBuf;

/// A node in the disk usage tree.
///
/// Each node represents a directory (or the root) and holds
/// its aggregate size plus its children sorted by size.
#[derive(Debug, Clone, Serialize)]
pub struct DiskTree {
    /// Display name (directory or file basename).
    pub name: String,
    /// Absolute path to this entry.
    pub path: PathBuf,
    /// Total size in bytes (includes all descendants).
    pub size: u64,
    /// Child entries (subdirectories).
    pub children: Vec<DiskTree>,
}

impl DiskTree {
    /// Create a new `DiskTree` node.
    pub fn new(name: String, path: PathBuf, size: u64) -> Self {
        Self {
            name,
            path,
            size,
            children: Vec::new(),
        }
    }

    /// Sort children by size (largest first), recursively.
    pub fn sort_by_size(&mut self) {
        self.children.sort_by(|a, b| b.size.cmp(&a.size));
        for child in &mut self.children {
            child.sort_by_size();
        }
    }

    /// Truncate the tree to a maximum depth.
    ///
    /// Depth 0 means only the root node (no children).
    /// Depth 1 means root + immediate children, etc.
    pub fn limit_depth(&mut self, max_depth: usize) {
        if max_depth == 0 {
            self.children.clear();
        } else {
            for child in &mut self.children {
                child.limit_depth(max_depth - 1);
            }
        }
    }
}
