# Contributing

## Prerequisites

- Rust 1.85+ (install via [rustup](https://rustup.rs))
- Node 20+ and npm 11+ (for frontend only)
- SQLite 3.x (bundled with rusqlite, no system install needed)

## Getting Started

```bash
git clone https://github.com/mbaneshi-labs/free-storage-app.git
cd free-storage-app
cargo build
cargo test

# Run the CLI
cargo run -p fs-tool -- find "*.rs"
cargo run -p fs-tool -- tui
cargo run -p fs-tool -- serve

# Or use the Makefile
make build
make test
make install    # installs to ~/.local/bin/fs

# For the web frontend
cd frontend
npm install
npm run dev     # dev server proxying to localhost:3141
npm run build   # static build for embedding
```

## Project Structure

```
free-storage-app/
  Cargo.toml           # Workspace with 16 member crates
  Makefile             # build, install, test, clean targets
  install.sh           # Interactive installer
  crates/
    core/              # Shared: models, config, db, output, errors
    finder/            # fd replacement
    grep/              # ripgrep replacement
    fuzzy/             # fzf replacement
    usage/             # dust replacement
    preview/           # bat replacement
    listing/           # eza replacement
    system/            # btop replacement
    procs/             # procs replacement
    disks/             # duf replacement
    codestats/         # tokei replacement
    cleanup/           # dedup + recommendations
    daemon/            # filesystem watcher (fully implemented)
    tui/               # ratatui TUI (8 screens)
    server/            # axum server (12 endpoints)
    cli/               # `fs` binary (20 commands)
  frontend/            # SvelteKit 2 + Svelte 5 + Tailwind 4
  docs/                # Documentation + GitHub Pages site
  project/             # Sprint plans, specs, progress tracking
  migrations/          # SQLite schema migrations
```

The binary is named `fs`. It is built from the `cli` crate.

## Development Workflow

1. Create a feature branch from `main`
2. Make changes, add tests
3. Run checks:
   ```bash
   cargo clippy -- -D warnings    # must pass clean (0 warnings)
   cargo fmt --check               # must pass
   cargo test                      # must pass (83+ tests)
   cd frontend && npm run check    # must pass (if frontend changed)
   ```
4. Commit with conventional commits: `feat:`, `fix:`, `docs:`, `refactor:`, `test:`
5. Open a PR, describe your changes
6. CI runs automatically on every PR (GitHub Actions: build, test, clippy)

## Code Style

### Rust
- Edition 2024, MSRV 1.85
- `rustfmt` defaults
- `clippy` with all warnings as errors
- Keep functions under ~50 lines; split if larger
- Document all public APIs with `///` doc comments
- Use `tracing` for logging, never `println!` in library code
- Error handling: `thiserror` in library crates, `color-eyre` in binaries

### TypeScript / Svelte
- Svelte 5 runes (`$state`, `$derived`, `$effect`)
- Tailwind CSS 4 for styling

## Architecture Rules

- Feature crates depend on `core` only (never on each other)
- `core` has zero dependency on feature crates, tui, cli, or server
- Feature crates are synchronous; async wrappers live in server via `spawn_blocking`
- Database access only through `core::db` -- no raw SQL in binaries

## Testing

| Layer | Approach |
|---|---|
| Feature crates | Unit tests in each module (`#[cfg(test)]`) |
| Core | Integration tests with temp SQLite DB |
| TUI | Snapshot tests using ratatui's `TestBackend` (planned) |
| Server | Integration tests with axum test utilities (planned) |
| Frontend | Component tests with vitest (planned) |

## Configuration

The project supports a config file at `~/.config/fs/config.toml`. Use `fs config init` to create a default config, `fs config show` to view it, and `fs config edit` to open it in your editor. The config controls default scan roots, exclude patterns, theme, server port, and daemon behavior.

## Adding Dependencies

- Discuss in an issue before adding new crates
- Prefer crates with: >100k downloads, recent maintenance, no unsafe
- Check license compatibility (MIT / Apache-2.0)
- Add to `[workspace.dependencies]` in root Cargo.toml, reference with `.workspace = true` in crate Cargo.toml
