# Architecture

## Vision

`fs` is a unified file/directory/system operations tool. One 9.8 MB binary that replaces fd, fzf, rg, dust, bat, eza, ncdu, duf, btop, procs, and tokei -- all built from scratch in Rust with a shared core, rich TUI (8 screens), embedded web UI (4 pages), 12 REST API endpoints, a background daemon, and config file support. CI/CD runs via GitHub Actions.

## CLI Commands (20 total)

```
fs find [PATTERN] [PATH]     # fd     -- find files by name/type/size/date
fs grep PATTERN [PATH]       # rg     -- search file contents
fs fzf [COMMAND]             # fzf    -- fuzzy interactive picker
fs ls [PATH]                 # eza    -- pretty directory listing
fs cat FILE                  # bat    -- syntax-highlighted file preview
fs usage [PATH]              # dust   -- disk usage tree
fs clean [PATH]              # ncdu   -- interactive cleanup + dedup
fs dupes [PATH]              # dedup  -- find duplicate files
fs disks                     # duf    -- disk/mount overview
fs top                       # btop   -- system monitor
fs ps                        # procs  -- process viewer
fs stats [PATH]              # tokei  -- code statistics
fs index [PATH]              # index  -- build/manage search index
fs search [QUERY]            # search -- query the index
fs tui                       # tui    -- unified terminal UI
fs serve                     # web    -- start web dashboard
fs completions [SHELL]       # shell  -- generate shell completions
fs config show|path|init|edit # config -- manage configuration file
fs daemon start|stop|status  # daemon -- background filesystem watcher
```

## System Diagram

```
+-----------------------------------------------------------------+
|                          fs binary                               |
|  +-------------------+  +-------------------+  +--------------+ |
|  |   CLI (clap)      |  |   TUI (ratatui)   |  | Server (axum)| |
|  | 20 subcommands    |  | 8 screens         |  | 12 endpoints | |
|  +--------+----------+  +--------+----------+  +------+-------+ |
|           +------------------------+-----------------------+     |
|                                    |                             |
|  +----------------------------------------------------------+   |
|  |                    Feature Crates (12)                    |   |
|  |                                                           |   |
|  |  finder   grep    fuzzy    usage    preview   listing     |   |
|  |  (ignore) (grep-*) (nucleo) (jwalk) (syntect) (git2)     |   |
|  |                                                           |   |
|  |  system   procs   disks   codestats  cleanup   daemon     |   |
|  |  (sysinfo)                (tokei)    (blake3)  (notify)   |   |
|  +----------------------------+------------------------------+   |
|                               |                                  |
|  +----------------------------+------------------------------+   |
|  |                        Core                               |   |
|  |  models . config . db . output . ignore . theme . error   |   |
|  |  scanner . indexer . searcher . analyzer                   |   |
|  +-----------------------------------------------------------+   |
+-----------------------------------------------------------------+

              +-----------------+     +------------------+
              |  SQLite Index   |     |   SvelteKit UI   |
              | (optional, for  |     |  (embedded via   |
              |  instant search)|     |   rust-embed)    |
              +-----------------+     +------------------+
```

## Dependency Graph

```
                                 cli (binary: fs)
                                / | \
                              /   |   \
                            tui server  daemon
                           / |     |      |
    finder grep fuzzy usage preview listing system procs disks codestats cleanup
      \     |    |     |      |       |       |      |     |      |         |
       +----+----+-----+------+-------+-------+------+-----+------+---------+
                                       |
                                      core
```

**Rules:**
- Feature crates depend on `core` only (never on each other)
- `tui`, `server`, `cli` are integration layers that compose feature crates
- `core` has zero dependency on any feature crate

## Crate Workspace (16 crates)

```
crates/
  core/        # Shared: models, config, db, output formatting, theme, errors,
               #         scanner, indexer, searcher, analyzer
  finder/      # Parallel file finding (ignore crate) -- replaces fd
  fuzzy/       # Fuzzy matching + interactive picker (nucleo-matcher) -- replaces fzf
  grep/        # Content search (grep-* crate family from ripgrep) -- replaces rg
  usage/       # Disk usage analysis (jwalk + rayon) -- replaces dust
  preview/     # Syntax-highlighted file preview (syntect) -- replaces bat
  listing/     # Pretty file listing with git status (git2, lscolors, uzers) -- replaces eza
  system/      # System monitoring: CPU/mem/disk/net (sysinfo) -- replaces btop
  procs/       # Process viewer (sysinfo) -- replaces procs
  disks/       # Disk/mount overview (sysinfo) -- replaces duf
  codestats/   # Code statistics (tokei as library) -- replaces tokei
  cleanup/     # Dedup + cleanup recommendations (xxh3 + blake3) -- replaces ncdu
  daemon/      # Background watcher + indexer (notify, tokio) -- fully implemented
  tui/         # Unified TUI with 8 screens (ratatui + crossterm)
  server/      # axum REST API (12 endpoints) + embedded SvelteKit
  cli/         # The `fs` binary with all 20 subcommands (clap 4)
```

