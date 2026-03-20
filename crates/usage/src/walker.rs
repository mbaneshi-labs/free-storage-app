//! Parallel directory walker for size computation.
//!
//! Uses `jwalk` for parallel traversal and accumulates sizes per directory
//! into a `DiskTree`.

use crate::tree::DiskTree;
use crate::UsageOptions;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Walk the directory tree rooted at `root` and build a `DiskTree`.
///
/// Uses `jwalk::WalkDir` for parallelism. Hidden directories are skipped
/// unless `opts.include_hidden` is true.
pub fn walk(root: &Path, opts: &UsageOptions) -> DiskTree {
    let root = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());

    // Accumulate file sizes per directory.
    let mut dir_sizes: HashMap<PathBuf, u64> = HashMap::new();

    let walker = jwalk::WalkDir::new(&root)
        .skip_hidden(!opts.include_hidden)
        .parallelism(jwalk::Parallelism::RayonNewPool(
            rayon::current_num_threads(),
        ));

    for entry in walker {
        let entry = match entry {
            Ok(e) => e,
            Err(e) => {
                tracing::debug!("walk error: {e}");
                continue;
            }
        };

        let path = entry.path();

        // Only count file sizes (not directories themselves).
        if entry.file_type().is_file() {
            let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
            // Attribute this file's size to its parent directory.
            if let Some(parent) = path.parent() {
                *dir_sizes.entry(parent.to_path_buf()).or_default() += size;
            }
        }
    }

    // Build the tree bottom-up: propagate sizes from children to parents.
    build_tree(&root, &dir_sizes, opts.max_depth)
}

/// Build a `DiskTree` from the accumulated directory sizes.
fn build_tree(root: &Path, dir_sizes: &HashMap<PathBuf, u64>, max_depth: usize) -> DiskTree {
    // Collect all directories that are descendants of root.
    let mut all_dirs: Vec<&PathBuf> = dir_sizes.keys().collect();
    // Sort by path length (deepest first) so children are processed before parents.
    all_dirs.sort_by(|a, b| b.components().count().cmp(&a.components().count()));

    // Map from directory path -> DiskTree node (with propagated sizes).
    let mut tree_map: HashMap<PathBuf, DiskTree> = HashMap::new();

    for dir in &all_dirs {
        let own_size = dir_sizes.get(*dir).copied().unwrap_or(0);

        let name = dir
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| dir.to_string_lossy().into_owned());

        let mut node = tree_map.remove(*dir).unwrap_or_else(|| {
            DiskTree::new(name, dir.to_path_buf(), 0)
        });
        node.size += own_size;

        // Attach this node to its parent.
        if *dir != root {
            if let Some(parent) = dir.parent() {
                let parent_node = tree_map
                    .entry(parent.to_path_buf())
                    .or_insert_with(|| {
                        let pname = parent
                            .file_name()
                            .map(|n| n.to_string_lossy().into_owned())
                            .unwrap_or_else(|| parent.to_string_lossy().into_owned());
                        DiskTree::new(pname, parent.to_path_buf(), 0)
                    });
                parent_node.size += node.size;
                parent_node.children.push(node);
            }
        } else {
            // Put the root node back.
            tree_map.insert(dir.to_path_buf(), node);
        }
    }

    // Extract the root node.
    let mut root_node = tree_map.remove(root).unwrap_or_else(|| {
        let name = root
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| ".".to_string());
        DiskTree::new(name, root.to_path_buf(), 0)
    });

    root_node.sort_by_size();
    root_node.limit_depth(max_depth);
    root_node
}
