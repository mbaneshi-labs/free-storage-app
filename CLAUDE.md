# FreeStorage — Project Conventions

## Overview
FreeStorage is a Rust workspace with 4 crates (`core`, `cli`, `tui`, `server`) and a SvelteKit frontend. The `core` crate is the shared library containing all business logic. `cli`, `tui`, and `server` are presentation layers that depend on `core`.

## Build Commands
```bash
cargo build                              # build all Rust crates
cargo run -p freestorage -- scan         # run CLI scan
cargo run -p freestorage -- tui          # launch TUI
cargo run -p freestorage -- serve        # start API server
cd frontend && npm run dev               # start SvelteKit dev server
cargo test                               # run all tests
cargo clippy -- -D warnings              # lint
cd frontend && npm run check             # Svelte type-check
```

## Code Conventions
- Rust edition 2024, MSRV 1.85
- All public functions must have doc comments
- Error handling: `thiserror` for library errors in core, `color-eyre` in binaries
- Async runtime: tokio (multi-thread) for server, single-thread for CLI commands
- Database access only through `core::db` module — no raw SQL in binaries
- All SQL queries use parameterized statements, never string interpolation
- TUI: follow ratatui's component pattern (Widget trait implementations)
- Frontend: components in `frontend/src/lib/components/`, pages in `frontend/src/routes/`
- Use `tracing` for all logging, never `println!` in library code

## Architecture Rules
- `core` has zero dependency on `tui`, `cli`, or `server`
- `core` is synchronous — scanning (jwalk) and DB (rusqlite) APIs are sync
- Async wrappers live in the binaries via `tokio::task::spawn_blocking`
- Progress reporting via callback closures: `Box<dyn Fn(Progress) + Send>`
- The TUI uses a message-passing architecture (Event enum → update → draw)

## Testing
- Unit tests inline in each module (`#[cfg(test)]`)
- Integration tests in `crates/core/tests/` using temp SQLite DB
- Frontend tests with vitest
- Run `cargo test` before committing

## File Naming
- Rust: snake_case modules, one type per file when the type is large
- Svelte: PascalCase component files, kebab-case route folders
