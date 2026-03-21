# Integration Tests for CLI and Server

**Date:** 2026-03-21
**Status:** All 12 tests passing

---

## Summary

Added integration tests for both the CLI (`fs-tool`) and server (`fs-server`) crates, addressing issue 3.3 from the architecture review (zero test coverage in integration layers).

## Changes

### Server: extracted `api_router()` (structural change)

- **File:** `crates/server/src/lib.rs`
- Extracted route registration into `pub fn api_router() -> Router` so tests can drive the router directly without binding a TCP port.
- `run()` now calls `api_router()` and adds the static-file fallback.

### CLI integration tests (8 tests)

- **File:** `crates/cli/tests/cli_test.rs`
- **Dev-dependencies added:** `assert_cmd = "2"`, `predicates = "3"`

| Test | What it verifies |
|------|-----------------|
| `help_exits_0_and_contains_unified` | `fs --help` exits 0, stdout contains "Unified" |
| `version_exits_0_and_contains_version` | `fs --version` exits 0, stdout contains version string |
| `find_toml_in_crate_dir` | `fs find "*.toml" <crate_dir>` finds Cargo.toml |
| `grep_pub_fn_in_src` | `fs grep "pub fn" <src>` exits 0 (matches found) |
| `disks_exits_0` | `fs disks` exits 0 |
| `disks_json_is_valid` | `fs disks --json` produces a valid JSON array |
| `stats_contains_rust` | `fs stats <crate_dir>` output contains "Rust" |
| `completions_zsh_is_nonempty` | `fs completions zsh` exits 0 with non-empty output |

### Server integration tests (4 tests)

- **File:** `crates/server/tests/api_test.rs`
- **Dev-dependencies added:** `tower = "0.5"` (with `util` feature), `http-body-util = "0.1"`, `tokio` (with `full` feature)
- Uses `tower::ServiceExt::oneshot` to drive requests against the router in-process.

| Test | What it verifies |
|------|-----------------|
| `health_returns_ok` | GET /api/health returns 200 with `{"status":"ok"}` |
| `disks_returns_json_array` | GET /api/disks returns 200 with a JSON array |
| `system_returns_200` | GET /api/system returns 200 with snapshot fields |
| `find_rs_files_in_crate_dir` | GET /api/find?pattern=*.rs&path=<crate_dir> returns non-empty JSON array |

## Test output

```
$ cargo test -p fs-tool --tests
running 8 tests ... ok. 8 passed

$ cargo test -p fs-server --tests
running 4 tests (unit) ... ok. 4 passed
running 4 tests (integration) ... ok. 4 passed
```
