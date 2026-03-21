# Documentation Update Summary

**Date:** 2026-03-21

All documentation files have been updated to reflect the current shipped state of the `fs` project (v0.1.0). Changes are based on the authoritative FINAL_REPORT.md.

## Files Updated

### 1. CLAUDE.md
- Changed project name from "FreeStorage" to "fs"
- Updated overview: 16 crates (was 4), described the 1+12+3 crate structure
- Fixed build commands: `cargo run -p fs-tool -- find` (was `cargo run -p freestorage -- scan`)
- Updated architecture rules to reflect feature crate isolation pattern
- Added full crate layout reference

### 2. docs/ARCHITECTURE.md
- Updated vision to include actual metrics (9.4 MB binary, 8 TUI screens, 4 web pages, 12 endpoints)
- Added `fs search`, `fs completions`, `fs fzf` to CLI commands list (was missing)
- Updated system diagram to show all 12 feature crates with their key dependencies
- Added core submodules (scanner, indexer, searcher, analyzer) to diagram
- Added data flow section explaining how CLI/TUI/Server interact with feature crates
- Updated TUI layout to show all 7 tabs
- Marked daemon as stub

### 3. docs/TECH_STACK.md
- Added missing crates: nucleo-matcher, git2, uzers, lscolors, syntect, grep-searcher/grep-regex, sysinfo, tokei, rayon, ignore
- Updated frontend stack: removed shadcn-svelte, layerchart, lucide-svelte, @tanstack/svelte-table (not actually used)
- Simplified frontend to actual stack: SvelteKit 2 + Svelte 5 + Tailwind 4
- Fixed install command reference from `cargo install freestorage` to `fs`
- Removed "Why notify v8, not v9?" section (implementation detail no longer relevant)

### 4. docs/DATABASE.md
- Changed data directory from `freestorage` to `fs` in file paths
- Rest of the schema documentation is still accurate for the index feature

### 5. docs/API.md (MAJOR REWRITE)
- Replaced entire old API design (POST /api/scan, GET /api/files, SSE events, etc.)
- Documented all 12 actual implemented endpoints with query params and response examples:
  health, disks, system, ps, stats, find, grep, ls, cat, usage, cleanup/recommend, cleanup/dupes
- Moved SSE events to "Planned" section
- Moved unimplemented endpoints (scan, search, treemap, config) to "Planned" section

### 6. docs/TUI.md (MAJOR REWRITE)
- Updated from 5 planned screens to 8 implemented screens
- Added detailed ASCII layouts for all screens: Dashboard, Files, Find, Grep, Usage, System, Cleanup, Help
- Updated keybindings to match actual implementation (7 tabs not 5, removed unimplemented file operations)
- Removed references to unimplemented widgets (TreeView, Treemap, SearchInput from tui-input)
- Updated color scheme description to match dark terminal optimization

### 7. docs/WEB_UI.md (MAJOR REWRITE)
- Updated from 6 planned routes to 4 actual routes (/, /system, /usage, /files)
- Removed shadcn-svelte references (not used, just Tailwind)
- Removed layerchart, lucide-svelte, @tanstack/svelte-table references
- Removed planned components (StorageTimeline, DuplicateGroupList, etc.)
- Simplified to actual implemented components and pages
- Updated theming section from shadcn to plain Tailwind

### 8. docs/ROADMAP.md (FULL REWRITE)
- Replaced 6 aspirational phases with 4 actual sprints, all marked DONE
- Added post-sprint release/docs phase as DONE
- Added future roadmap from FINAL_REPORT.md organized by priority (High/Medium/Low/Community)

### 9. docs/CONTRIBUTING.md
- Updated clone URL to actual repo (mbaneshi-labs/free-storage-app)
- Updated build commands: `cargo run -p fs-tool -- find "*.rs"` (was missing)
- Added Makefile commands (make build, make test, make install)
- Updated project structure to show all 16 crates
- Noted binary name is `fs`
- Updated test counts (53+)
- Added architecture rules section

### 10. project/PROGRESS.md
- Marked Sprint 2 as DONE (was "IN PROGRESS")
- Marked Sprint 4 as DONE (was "planned" with wrong items)
- Added actual Sprint 4 tasks (TUI color fixes, fs-fuzzy, web polish, server endpoints, CLI polish, GitHub setup, release)
- Added post-sprint section
- Added final metrics table (16 crates, 53 tests, 9.4 MB binary, 28 agents, etc.)

### 11. project/PRODUCT.md
- Updated from aspirational to shipped state
- Changed "15 crates" to "16 crates"
- Added "What Shipped" section with full command table, TUI screens, web pages, API endpoints
- Added actual quality metrics (53 tests, 0 warnings, 6000 LOC, 9.4 MB binary)
- Added known limitations section
