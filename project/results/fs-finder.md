# fs-finder Implementation

## Public API
- `pub fn find(query: FindQuery) -> Result<Vec<FindResult>, FinderError>` — main entry point, walks directory tree in parallel and applies filters
- `pub struct FindQuery` — query config: pattern, path, file_type, extension, max_depth, hidden, no_ignore
- `pub struct FindResult` — result: path, depth, is_dir, is_symlink
- `pub enum FileType` — Any, File, Dir, Symlink (with `from_str_code` for CLI parsing)
- `pub enum FinderError` — Pattern(String), Io(std::io::Error)
- `pub mod walker` — parallel directory walking via `ignore::WalkBuilder::build_parallel()`
- `pub mod filter` — pattern matching (auto-detect regex vs glob), type filter, extension filter

## CLI Command
```
# Find all Rust files
fs find "*.rs" /path/to/project

# Find directories only
fs find --type d /path/to/project

# Find by extension with max depth
fs find --extension py --max-depth 3 src/

# Include hidden files
fs find --hidden .gitignore /path/to/project

# JSON output
fs find "*.rs" --json
```

## Tests
- `find_rs_files_in_own_crate` — finds *.rs files in the finder crate directory, verifies lib.rs, walker.rs, filter.rs are present
- `find_with_extension_filter` — finds files with .toml extension, verifies Cargo.toml is found
- `find_directories_only` — finds directories only, verifies all results are dirs and src/ is present
- `filter::tests::test_glob_pattern` — verifies glob matching (*.rs matches lib.rs)
- `filter::tests::test_regex_pattern` — verifies regex matching (^lib\.(rs|py)$)
- `filter::tests::test_substring_pattern` — verifies plain text becomes substring glob

## Status
DONE
