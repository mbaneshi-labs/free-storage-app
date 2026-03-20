# Tech Stack

## Rust Crates

| Crate | Purpose | Justification |
|---|---|---|
| `jwalk` | Parallel directory walking | Fastest parallel walker; rayon-powered; 2-5x faster than walkdir; proven by dua-cli |
| `rusqlite` | SQLite bindings | Bundled SQLite, FTS5 support, sync API matches scan pipeline |
| `r2d2_sqlite` | Connection pooling | Concurrent server access to SQLite |
| `clap` 4 | CLI argument parsing | Derive macro, shell completions, subcommands |
| `ratatui` | Terminal UI framework | Most active Rust TUI (19k stars), rich widget ecosystem |
| `crossterm` | Terminal backend | Cross-platform, mouse support, used by ratatui |
| `axum` | HTTP server | Tokio-native, tower middleware, built-in SSE/WebSocket |
| `tokio` | Async runtime | Industry standard, required by axum |
| `serde` / `serde_json` | Serialization | JSON API, config files |
| `blake3` | Cryptographic hash | Fastest secure hash, SIMD-accelerated, duplicate verification |
| `xxhash-rust` | Fast non-crypto hash | xxh3 for rapid partial-file hashing in dedup first pass |
| `notify` 8 | Filesystem watching | Cross-platform FSEvents/inotify abstraction |
| `tower-http` | HTTP middleware | CORS, compression, tracing, static files |
| `tracing` | Structured logging | Async-aware, spans, subscriber ecosystem |
| `color-eyre` | Error reporting | Pretty error reports in binaries |
| `thiserror` | Error derivation | Ergonomic error enums for library code |
| `rust-embed` | Embed static files | Embed SvelteKit build into server binary |
| `indicatif` | CLI progress bars | Progress display for headless scan |
| `globset` | Glob matching | Search patterns and exclude rules |
| `bytesize` | Human-readable sizes | Display "4.2 GB" etc. |
| `chrono` | Date/time | Timestamp handling, date range queries |
| `toml` | Config parsing | For config.toml |
| `dirs` | XDG directories | Platform-appropriate data/config paths |

## Frontend Stack

| Package | Purpose | Justification |
|---|---|---|
| `svelte` 5 | UI framework | Runes reactivity, small bundle, great DX |
| `@sveltejs/kit` | App framework | File-based routing, adapter-static for embedding |
| `layerchart` | Charts/treemaps | Svelte-native, composable, treemap + pie + bar + area |
| `shadcn-svelte` | UI components | Accessible, customizable, Tailwind-based |
| `tailwindcss` 4 | Styling | Utility-first CSS, required by shadcn-svelte |
| `lucide-svelte` | Icons | Clean icon set matching shadcn aesthetic |
| `@tanstack/svelte-table` | Data tables | Virtualized, sortable, filterable file lists |

## Key Technical Decisions

### Why SQLite, not a custom data structure?
Persistent index survives restarts. FTS5 provides free full-text search. SQL handles complex queries (size ranges, date ranges, type filters) without custom code. WAL mode allows concurrent reads during writes.

### Why two-phase hashing for dedup?
Hashing every byte is expensive. Phase 1 groups by exact size (free from metadata). Phase 2 hashes only first 16KB with xxh3 (fast, non-crypto is fine for grouping). Phase 3 runs blake3 on full content only for xxh3 collisions. This avoids reading most files entirely.

### Why a single binary with feature flags?
Users install one thing. `cargo install freestorage` gives everything. `--no-default-features` for minimal headless installs on servers.

### Why embed the frontend build?
`rust-embed` bakes the SvelteKit static build into the server binary. Single binary deployment, no separate static file server. `adapter-static` produces a fully pre-rendered SPA.

### Why sync core, async binaries?
jwalk and rusqlite are synchronous APIs. Making core async would add complexity (Send bounds, runtime coupling) with no benefit. The server wraps sync calls in `spawn_blocking`. This keeps core simple, testable, and runtime-agnostic.

### Why notify v8, not v9?
v8 is stable and battle-tested. v9 is still RC. API differences are minor.
