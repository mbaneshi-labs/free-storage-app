# Replace stringly-typed sort fields with proper enums

**Task:** Architecture Review item 4.2 -- replace raw `String` sort fields with type-safe enums.

## Changes

### 1. `crates/listing/src/lib.rs` -- New `SortField` enum

Added a public `SortField` enum with `Name`, `Size`, and `Modified` variants:

- Derives: `Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize`
- `#[default]` is `Name`
- `#[serde(rename_all = "lowercase")]` for clean JSON serialization
- `ListOptions.sort` changed from `String` to `SortField`
- `sort_entries()` now matches on enum variants instead of string literals -- no more silent fallthrough on invalid values

### 2. `crates/procs/src/filter.rs` -- Added `Serialize`/`Deserialize` to existing `SortField`

- Added `serde::{Deserialize, Serialize}` import
- Added `PartialEq, Eq, Serialize, Deserialize` derives and `#[serde(rename_all = "lowercase")]`
- The existing `from_str()` method is preserved for backward compatibility but is no longer used by CLI or server

### 3. `crates/cli/src/main.rs` -- `clap::ValueEnum` enums for CLI validation

Added two CLI-specific enums with `clap::ValueEnum` derive:

- `LsSortField` (Name, Size, Modified) with `From<LsSortField> for fs_listing::SortField`
- `PsSortField` (Cpu, Mem, Pid, Name) with `From<PsSortField> for fs_procs::filter::SortField`

Updated command definitions:
- `Ls { sort: String }` -> `Ls { sort: LsSortField }` with `#[arg(long, value_enum, default_value_t = LsSortField::Name)]`
- `Ps { sort: String }` -> `Ps { sort: PsSortField }` with `#[arg(long, value_enum, default_value_t = PsSortField::Cpu)]`

Invalid values now produce a clap error with the list of valid options, instead of silently falling through to a default.

### 4. `crates/cli/src/commands/ps.rs` -- Updated function signature

- `run(sort: String, ...)` -> `run(sort: fs_procs::filter::SortField, ...)`
- Removed `SortField::from_str(&sort)` call

### 5. `crates/server/src/routes.rs` -- Server uses enum directly

- `PsParams.sort` changed from `String` to `fs_procs::filter::SortField`
- Removed `default_sort()` helper (serde `#[default]` uses the enum's `Default` impl, which is `Cpu`)
- Invalid query param values now return a serde deserialization error instead of silently defaulting

### 6. `crates/tui/src/screens/files.rs` -- TUI uses enum

- `sort: "name".to_string()` -> `sort: fs_listing::SortField::Name`

## Verification

`cargo check` passes with zero warnings on all 16 crates.

## Files modified

- `/Users/bm/free-storage-app/crates/listing/src/lib.rs`
- `/Users/bm/free-storage-app/crates/procs/src/filter.rs`
- `/Users/bm/free-storage-app/crates/cli/src/main.rs`
- `/Users/bm/free-storage-app/crates/cli/src/commands/ps.rs`
- `/Users/bm/free-storage-app/crates/server/src/routes.rs`
- `/Users/bm/free-storage-app/crates/tui/src/screens/files.rs`
