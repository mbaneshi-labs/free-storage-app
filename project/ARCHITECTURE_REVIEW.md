# Architecture Review: `fs` v0.1.0

**Reviewer:** Claude Opus 4.6 (automated analysis)
**Date:** 2026-03-21
**Scope:** All 16 crates, ~6,000 lines of Rust across ~80 source files

---

## 1. Executive Summary

For a project built in a single session by 28 parallel AI agents, `fs` is remarkably coherent. The layered architecture (core -> feature crates -> CLI/TUI/server) is sound, error handling is mostly consistent, and the feature crates are genuinely "deep modules" with small public APIs hiding meaningful implementations. However, the parallel-agent development model has introduced significant code duplication (seven independent `format_size`/`format_bytes` functions), inconsistent type safety (stringly-typed sort fields, raw `i64` timestamps), zero tests in the entire integration layer (CLI, TUI, server, daemon = 0 tests combined), and a security-relevant path traversal risk in the web API. These are the issues that matter for v0.2.

---

## 2. Strengths

- **Clean layered architecture.** The core -> feature crate -> integration layer separation is well-enforced. Feature crates depend on `fs-core` and nothing else; integration crates (CLI, TUI, server) compose feature crates without leaking abstractions.
- **Deep modules.** Most feature crates expose 1-3 public functions with rich internal implementations. `fs-finder` exposes `find()`, `fs-grep` exposes `search()`, `fs-usage` exposes `analyze()`, `fs-cleanup` exposes `find_duplicates()` and `recommend()`. This is textbook "deep module" design.
- **Consistent error handling pattern.** 11 of 16 crates use `thiserror` with crate-specific error enums. Error variants are informative (not just `String` wrappers).
- **Good use of the Rust ecosystem.** Leveraging `ignore` for gitignore-aware walking, `grep-searcher` for the grep engine, `nucleo-matcher` for fuzzy matching, and `sysinfo` for system info avoids reinventing wheels.
- **Workspace dependency management.** All shared dependencies are declared in the workspace `Cargo.toml` with `.workspace = true` in member crates, preventing version drift.
- **Feature crate tests.** 53 tests across the feature crates cover the core happy paths. The `finder`, `grep`, `usage`, `procs`, `disks`, `cleanup`, `listing`, `preview`, and `codestats` crates all have meaningful test coverage.
- **Blocking helper in server.** The `blocking()` helper in `routes.rs` correctly wraps sync feature-crate calls in `spawn_blocking`, preventing blocking the tokio runtime.
- **Release profile.** LTO + single codegen unit + strip produces a lean 9.4 MB binary for a tool that replaces 11 separate binaries.

---

## 3. Critical Issues

These should be fixed before v0.2.

### 3.1. Path traversal in web API (SECURITY)

**Files:** `crates/server/src/routes.rs:106`, `routes.rs:134`, `routes.rs:169`, `routes.rs:304`

Every API endpoint that accepts a `path` parameter passes it directly to feature crates without validation. A request to `GET /api/ls?path=/etc/shadow` or `GET /api/cat?path=/etc/passwd` will happily serve arbitrary files. The `expand_tilde` function (line 221) expands `~` but does not restrict traversal.

**Fix:** Add a path validation layer that either (a) restricts paths to a configured allowlist of roots, or (b) resolves and checks that the canonical path is within an allowed directory. Apply this before any feature-crate call in every route handler.

### 3.2. `std::thread::sleep` in sync functions called from async server

**Files:** `crates/system/src/lib.rs:83`, `crates/procs/src/lib.rs:47`

`snapshot()` sleeps for `MINIMUM_CPU_UPDATE_INTERVAL` (200ms+) and `procs::list()` sleeps for 200ms. These are called from the server via `spawn_blocking`, which is correct, but each request holds a blocking thread for 200-400ms. Under load, this will exhaust the tokio blocking thread pool (default 512 threads).

**Fix:** For the server use case, consider a shared `System` instance refreshed on a timer (e.g., every 1-2 seconds) rather than per-request. The TUI already effectively does this via its tick loop.

### 3.3. Zero test coverage in integration layers

**Files:** All files in `crates/cli/`, `crates/tui/`, `crates/server/`, `crates/daemon/`

The CLI (829 lines), TUI (22 files), server (3 files), and daemon (5 files) have exactly **zero** tests. The 830-line `main.rs` with its 18-command match block is entirely untested. Any refactoring here is flying blind.

