# fs-listing Implementation

## Public API

```rust
// crates/listing/src/lib.rs
pub fn list(path: &Path, opts: &ListOptions) -> Result<Vec<ListEntry>>
pub fn format_entries(entries: &[ListEntry], opts: &ListOptions) -> Vec<String>

pub struct ListOptions { long, all, tree, level, sort, git }
pub struct ListEntry { name, path, size, modified, is_dir, is_symlink, permissions, owner, group, git_status, depth }

// crates/listing/src/git.rs
pub enum GitStatus { Modified, Added, Deleted, Untracked, Ignored, Clean }
pub fn get_statuses(path: &Path) -> Option<HashMap<String, GitStatus>>
pub fn status_for_file(statuses: &Option<HashMap<String, GitStatus>>, file_path: &Path) -> GitStatus

// crates/listing/src/columns.rs
pub fn format_permissions(metadata: &Metadata) -> String
pub fn format_size(bytes: u64) -> String
pub fn format_date(timestamp: i64) -> String
pub fn get_owner(metadata: &Metadata) -> String
pub fn get_group(metadata: &Metadata) -> String
pub fn is_executable(path: &Path) -> bool

// crates/listing/src/colors.rs
pub fn colorize(ls_colors: &LsColors, path: &Path, name: &str) -> String
pub fn colorize_with_fallback(ls_colors, path, name, is_dir, is_symlink, is_exec) -> String
```

## CLI Command

```
fs ls                      # grid of colored names
fs ls -l                   # long format with permissions, owner, group, size, date
fs ls -la                  # long format including hidden files
fs ls --tree               # tree view (default depth 3)
fs ls --tree --level 5     # tree view to depth 5
fs ls --sort size          # sort by size (also: name, modified)
fs ls --git                # add git status column
fs ls -l --git             # long format with git status
fs ls --json               # JSON output
```

## Tests

- `list_own_crate_directory_contains_cargo_toml` — lists the crate's own directory, verifies Cargo.toml and src appear
- `hidden_files_excluded_by_default` — ensures dotfiles are hidden without --all
- `long_format_produces_output` — verifies long format lines contain permission strings
- `tree_view_produces_nested_output` — verifies tree mode produces entries with depth > 0
- `format_size_works` — unit test for human-readable size formatting

## Status

DONE
