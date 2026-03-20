# Shared Type Contracts

All feature crates depend on `fs-core`. These types are defined in `crates/core/src/models.rs` and MUST be used by all crates for interoperability.

## FileEntry (already exists in core/src/models.rs)
```rust
pub struct FileEntry {
    pub id: Option<i64>,
    pub path: PathBuf,
    pub name: String,
    pub extension: Option<String>,
    pub size: u64,
    pub modified_at: i64,       // unix timestamp
    pub created_at: Option<i64>,
    pub is_dir: bool,
    pub is_symlink: bool,
    pub depth: u32,
    pub parent_path: Option<String>,
    pub category: Option<FileCategory>,
}
```

## FileCategory (already exists)
`Document | Image | Video | Audio | Code | Archive | Cache | Other`

## Output Convention
Every feature crate's main function returns a Result with either:
- An iterator of items (for streaming results)
- A struct (for aggregate data like DiskStats, SystemSnapshot)

CLI wraps these with output formatting (plain text or JSON via `--json`).

## Error Convention
Each crate defines its own error enum via `thiserror`. The CLI converts to `color_eyre::Report` at the boundary.

## Progress Convention
Long-running operations take a callback: `impl FnMut(ProgressUpdate)` where:
```rust
pub struct ProgressUpdate {
    pub message: String,
    pub current: u64,
    pub total: Option<u64>,
}
```

## Crate API Pattern
Each feature crate exposes ONE main public function:
- `fs_finder::find(query) -> impl Iterator<Item = FileEntry>`
- `fs_grep::search(query) -> impl Iterator<Item = GrepMatch>`
- `fs_usage::analyze(path, opts) -> DiskTree`
- `fs_listing::list(path, opts) -> Vec<ListEntry>`
- `fs_preview::highlight(path, opts) -> Vec<StyledLine>`
- `fs_system::snapshot() -> SystemSnapshot`
- `fs_procs::list(opts) -> Vec<ProcessInfo>`
- `fs_disks::mounts() -> Vec<MountInfo>`
- `fs_codestats::count(path) -> CodeReport`
- `fs_cleanup::find_duplicates(path, callback) -> Vec<DuplicateGroup>`
