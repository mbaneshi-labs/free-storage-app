# fs-daemon implementation

## Summary

Implemented the `fs-daemon` crate — a background filesystem watcher that keeps the SQLite search index updated in real time.

## Files created/modified

### New files
- `crates/daemon/src/watcher.rs` — Filesystem watcher using `notify::RecommendedWatcher` with recursive watching and 500ms debounce window. Deduplicates events per-path and classifies them as Create/Modify/Delete.
- `crates/daemon/src/indexer.rs` — Incremental index updater. `handle_events()` batch-processes FsEvents: stats created/modified files and upserts them, deletes removed files by path. Uses `ON CONFLICT(path) DO UPDATE` for upserts.
- `crates/daemon/src/ipc.rs` — Unix socket IPC server at `~/.local/share/fs/daemon.sock`. Accepts JSON-line commands (`status`, `stop`). `send_command()` client function for CLI use.
- `crates/daemon/src/scheduler.rs` — Periodic reconciliation every 1 hour using `fs_core::indexer::run_scan`. Tracks `last_scan_time` via atomic.
- `crates/cli/src/commands/daemon.rs` — CLI handlers for `fs daemon start|stop|status`.

### Modified files
- `crates/daemon/Cargo.toml` — Added `thiserror`, `rusqlite`, `chrono`, `dirs` dependencies.
- `crates/daemon/src/lib.rs` — Main entry points: `start(config)` (async, runs watcher+IPC+scheduler), `stop()`, `status()`. Defines `DaemonError` enum.
- `crates/cli/src/main.rs` — Added `Daemon { action: DaemonAction }` variant with `Start`/`Stop`/`Status` subcommands behind `#[cfg(feature = "daemon")]`.
- `crates/cli/src/commands/mod.rs` — Added `#[cfg(feature = "daemon")] pub mod daemon;`.
- `crates/cli/Cargo.toml` — Added `"daemon"` to default features list.

## Architecture

```
start(config)
  ├── FsWatcher (blocking thread)
  │     └── collect_events() → indexer::handle_events()
  ├── IPC server (tokio task)
  │     └── Unix socket: status / stop commands
  └── Scheduler (tokio task)
        └── hourly full reconciliation scan
```

Shutdown is coordinated via a `tokio::sync::watch` channel — the IPC server sets `stop=true` when it receives a stop command, and all tasks check this signal.

## Verification

- `cargo check -p fs-daemon` — clean, zero warnings
- `cargo check -p fs-tool` — clean, zero warnings
- `cargo test -p fs-daemon` — 2 tests passed (watcher creation, timeout behavior)
