# Sprint 2 — TUI + Polish + Web Foundation

## Goal
Build the unified ratatui TUI, polish CLI output, and scaffold the SvelteKit web frontend.

## Task Assignments

### Task 1: TUI Core Framework
- **Crate:** `crates/tui/`
- **Deliverable:** Working TUI with tab switching, event loop, keybindings, status bar
- **Details:**
  - Async event loop: crossterm events + tick timer
  - App state machine with Screen enum (Dashboard, Files, Find, Grep, Usage, System, Cleanup, Help)
  - Tab bar at top, status bar at bottom, content area in middle
  - Global keybindings: 1-8 switch tabs, Tab/Shift-Tab cycle, q quit, ? help
  - Each screen is a trait: `fn update(&mut self, event) -> Action` + `fn draw(&self, frame, area)`
  - Wire `fs tui` command to launch it

### Task 2: TUI Dashboard Screen
- **Screen:** Dashboard (Tab 1, default)
- **Shows:** Quick system stats (CPU/mem from fs-system), disk overview (from fs-disks), top files by size (from core index if available), storage breakdown by category
- **Layout:** 2x2 grid: [CPU+Mem | Disks] / [Top Files | Categories]

### Task 3: TUI Files Screen
- **Screen:** Files (Tab 2)
- **Shows:** Directory browser (left pane) + file preview (right pane)
- **Left:** Scrollable file list from fs-listing, navigate with j/k, enter to cd into dir, backspace to go up
- **Right:** Syntax-highlighted preview from fs-preview for selected file
- **Layout:** 40/60 horizontal split

### Task 4: TUI Find Screen
- **Screen:** Find (Tab 3)
- **Shows:** Search input at top, results list below, live updating as you type
- **Uses:** fs-finder for file finding, nucleo-matcher for fuzzy scoring
- **Keybinds:** Type to search, j/k navigate results, Enter to open in Files screen

### Task 5: TUI Grep Screen
- **Screen:** Grep (Tab 4)
- **Shows:** Pattern input at top, file matches below with context lines
- **Uses:** fs-grep for content search
- **Keybinds:** Type pattern, Enter to search, j/k navigate matches

### Task 6: TUI Usage Screen
- **Screen:** Usage (Tab 5)
- **Shows:** Disk usage tree from fs-usage, interactive drill-down
- **Keybinds:** j/k navigate, Enter drill into dir, Backspace go up, d mark for deletion

### Task 7: TUI System Screen
- **Screen:** System (Tab 6)
- **Shows:** Live CPU sparklines, memory bar, network throughput, process list
- **Uses:** fs-system snapshot() on a 1-second timer
- **Layout:** [CPU graphs | Memory+Net] / [Process list]

### Task 8: CLI Polish
- **Crate:** `crates/cli/`
- **Details:**
  - Suppress tracing INFO logs by default (only show with RUST_LOG=info or --verbose)
  - Add --no-color global flag
  - Add --verbose global flag
  - Fix format_count unused warning
  - Add shell completions via clap_complete (bash, zsh, fish)
  - Ensure all commands respect --json flag

### Task 9: SvelteKit Scaffold
- **Dir:** `frontend/`
- **Details:**
  - Initialize SvelteKit with adapter-static, Tailwind 4, shadcn-svelte
  - Create AppShell layout with sidebar navigation
  - Create dashboard page with placeholder cards
  - API client in $lib/api/client.ts
  - SSE helper for real-time events
  - Wire `fs serve` to serve the built frontend via rust-embed

### Task 10: Server API Expansion
- **Crate:** `crates/server/`
- **Details:**
  - Add routes: GET /api/find, GET /api/grep, GET /api/usage, GET /api/system, GET /api/disks, GET /api/stats, GET /api/ps
  - SSE endpoint: GET /api/events for system stats streaming
  - Each route calls the corresponding feature crate
  - CORS middleware for dev mode
