# Security Fix: Path Traversal in Web API

**Status:** Complete
**Date:** 2026-03-21

## Problem

Every API endpoint accepting a `path` parameter passed it directly to feature crates without validation. Requests like `GET /api/cat?path=/etc/passwd` or `GET /api/ls?path=/` could serve arbitrary files and list the entire filesystem.

## Fix Applied

### 1. `validate_path` function added to `crates/server/src/routes.rs`

The function:
- Rejects paths containing `..` components (traversal) before canonicalization
- Canonicalizes the path (resolves symlinks and `.`)
- Checks the canonical path is within the user's home directory OR the current working directory
- Returns `403 Forbidden` with a JSON error message for rejected paths

### 2. All 8 path-accepting route handlers now call `validate_path`

| Endpoint | Status |
|----------|--------|
| `/api/find` | Protected |
| `/api/grep` | Protected |
| `/api/usage` | Protected |
| `/api/ls` | Protected |
| `/api/cat` | Protected |
| `/api/stats` | Protected |
| `/api/cleanup/recommend` | Protected |
| `/api/cleanup/dupes` | Protected |

Endpoints without path parameters (`/api/health`, `/api/disks`, `/api/system`, `/api/ps`) are unaffected.

### 3. Tests added

4 unit tests in `routes::tests`:
- `validate_path_rejects_etc_passwd` -- verifies `/etc/passwd` returns 403
- `validate_path_rejects_traversal` -- verifies `..` traversal returns 403
- `validate_path_accepts_home_subdir` -- verifies home directory is allowed
- `validate_path_rejects_root` -- verifies `/` returns 403

### 4. Verification

- `cargo check -p fs-server` -- passes (no new warnings)
- `cargo test -p fs-server --lib` -- 4/4 tests pass

## Files Modified

- `crates/server/src/routes.rs` -- added `validate_path`, applied to all route handlers, added tests
