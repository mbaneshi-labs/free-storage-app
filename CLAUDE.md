# fs -- Project Conventions

## Overview
`fs` is a Rust workspace with 16 crates and a SvelteKit frontend. The workspace contains:
- **1 core crate** (`core`) -- shared models, config, db, output, errors
- **12 feature crates** (`finder`, `grep`, `fuzzy`, `usage`, `preview`, `listing`, `system`, `procs`, `disks`, `codestats`, `cleanup`, `daemon`)
- **3 integration crates** (`cli`, `tui`, `server`)

The binary is named `fs`. A single 9.8 MB release binary replaces 11 standalone CLI tools. CI/CD runs via GitHub Actions on every PR.

## Build Commands
```bash
cargo build                              # build all Rust crates
cargo run -p fs-tool -- find             # run CLI find command
cargo run -p fs-tool -- tui              # launch TUI
cargo run -p fs-tool -- serve            # start API server
cargo run -p fs-tool -- grep PATTERN     # search file contents
cd frontend && npm run dev               # start SvelteKit dev server
cargo test                               # run all tests (83 tests)
cargo clippy -- -D warnings              # lint (must pass with 0 warnings)
cd frontend && npm run check             # Svelte type-check
make build                               # full build via Makefile
make install                             # install to ~/.local/bin/fs
```

## Code Conventions
- Rust edition 2024, MSRV 1.85
- All public functions must have doc comments
- Error handling: `thiserror` for library errors in feature crates, `color-eyre` in binaries
- Async runtime: tokio (multi-thread) for server, single-thread for CLI commands
- Database access only through `core::db` module -- no raw SQL in binaries
- All SQL queries use parameterized statements, never string interpolation
- TUI: follow ratatui's component pattern (Widget trait implementations)
- Frontend: components in `frontend/src/lib/`, pages in `frontend/src/routes/`
- Use `tracing` for all logging, never `println!` in library code

## Architecture Rules
- `core` has zero dependency on any feature crate, `tui`, `cli`, or `server`
- Feature crates depend on `core` only (never on each other)
- `tui`, `server`, `cli` are integration layers that compose feature crates
- Feature crates are synchronous iterator-based APIs
- Parallelism comes from rayon and the `ignore` crate's parallel walker
- Server is async (tokio/axum) and wraps sync calls in `spawn_blocking`
- Progress reporting via callback closures: `Box<dyn Fn(Progress) + Send>`
- The TUI uses a message-passing architecture (Event enum -> update -> draw)

## Testing
- Unit tests inline in each module (`#[cfg(test)]`)
- Integration tests in individual crate `tests/` directories
- Frontend tests with vitest
- Run `cargo test` before committing (83 tests must pass)

## File Naming
- Rust: snake_case modules, one type per file when the type is large
- Svelte: PascalCase component files, kebab-case route folders

## Crate Layout
```
crates/
  core/        -- models, config, db, output, ignore, theme, error
  finder/      -- fd replacement (ignore crate)
  grep/        -- ripgrep replacement (grep-* crates)
  fuzzy/       -- fzf replacement (nucleo-matcher)
  usage/       -- dust replacement (jwalk + rayon)
  preview/     -- bat replacement (syntect)
  listing/     -- eza replacement (git2, lscolors, uzers)
  system/      -- btop replacement (sysinfo)
  procs/       -- procs replacement (sysinfo)
  disks/       -- duf replacement (sysinfo)
  codestats/   -- tokei replacement (tokei library)
  cleanup/     -- dedup + recommendations (blake3, xxh3)
  daemon/      -- filesystem watcher (notify) -- fully implemented
  tui/         -- ratatui TUI with 8 screens
  server/      -- axum server with 12 REST endpoints
  cli/         -- clap binary with 20 commands (includes config, daemon)
```