**Fix:** Add at minimum: (a) CLI integration tests that run the binary and check exit codes + stdout for each command, (b) server integration tests using `axum::test` that exercise each API endpoint, (c) TUI snapshot tests using ratatui's `TestBackend`.

### 3.4. `unsafe { std::env::set_var }` is unsound on Rust 2024

**File:** `crates/cli/src/main.rs:301`

`set_var` is marked unsafe in Rust 2024 edition. The comment claims safety because "no threads are spawned yet," but this is fragile -- any future change that moves initialization earlier (e.g., tracing subscriber with async) could introduce UB. Furthermore, `set_var` affects the entire process and may interfere with library code that reads `NO_COLOR`.

**Fix:** Replace with a `ColorChoice` enum threaded through the output layer, or set `NO_COLOR` before the binary starts (e.g., via a shell wrapper or clap's built-in color control).

### 3.5. `unwrap()` on `Response::builder()` in server

**File:** `crates/server/src/lib.rs:63`, `lib.rs:72`, `lib.rs:80`

Three `.unwrap()` calls on `Response::builder()...body()` in `static_handler`. While these are unlikely to fail in practice (the builder is infallible with valid inputs), a panic in an async handler crashes the entire server.

**Fix:** Replace with `.expect("static response construction")` at minimum, or use `?` with a proper error type.

---

## 4. Improvements

Ordered by impact.

### 4.1. Extract shared `format_size` to `fs-core` (HIGH)

**Seven independent implementations** of byte-size formatting exist:

| Location | Function | Unit Style |
|----------|----------|-----------|
| `crates/system/src/lib.rs:137` | `format_bytes` | TiB/GiB/MiB/KiB |
| `crates/cleanup/src/lib.rs:122` | `format_size` | GB/MB/KB |
| `crates/cleanup/src/recommendations.rs:119` | `format_size` | GB/MB/KB |
| `crates/disks/src/display.rs:116` | `format_bytes` | GiB/MiB |
| `crates/usage/src/display.rs:12` | `format_size` | GB/MB/KB |
| `crates/listing/src/columns.rs:34` | `format_size` | G/M/K |
| `crates/procs/src/lib.rs:67` | `format_memory` | G/M/K |
| `crates/tui/src/screens/usage.rs:111` | `format_size` | GB/MB/KB |
| `crates/preview/src/header.rs:39` | `format_size` | GB/MB/KB |

These also use inconsistent unit styles (some binary GiB, some decimal GB, some abbreviated G). Extract a single `fs_core::format::human_bytes(bytes: u64, style: UnitStyle) -> String` and use it everywhere.

### 4.2. Replace stringly-typed sort fields with enums (HIGH)

**Files:** `crates/listing/src/lib.rs:40` (`sort: String`), `crates/cli/src/main.rs:115` (`sort: String`), `crates/cli/src/main.rs:180` (`sort: String`)

The `ListOptions.sort` field is a raw `String` that gets matched against `"name"`, `"size"`, `"modified"` deep inside the crate. Same for `Ps --sort`. Invalid values silently fall through to defaults.

**Fix:** Define `SortField` enums (listing already has one internally in `procs::filter::SortField`). Use `clap::ValueEnum` derive for CLI parsing. This catches typos at parse time instead of silently ignoring them.

### 4.3. Wrap raw `i64` timestamps in a newtype (MEDIUM)

**File:** `crates/core/src/models.rs:14-15`

`modified_at: i64` and `created_at: Option<i64>` are raw epoch seconds with no documentation of timezone or precision. The `SearchQuery` filter fields `modified_after`/`modified_before` (lines 107-108) are also raw `i64`.

**Fix:** Create `pub struct UnixTimestamp(pub i64)` in `fs-core` with `Display`, `From<SystemTime>`, and comparison impls. This makes the semantics explicit and prevents accidental arithmetic with other `i64` values.

### 4.4. Split CLI `main.rs` into command modules (MEDIUM)

**File:** `crates/cli/src/main.rs` (829 lines)

The single `main()` function contains an 18-arm match with inline formatting logic for every command. The `Top` command handler alone is 60 lines of formatting code.

**Fix:** Create `crates/cli/src/commands/{find,grep,ls,cat,usage,clean,top,ps,...}.rs` modules, each exporting a `pub fn run(args, json: bool) -> Result<()>`. The main match becomes:
```
Commands::Find { .. } => commands::find::run(args, cli.json)?,
```
This makes each command independently testable.

### 4.5. Deduplicate `default_home()` and `expand_tilde()` (MEDIUM)

**Files:** `crates/cli/src/main.rs:242`, `crates/server/src/routes.rs:216`, `crates/server/src/routes.rs:221`

`default_home()` is duplicated between CLI and server. `expand_tilde()` exists only in server but should be shared.

**Fix:** Move to `fs_core::paths::{default_home, expand_tilde, validate_path}`.

### 4.6. Use `bytesize` crate consistently (LOW)

The workspace already depends on `bytesize` (used in CLI for index progress). It provides exactly the formatting that's been reimplemented seven times. Consider using `bytesize::ByteSize` as the single formatting solution instead of a custom one.

### 4.7. Add `#[must_use]` to result-returning functions (LOW)

Most public functions return `Result` types, but none have `#[must_use]`. Callers could accidentally ignore errors without a compiler warning.

### 4.8. Make `core::error.rs` non-empty (LOW)

**File:** `crates/core/src/error.rs` (1 line: just a doc comment)

This module is declared in `lib.rs` and imported but contains no error types. Either populate it with a unified `FsError` enum or remove the module.

---

## 5. Refactoring Opportunities

### 5.1. Shared `Screen` trait for TUI is well-designed -- extend it

**File:** `crates/tui/src/screens/mod.rs`

The `Screen` trait with `handle_key`, `tick`, and `draw` methods is a good abstraction. Consider adding `fn name(&self) -> &str` and `fn init(&mut self)` to eliminate the hardcoded `TAB_LABELS` array and magic-number tab indices in `app.rs`.

### 5.2. Server routes share a pattern -- use an extractor

Every route handler in `routes.rs` follows the pattern: deserialize query params -> call `blocking(move || feature_crate::function(...).map_err(|e| e.to_string()))`. The `.map_err(|e| e.to_string())` erases error context. Consider an axum extractor that handles path validation and error conversion uniformly.

### 5.3. The `core::dedup` and `cleanup::dedup` modules overlap

**Files:** `crates/core/src/dedup.rs`, `crates/cleanup/src/dedup.rs`

Core has a `dedup` module (for index-based duplicate detection via SQLite) and cleanup has its own `dedup` module (filesystem-based three-phase hashing). This is architecturally fine but should be documented to prevent confusion.

### 5.4. Feature flags exist but are never disabled

**File:** `crates/cli/src/main.rs` -- `#[cfg(feature = "finder")]`, etc.

The CLI uses feature flags for conditional compilation, but the CLI `Cargo.toml` likely enables all features unconditionally. These flags add complexity without providing value unless users actually build with subsets. Either commit to making them work (test with various feature combinations) or remove them.

### 5.5. `ListOptions.sort` should not be a `String`

As noted in 4.2, but worth repeating as a refactoring target: `procs` already has `filter::SortField` as an enum with `from_str`. `listing` should follow the same pattern.

---

## 6. Recommended Next Sprint

Prioritized list of work items for v0.2.

| Priority | Item | Effort | Impact |
|----------|------|--------|--------|
| P0 | **Fix path traversal in web API** (3.1) | Small | Security-critical |
| P0 | **Add CLI + server integration tests** (3.3) | Medium | Enables safe refactoring |
| P1 | **Extract `format_size` to core** (4.1) | Small | Eliminates 7 duplicated functions |
| P1 | **Split CLI main.rs into command modules** (4.4) | Medium | Testability + maintainability |
| P1 | **Replace stringly-typed sort fields with enums** (4.2) | Small | Type safety, catches user typos |
| P2 | **Add shared system state for server** (3.2) | Medium | Performance under load |
| P2 | **Wrap timestamps in newtype** (4.3) | Small | Type safety |
| P2 | **Deduplicate helper functions to core** (4.5) | Small | DRY |
| P3 | **Replace `unsafe set_var`** (3.4) | Small | Soundness |
| P3 | **Add `#[must_use]` annotations** (4.7) | Trivial | Safety |

The P0 items (path traversal fix + integration tests) should be the first two tasks of the next sprint. Everything else can be parallelized.

---

*Review generated 2026-03-21 by Claude Opus 4.6 (1M context).*
