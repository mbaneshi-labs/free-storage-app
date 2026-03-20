# FreeStorage

**Know exactly what's eating your disk.**

Scan, search, deduplicate, and clean up — from your terminal or browser.

FreeStorage is an open-source disk storage analyzer and manager built with Rust and SvelteKit. It provides two rich interfaces — a terminal UI (TUI) and a web dashboard — both powered by the same high-performance core engine.

---

## Features

- **Fast parallel scanning** — indexes your home directory in seconds using parallel filesystem walking
- **SQLite-backed index** — persistent, searchable database with full-text search
- **Duplicate detection** — three-phase hashing (size → xxh3 → blake3) minimizes disk I/O
- **Rich terminal UI** — treemap, file browser, search, charts, tabs, and mouse support
- **Web dashboard** — interactive charts, treemaps, and cleanup workflows in your browser
- **Real-time watching** — incremental updates via filesystem events
- **Smart cleanup** — recommendations for large files, old files, duplicates, temp/cache
- **CLI scripting** — headless commands for automation and pipelines

## Quick Start

### Prerequisites
- Rust 1.85+
- Node 20+ (for web UI only)

### Install
```bash
cargo install --path crates/cli
```

### Usage

| Command | Description |
|---|---|
| `freestorage scan` | Scan and index your home directory |
| `freestorage tui` | Launch the rich terminal UI |
| `freestorage serve` | Start the web backend (open browser to http://localhost:3141) |
| `freestorage search "*.pdf"` | Search files by name, glob, or filters |
| `freestorage stats` | Print disk usage summary |

### Examples
```bash
# Scan your home directory
freestorage scan

# Search for large PDFs
freestorage search "*.pdf" --min-size 10MB

# Launch the TUI
freestorage tui

# Start the web UI
freestorage serve --open
```

<!-- TODO: Add TUI screenshot -->
<!-- TODO: Add Web UI screenshot -->

## Architecture

FreeStorage is a Rust workspace with a shared core library and three presentation layers:

```
crates/core/    — Shared library: scanning, indexing, search, dedup, analysis
crates/cli/     — CLI binary (clap): the single `freestorage` command
crates/tui/     — Terminal UI library (ratatui + crossterm)
crates/server/  — Web API server library (axum)
frontend/       — SvelteKit web dashboard
```

See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for the full system design.

## Development

```bash
git clone https://github.com/YOUR_USER/free-storage-app.git
cd free-storage-app
cargo build
cargo test

# For the web UI
cd frontend
npm install
npm run dev
```

See [docs/CONTRIBUTING.md](docs/CONTRIBUTING.md) for development guidelines.

## Documentation

- [Architecture](docs/ARCHITECTURE.md) — System design, crate structure, data flow
- [Tech Stack](docs/TECH_STACK.md) — All dependencies with justifications
- [Database](docs/DATABASE.md) — SQLite schema, FTS5, indexes, migrations
- [API](docs/API.md) — REST endpoints, SSE events, request/response formats
- [TUI](docs/TUI.md) — Terminal UI layout, keybindings, widgets
- [Web UI](docs/WEB_UI.md) — SvelteKit pages, components, state management
- [Roadmap](docs/ROADMAP.md) — Phased implementation plan

## License

MIT
