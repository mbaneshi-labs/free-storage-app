# Roadmap

## Phase 0: Foundation (Week 1)

- [x] Project documentation (README, ARCHITECTURE, all docs)
- [ ] Set up Cargo workspace with all 4 crates
- [ ] Define `core::models` — all shared types
- [ ] Implement `core::db` — schema creation, migrations, PRAGMAs
- [ ] Write basic integration tests with temp DB
- [ ] Scaffold SvelteKit frontend with shadcn-svelte + Tailwind

## Phase 1: Scan and Index (Week 2)

- [ ] Implement `core::scanner` — jwalk parallel walk
- [ ] Implement `core::indexer` — scan-to-DB pipeline with batched inserts
- [ ] Progress reporting via callback closures
- [ ] File categorization (extension → category mapping)
- [ ] CLI `scan` command with indicatif progress bar
- [ ] Implement `core::searcher` — FTS5 search, glob search, filtered queries
- [ ] CLI `search` and `stats` commands
- [ ] Unit tests for scanner, indexer, searcher

## Phase 2: Duplicate Detection (Week 3)

- [ ] Phase 1: group files by size
- [ ] Phase 2: xxh3 partial hash (first 16KB)
- [ ] Phase 3: blake3 full hash for confirmed matches
- [ ] Database schema for duplicate groups
- [ ] CLI output for duplicates
- [ ] Dedup tests with fixture files

## Phase 3: TUI (Weeks 4–5)

- [ ] Message-passing architecture (Event/App/update/draw)
- [ ] Dashboard screen — bar charts, file tables, stats
- [ ] File browser screen — tree view + file list
- [ ] Search screen — live results with filters
- [ ] Duplicates screen — group list, selection, deletion
- [ ] Progress bar integration for scan/dedup
- [ ] Keybinding system and help screen
- [ ] Mouse support
- [ ] Custom treemap widget (squarified algorithm)

## Phase 4: Web API + Frontend (Weeks 5–7)

- [ ] Axum server with REST endpoints
- [ ] SSE endpoint for real-time events
- [ ] SvelteKit dashboard — LayerChart visualizations
- [ ] File browser page — treemap + table
- [ ] Search page — filters + results
- [ ] Duplicates page — cleanup workflow
- [ ] Embed static build via rust-embed

## Phase 5: Filesystem Watcher (Week 8)

- [ ] `core::watcher` with notify-rs
- [ ] Event debouncing and batching
- [ ] Incremental index updates
- [ ] SSE broadcast of changes
- [ ] TUI and web auto-refresh on changes

## Phase 6: Polish and Release (Weeks 9–10)

- [ ] Cleanup recommendations engine
- [ ] Configuration file support (TOML)
- [ ] Shell completions (clap_complete)
- [ ] Error messages and edge cases (symlinks, permissions, special files)
- [ ] Performance profiling and optimization
- [ ] README screenshots
- [ ] Release binaries

## Future Ideas

- Cloud storage analysis (S3, GCS)
- Network share scanning
- File content preview in TUI
- Hardlink/symlink dedup options
- Export reports (CSV, JSON, HTML)
- System tray background daemon
- Custom ignore rules (.freestorageignore)
- File activity heatmaps
- Storage growth predictions
