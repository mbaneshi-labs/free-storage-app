# fs-disks Implementation

## Public API

```rust
/// Information about a single mounted filesystem.
pub struct MountInfo {
    pub name: String,
    pub mount_point: String,
    pub fs_type: String,
    pub total_bytes: u64,
    pub used_bytes: u64,
    pub available_bytes: u64,
    pub use_percent: f64,
    pub is_removable: bool,
}

/// Enumerate all mounted filesystems and return their information.
pub fn mounts() -> Result<Vec<MountInfo>, DisksError>;

/// Format a list of MountInfo as an aligned table with colored usage bars.
pub fn display::format_table(mounts: &[MountInfo]) -> String;
```

## CLI Command

```
# Plain text output (colored table with usage bars)
fs disks

# JSON output
fs disks --json
```

Example plain text output:
```
DEVICE      MOUNTED ON  TYPE    SIZE      USED     AVAIL  USE%  BAR                   REM
──────────────────────────────────────────────────────────────────────────────────────────
Macintosh   /           apfs   465.6 GB  230.1 GB 235.5 GB 49.4%  █████████░░░░░░░░░░░   no
```

## Tests

- `test_mounts_returns_at_least_one_with_positive_total` -- verifies that mounts() returns at least one entry with total_bytes > 0
- `test_mount_info_fields_consistent` -- verifies used + available = total and use_percent is in valid range for all mounts
- `test_format_table_empty` -- verifies empty input produces "No mounted filesystems found."
- `test_usage_bar_contains_ansi` -- verifies correct ANSI color codes for different usage levels (green/yellow/red)

## Status
DONE

`cargo check -p fs-disks` passes. Other crates (fs-finder, fs-usage) have pre-existing compilation errors unrelated to this work.
