# Architecture

## Vision

`fs` is a unified file/directory/system operations tool. One binary that replaces fd, fzf, rg, dust, bat, eza, ncdu, duf, btop, procs, and tokei — all built from scratch in Rust with a shared core, rich TUI, embedded web UI, and optional background daemon.

## CLI Commands

```
fs find [PATTERN] [PATH]     # fd     — find files by name/type/size/date
fs grep PATTERN [PATH]       # rg     — search file contents
fs fzf [COMMAND]             # fzf    — fuzzy interactive picker
fs ls [PATH]                 # eza    — pretty directory listing
fs cat FILE                  # bat    — syntax-highlighted file preview
fs usage [PATH]              # dust   — disk usage tree
fs clean [PATH]              # ncdu   — interactive cleanup + dedup
fs dupes [PATH]              # dedup  — find duplicate files
fs disks                     # duf    — disk/mount overview
fs top                       # btop   — system monitor
fs ps                        # procs  — process viewer
fs stats [PATH]              # tokei  — code statistics
fs index [PATH]              # index  — build/manage search index
fs serve                     # web    — start web dashboard
fs tui                       # tui    — unified terminal UI
fs daemon start|stop|status  # daemon — background service
```

## System Diagram

```
┌──────────────────────────────────────────────────────────────────┐
│                         fs (binary)                              │
│  ┌─────────────────────────────────────────────────────────┐     │
│  │  CLI Commands (clap subcommands, feature-gated)         │     │
│  └────────────┬──────────────────────────┬─────────────────┘     │
│               │                          │                       │
│  ┌────────────┴────────┐   ┌────────────┴────────────┐          │
│  │    TUI (ratatui)    │   │   Server (axum)         │          │
│  │  Dashboard          │   │   REST API              │          │
│  │  Files + Preview    │   │   SSE Events            │          │
│  │  Find + Fuzzy       │   │   Embedded SvelteKit    │          │
│  │  Grep               │   │                         │          │
│  │  Usage + Treemap    │   └────────────┬────────────┘          │
│  │  System Monitor     │                │                       │
│  └────────────┬────────┘                │                       │
│               │                         │                       │
│  ┌────────────┴─────────────────────────┴─────────────────────┐ │
│  │                    Feature Crates                          │ │
│  │                                                            │ │
│  │  finder   grep    fuzzy   usage    preview   listing       │ │
│  │  (ignore) (grep-*) (nucleo) (jwalk) (syntect) (git2)      │ │
│  │                                                            │ │
│  │  system   procs   disks   codestats   cleanup   daemon    │ │
│  │  (sysinfo)                (tokei)     (blake3)  (notify)  │ │
│  └────────────────────────────┬───────────────────────────────┘ │
│                               │                                 │
│  ┌────────────────────────────┴───────────────────────────────┐ │
│  │                        Core                                │ │
│  │  models · config · db · output · ignore · theme · error    │ │
│  └────────────────────────────────────────────────────────────┘ │
└──────────────────────────────────────────────────────────────────┘

              ┌──────────────────┐     ┌─────────────────┐
              │   SQLite Index   │     │  SvelteKit UI   │
              │ (optional, for   │     │  (embedded in   │
              │  instant search) │     │   binary via    │
              └──────────────────┘     │   rust-embed)   │
                                       └─────────────────┘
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
       └────┴────┴─────┴──────┴───────┴───────┴──────┴─────┴──────┴─────────┘
                                       |
                                      core
```

**Rules:**
- Feature crates depend on `core` only (never on each other)
- `tui`, `server`, `cli` are integration layers that compose feature crates
- `core` has zero dependency on any feature crate

## Crate Workspace

```
crates/
├── core/        # Shared: models, config, db, output formatting, theme, errors
├── finder/      # Parallel file finding (ignore crate)
├── fuzzy/       # Fuzzy matching + interactive picker (nucleo-matcher)
├── grep/        # Content search (grep-* crate family from ripgrep)
├── usage/       # Disk usage analysis (jwalk + rayon)
├── preview/     # Syntax-highlighted file preview (syntect)
├── listing/     # Pretty file listing with git status (git2, lscolors)
├── system/      # System monitoring: CPU/mem/disk/net/GPU (sysinfo)
├── procs/       # Process viewer (sysinfo)
├── disks/       # Disk/mount overview (sysinfo)
├── codestats/   # Code statistics (tokei as library)
├── cleanup/     # Dedup + cleanup recommendations (xxh3 + blake3)
├── daemon/      # Background watcher + indexer (notify, tokio)
├── tui/         # Unified TUI combining all modules (ratatui)
├── server/      # axum API + embedded SvelteKit
└── cli/         # The `fs` binary with all subcommands
```

## Key Design Decisions

### Sync core, async presentation
Feature crates are synchronous iterator-based APIs. Parallelism comes from rayon and the `ignore` crate's parallel walker. Server and daemon are async (tokio) and wrap sync calls in `spawn_blocking`.

### `ignore` crate is foundational
Both `finder` and `grep` use `ignore::WalkBuilder` (from ripgrep). It handles .gitignore, .ignore, hidden files, symlinks, and parallel walking. `jwalk` remains in `usage` for size accumulation.

### Feature-gated binary
Every feature crate is an optional dependency of `cli`. Users can build minimal binaries:
`cargo install fs --no-default-features --features find,grep`

### Daemon is optional
Every command works without the daemon. The daemon provides: instant search via index, real-time change notifications, background dedup. Without it, commands do live filesystem traversal.

### Pipe-friendly
Every subcommand outputs one-path-per-line by default. `--json` flag on every command. Stdin piping works: `fs find "*.rs" | fs fzf | xargs fs cat`

### Progress reporting
Every long-running operation uses `Progress<T>` channels. CLI wires to indicatif, TUI to event loop, server to SSE.

## TUI Layout

```
┌──────────────────────────────────────────────────────────────┐
│ fs │ Dashboard │ Files │ Find │ Grep │ Usage │ System │ +    │
├──────────────────────────────────────────────────────────────┤
│                                                              │
│                     Main Content Area                        │
│                  (varies by active tab)                      │
│                                                              │
├──────────────────────────────────────────────────────────────┤
│ status bar: [context] [keybinds] [daemon: ● connected]       │
└──────────────────────────────────────────────────────────────┘

Global: 1-6 switch tabs │ / fuzzy overlay │ : command palette │ ? help
```

## Daemon

Optional background service providing:
- Filesystem watching (notify-rs, debounced)
- Background index maintenance (SQLite)
- Periodic re-scan (configurable, default 1h)
- Background dedup hash computation
- Unix socket IPC for instant CLI/TUI queries

Lifecycle: `fs daemon start` / `fs daemon stop` / `fs daemon status`
Auto-detection: CLI uses daemon when available, falls back to direct filesystem access.
