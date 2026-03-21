# Server Polish Results

## Status: PASS

`cargo check -p fs-server` compiles cleanly.

## Changes Made

### 1. Cleanup Endpoints

Added two new handlers in `routes.rs`:

- **`GET /api/cleanup/recommend?path=~`** -- calls `fs_cleanup::recommend()`, returns JSON array of `Recommendation` objects. Defaults path to `~`.
- **`GET /api/cleanup/dupes?path=.`** -- calls `fs_cleanup::find_duplicates()` with default `DupeOptions`, returns JSON array of `DuplicateGroup`. Defaults path to `.`.

Both use `spawn_blocking` via the existing `blocking()` helper.

Added `Serialize` derives to `DuplicateGroup`, `Recommendation`, and `RecommendationKind` in `crates/cleanup/src/lib.rs`. Added `serde` workspace dependency to `crates/cleanup/Cargo.toml`.

### 2. Listing Endpoint

- **`GET /api/ls?path=.&long=true&all=false&git=false`** -- calls `fs_listing::list()`, returns JSON array of `ListEntry`.

Added `Serialize` derive to `ListEntry` in `crates/listing/src/lib.rs` and `GitStatus` in `crates/listing/src/git.rs`. Added `serde` workspace dependency to `crates/listing/Cargo.toml`.

### 3. Preview Endpoint

- **`GET /api/cat?path=src/main.rs`** -- calls `fs_preview::highlight()` with default options, returns JSON array of `{line_number, content}`.

Added `Serialize` derive to `HighlightedLine` in `crates/preview/src/lib.rs`. Added `serde` workspace dependency to `crates/preview/Cargo.toml`. Added `fs-preview` as a dependency of `fs-server`.

### 4. Static File Serving / SPA Fallback

Already correctly implemented in `lib.rs`:
- `rust-embed` embeds `frontend/build/` at compile time.
- `static_handler` tries the exact path first, then falls back to `index.html` for SPA routing.
- If no frontend build exists, returns a helpful 404 message.
- Compiles cleanly (rust-embed handles missing directories gracefully).

### 5. Startup URL

Already prints `fs server listening on http://127.0.0.1:3141` to stderr via `eprintln!` (line 44 of `lib.rs`). No change needed.

### 6. Tilde Expansion

Added `expand_tilde()` helper using the `dirs` crate so that `path=~` in query params resolves to the user's home directory. Added `dirs` workspace dependency to `fs-server`.

## Files Modified

- `crates/cleanup/Cargo.toml` -- added `serde`
- `crates/cleanup/src/lib.rs` -- added `Serialize` derives + `use serde::Serialize`
- `crates/listing/Cargo.toml` -- added `serde`
- `crates/listing/src/lib.rs` -- added `Serialize` derive + `use serde::Serialize`
- `crates/listing/src/git.rs` -- added `serde::Serialize` derive to `GitStatus`
- `crates/preview/Cargo.toml` -- added `serde`
- `crates/preview/src/lib.rs` -- added `serde::Serialize` derive to `HighlightedLine`
- `crates/server/Cargo.toml` -- added `fs-preview`, `dirs`
- `crates/server/src/lib.rs` -- wired 4 new routes
- `crates/server/src/routes.rs` -- added handlers: `cleanup_recommend`, `cleanup_dupes`, `ls`, `cat`
