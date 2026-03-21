# Format Deduplication Results

## Summary

Extracted 9 independent byte-formatting functions into a single canonical implementation in `fs_core::format::human_bytes()`. All crates now use binary units (KiB, MiB, GiB, TiB) consistently.

## New File

- **`crates/core/src/format.rs`** -- Single `human_bytes(bytes: u64) -> String` function with 6 unit tests plus a doc test.

## Changes

| File | Old Function | Change |
|------|-------------|--------|
| `crates/core/src/lib.rs` | -- | Added `pub mod format;` |
| `crates/system/src/lib.rs` | `format_bytes` (pub) | Replaced with `pub use fs_core::format::human_bytes as format_bytes;` |
| `crates/cleanup/src/lib.rs` | `format_size` (pub) | Replaced with `pub use fs_core::format::human_bytes as format_size;` |
| `crates/cleanup/src/recommendations.rs` | `format_size` (private) | Replaced with `use fs_core::format::human_bytes as format_size;` |
| `crates/disks/src/display.rs` | `format_bytes` (private, used `ByteSize` crate) | Replaced with `use fs_core::format::human_bytes as format_bytes;`, removed `bytesize` import |
| `crates/usage/src/display.rs` | `format_size` (private, decimal units) | Replaced with `use fs_core::format::human_bytes as format_size;` |
| `crates/listing/src/columns.rs` | `format_size` (pub, abbreviated units) | Kept `pub fn` wrapper for zero-handling (`"   -"`), delegates to `human_bytes` for nonzero |
| `crates/procs/src/lib.rs` | `format_memory` (pub, compact format) | Replaced with `pub use fs_core::format::human_bytes as format_memory;` |
| `crates/tui/src/screens/usage.rs` | `format_size` (private, decimal units) | Replaced with `use fs_core::format::human_bytes as format_size;` |
| `crates/preview/src/header.rs` | `format_size` (private) | Replaced with `use fs_core::format::human_bytes as format_size;` |

## Test Updates

- `crates/procs/src/lib.rs` -- Updated `format_memory_works` assertions to match new binary unit output format
- `crates/listing/src/lib.rs` -- Updated `format_size_works` assertions to match new output format

## Unit Style Normalization

Previously inconsistent styles are now unified:

| Before | After |
|--------|-------|
| `GB/MB/KB` | `GiB/MiB/KiB` |
| `G/M/K` (no space) | `GiB/MiB/KiB` (with space) |
| `GiB/MiB` (bytesize crate) | `GiB/MiB/KiB/TiB` |
| Decimal (1000-based) | Binary (1024-based) |

## Verification

- `cargo check --workspace` -- clean, no warnings
- `cargo test --workspace` -- 86 tests passed, 0 failed (including 7 new tests in `fs_core::format`)