## Data Flow

### CLI Commands
Each CLI command calls a feature crate's public API directly:
- `fs find` -> `fs_finder::find()` returns an iterator of matched paths
- `fs grep` -> `fs_grep::search()` returns matched lines with context
- `fs fzf` -> `fs_fuzzy::pick()` runs interactive nucleo-matcher session
- `fs ls` -> `fs_listing::list()` returns decorated file entries with git status
- `fs cat` -> `fs_preview::preview()` returns syntax-highlighted content
- `fs usage` -> `fs_usage::analyze()` returns a size tree
- `fs dupes` -> `fs_cleanup::find_dupes()` returns duplicate groups
- `fs disks` -> `fs_disks::list()` returns mount point info
- `fs top` -> `fs_system::snapshot()` returns CPU/mem/disk stats
- `fs ps` -> `fs_procs::list()` returns process list
- `fs stats` -> `fs_codestats::analyze()` returns language statistics

### TUI
The TUI uses a message-passing (Elm-like) architecture:
1. Terminal events and ticks flow into an `Event` enum
2. `update(state, event)` performs pure state mutations
3. `draw(state, frame)` renders the current screen
4. Background tasks (scanning, searching) send results via channels

### Server
The axum server exposes feature crate results as JSON:
1. HTTP request arrives at an endpoint (e.g., `GET /api/find?pattern=*.rs`)
2. Handler calls the corresponding feature crate in `spawn_blocking`
3. Result is serialized to JSON and returned
4. SvelteKit frontend is embedded via `rust-embed` and served as static files

## Key Design Decisions

### Sync core, async presentation
Feature crates are synchronous iterator-based APIs. Parallelism comes from rayon and the `ignore` crate's parallel walker. Server is async (tokio) and wraps sync calls in `spawn_blocking`.

### `ignore` crate is foundational
Both `finder` and `grep` use `ignore::WalkBuilder` (from ripgrep). It handles .gitignore, .ignore, hidden files, symlinks, and parallel walking. `jwalk` remains in `usage` for size accumulation.

### Feature-gated binary
Every feature crate is an optional dependency of `cli`. Users can build minimal binaries:
`cargo install fs --no-default-features --features find,grep`

### Daemon is optional
Every command works without the daemon. The daemon (currently a stub) would provide: instant search via index, real-time change notifications, background dedup. Without it, commands do live filesystem traversal.

### Pipe-friendly
Every subcommand outputs one-path-per-line by default. `--json` flag on supported commands. Stdin piping works: `fs find "*.rs" | fs fzf | xargs fs cat`

## TUI Layout

```
+--------------------------------------------------------------+
| fs | Dashboard | Files | Find | Grep | Usage | System | +    |
+--------------------------------------------------------------+
|                                                              |
|                     Main Content Area                        |
|                  (varies by active tab)                      |
|                                                              |
+--------------------------------------------------------------+
| status bar: [context] [keybinds]                              |
+--------------------------------------------------------------+

Global: 1-7 switch tabs | Tab/Shift+Tab cycle | ? help | q quit
```

## Daemon

Background service (fully implemented in Sprint 6) providing:
- Filesystem watching (notify-rs, debounced)
- Background index maintenance (SQLite)
- Periodic re-scan (configurable via `~/.config/fs/config.toml`)
- Background dedup hash computation
- Unix socket IPC for instant CLI/TUI queries

Lifecycle: `fs daemon start` / `fs daemon stop` / `fs daemon status`

## Config System

Configuration lives at `~/.config/fs/config.toml` (XDG-compliant). Managed via:
- `fs config init` -- create default config file
- `fs config show` -- display current configuration
- `fs config path` -- print config file path
- `fs config edit` -- open config in `$EDITOR`

Settings include: default scan roots, exclude patterns, theme, server port, daemon behavior.
