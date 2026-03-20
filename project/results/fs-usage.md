# fs-usage Implementation

## Public API

```rust
// crates/usage/src/lib.rs
pub fn analyze(path: &Path, opts: UsageOptions) -> Result<DiskTree, UsageError>;

pub struct UsageOptions {
    pub max_depth: usize,
    pub include_hidden: bool,
}

pub enum UsageError {
    PathNotFound(String),
    Io(std::io::Error),
}

// crates/usage/src/tree.rs
pub struct DiskTree {
    pub name: String,
    pub path: PathBuf,
    pub size: u64,
    pub children: Vec<DiskTree>,
}
impl DiskTree {
    pub fn new(name: String, path: PathBuf, size: u64) -> Self;
    pub fn sort_by_size(&mut self);
    pub fn limit_depth(&mut self, max_depth: usize);
}

// crates/usage/src/display.rs
pub fn format_tree(tree: &DiskTree) -> String;

// crates/usage/src/walker.rs
pub fn walk(root: &Path, opts: &UsageOptions) -> DiskTree;
```

## CLI Command

```sh
# Analyze current directory (default depth 3)
fs usage

# Analyze specific path with depth limit
fs usage /home/user/projects -d 2
```

Example output:
```
  2.1 MB ├── src              ████████████████████████████████  45%
  1.3 MB ├── target           ████████████████████             28%
  800 KB ├── docs             ████████████                     17%
  4.6 MB ┌─┴ .                ████████████████████████████████████████ 100%
```

## Tests

- `analyze_own_crate_directory` — analyzes the crate's own directory, verifies total size > 0 and root has a name
- `analyze_nonexistent_path` — verifies error on missing path
- `tree_sort_and_depth_limit` — verifies sort_by_size puts largest first, limit_depth removes grandchildren
- `display_format_produces_output` — verifies format_tree produces non-empty output with percentages

## Status
DONE
