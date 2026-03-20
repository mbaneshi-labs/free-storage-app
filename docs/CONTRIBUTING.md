# Contributing

## Prerequisites

- Rust 1.85+ (install via [rustup](https://rustup.rs))
- Node 20+ and npm 11+ (for frontend only)
- SQLite 3.x (bundled with rusqlite, no system install needed)

## Getting Started

```bash
git clone https://github.com/YOUR_USER/free-storage-app.git
cd free-storage-app
cargo build
cargo test

# For the web frontend
cd frontend
npm install
npm run dev
```

## Development Workflow

1. Create a feature branch from `main`
2. Make changes, add tests
3. Run checks:
   ```bash
   cargo clippy -- -D warnings    # must pass clean
   cargo fmt --check               # must pass
   cargo test                      # must pass
   cd frontend && npm run check    # must pass (if frontend changed)
   ```
4. Commit with conventional commits: `feat:`, `fix:`, `docs:`, `refactor:`, `test:`
5. Open a PR, describe your changes

## Code Style

### Rust
- `rustfmt` defaults
- `clippy` with all warnings as errors
- Keep functions under ~50 lines; split if larger
- Document all public APIs with `///` doc comments
- Use `tracing::instrument` on async functions

### TypeScript / Svelte
- Prettier + ESLint with @sveltejs config
- Svelte 5 runes (`$state`, `$derived`, `$effect`)

## Testing

| Layer | Approach |
|---|---|
| Core | Unit tests in each module, integration tests in `tests/` with temp DB |
| TUI | Snapshot tests using ratatui's `TestBackend` |
| Server | Integration tests with axum's `TestClient` |
| Frontend | Component tests with vitest + @testing-library/svelte |

## Adding Dependencies

- Discuss in an issue before adding new crates
- Prefer crates with: >100k downloads, recent maintenance, no unsafe
- Check license compatibility (MIT / Apache-2.0)
- Add to `[workspace.dependencies]` in root Cargo.toml, reference with `.workspace = true` in crate Cargo.toml

## Project Structure

See [ARCHITECTURE.md](ARCHITECTURE.md) for detailed crate descriptions and data flow.
