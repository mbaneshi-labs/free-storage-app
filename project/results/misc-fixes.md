# Miscellaneous Architecture Review Fixes

## Task 1: Removed unsafe `set_var` (section 3.4)

**File:** `crates/cli/src/main.rs`

Replaced the `unsafe { std::env::set_var("NO_COLOR", "1") }` call with a safe
alternative. The new approach checks `std::env::args()` for `--no-color` and
`std::env::var_os("NO_COLOR")` *before* parsing CLI args, then branches on
whether to install `color_eyre` with its default color settings or with colors
suppressed via `HookBuilder`. This eliminates the `unsafe` block entirely.

## Task 2: Replaced `unwrap()` in server (section 3.5)

**File:** `crates/server/src/lib.rs`

All three `.unwrap()` calls in `static_handler` (lines 69, 78, 86) replaced
with `.unwrap_or_else(|_| Response::new(Body::from("...")))` so that a
response-builder failure returns a plain-text error response instead of
panicking the async handler.

## Task 3: Populated core error module (section 4.8)

**File:** `crates/core/src/error.rs`

Added a unified `FsError` enum with four variants:
- `Io(std::io::Error)` -- standard I/O errors
- `Database(String)` -- SQLite / db layer errors
- `Feature(String)` -- wrapped feature-crate errors
- `Config(String)` -- configuration / path errors

Includes `Display`, `Error`, and `From<std::io::Error>` implementations,
plus a `pub type Result<T> = std::result::Result<T, FsError>` alias.

## Task 4: Added `#[must_use]` annotations (section 4.7)

Added `#[must_use]` with descriptive messages to:
- `fs_core::db::open()` in `crates/core/src/db.rs`
- `fs_finder::find()` in `crates/finder/src/lib.rs`
- `fs_grep::search()` in `crates/grep/src/lib.rs`
- `fs_usage::analyze()` in `crates/usage/src/lib.rs`

## Verification

`cargo check` passes for all 16 workspace crates (only pre-existing warning:
unused `serde` imports in `fs-procs::filter`).
