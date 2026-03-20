# Server API Routes - Result

## Status: COMPLETE

`cargo check -p fs-server` passes with zero errors and zero warnings.

## What was done

### 1. Created `crates/server/src/state.rs`
- `AppState` struct (empty for now, placeholder for DB pool).

### 2. Expanded `crates/server/src/routes.rs`
Added 7 new route handler functions (keeping the existing health check):

| Endpoint | Handler | Feature Crate Call | Notes |
|---|---|---|---|
| `GET /api/health` | `health()` | n/a | Kept as-is |
| `GET /api/disks` | `disks()` | `fs_disks::mounts()` | Returns `Vec<MountInfo>` |
| `GET /api/system` | `system()` | `fs_system::snapshot()` | Uses `spawn_blocking` for CPU sleep |
| `GET /api/ps?sort=cpu` | `ps()` | `fs_procs::list()` | Query param: `sort` (cpu/mem/pid/name) |
| `GET /api/stats?path=.` | `stats()` | `fs_codestats::count()` | Returns `CodeReport` |
| `GET /api/find?pattern=*.rs&path=.` | `find()` | `fs_finder::find()` | Query params: pattern, path, type, extension, max_depth, hidden |
| `GET /api/usage?path=.&depth=3` | `usage()` | `fs_usage::analyze()` | Query params: path, depth |
| `GET /api/grep?pattern=todo&path=.` | `grep()` | `fs_grep::search()` | Query params: pattern, path |

All handlers use a shared `blocking()` helper that wraps sync calls in `tokio::task::spawn_blocking` and maps errors to HTTP 500 with JSON `{ "error": "..." }`.

### 3. Added CORS middleware
- `tower_http::cors::CorsLayer::permissive()` applied to the router for dev mode.

### 4. Added `Serialize` derives to feature crate types

Added `serde` workspace dependency and `#[derive(Serialize)]` to:

| Crate | Types | Cargo.toml changed |
|---|---|---|
| `fs-system` | `SystemSnapshot`, `ProcessEntry`, `LoadAverage`, `CpuInfo`, `CpuCoreInfo`, `MemoryInfo`, `NetworkInfo`, `NetworkInterfaceInfo` | Yes (`serde.workspace = true`) |
| `fs-procs` | `ProcessInfo` | Yes |
| `fs-finder` | `FindResult` | Yes |
| `fs-usage` | `DiskTree` | Yes |
| `fs-grep` | `GrepMatch`, new `MatchRange` type | Yes |

**Note on `fs-grep`:** `GrepMatch.match_ranges` was `Vec<Range<usize>>`, but `Range` does not implement `Serialize`. Introduced a `MatchRange { start, end }` struct with `Serialize` and `From` impls to replace it. Updated `searcher.rs`, `printer.rs`, and all tests accordingly.

Types that already had `Serialize`: `MountInfo` (fs-disks), `CodeReport`/`LanguageStats` (fs-codestats), `FileEntry`/`FileCategory` (fs-core).

### 5. Updated `crates/server/src/lib.rs`
- Registered all 8 routes on the router.
- Added `CorsLayer::permissive()`.
- Declared `mod routes` and `pub mod state`.

## Files modified
- `crates/server/src/lib.rs` - Router with all routes + CORS
- `crates/server/src/routes.rs` - All handler functions
- `crates/server/src/state.rs` - New file, AppState
- `crates/system/Cargo.toml` - Added serde dep
- `crates/system/src/lib.rs` - Serialize on 3 types
- `crates/system/src/cpu.rs` - Serialize on CpuInfo, CpuCoreInfo
- `crates/system/src/memory.rs` - Serialize on MemoryInfo
- `crates/system/src/network.rs` - Serialize on NetworkInfo, NetworkInterfaceInfo
- `crates/procs/Cargo.toml` - Added serde dep
- `crates/procs/src/process.rs` - Serialize on ProcessInfo
- `crates/finder/Cargo.toml` - Added serde dep
- `crates/finder/src/lib.rs` - Serialize on FindResult
- `crates/usage/Cargo.toml` - Added serde dep
- `crates/usage/src/tree.rs` - Serialize on DiskTree
- `crates/grep/Cargo.toml` - Added serde dep
- `crates/grep/src/lib.rs` - Serialize on GrepMatch, new MatchRange type
- `crates/grep/src/searcher.rs` - Updated to use MatchRange
- `crates/grep/src/printer.rs` - Updated to use MatchRange
