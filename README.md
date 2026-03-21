<!-- CI badge placeholder: [![CI](https://github.com/mbaneshi-labs/free-storage-app/actions/workflows/ci.yml/badge.svg)](https://github.com/mbaneshi-labs/free-storage-app/actions/workflows/ci.yml) -->

# `fs` -- unified file, directory, and system operations tool

One tool to replace `fd`, `rg`, `fzf`, `eza`, `bat`, `dust`, `ncdu`, `duf`, `btop`, `procs`, and `tokei`.

`fs` is a single Rust binary (9.8 MB, 83 tests, 20 commands, zero stubs) that ships every everyday CLI you reach for when navigating files, searching code, analyzing disk usage, and monitoring your system. It also includes a full terminal UI, an optional web dashboard, a background filesystem daemon, and config file support -- all sharing the same high-performance core engine.

---

## Features

| Capability | Replaces | Command |
|---|---|---|
| Find files by name, type, size, date | `fd` | `fs find` |
| Search file contents (regex) | `ripgrep` | `fs grep` |
| Fuzzy-find files interactively | `fzf` | `fs fzf` |
| List directory contents (long, tree, git) | `eza` / `ls` | `fs ls` |
| View files with syntax highlighting | `bat` / `cat` | `fs cat` |
| Analyze disk usage | `dust` | `fs usage` |
| Smart cleanup recommendations | `ncdu` | `fs clean` |
| Find duplicate files | -- | `fs dupes` |
| Show disk and mount info | `duf` | `fs disks` |
| System monitor (CPU, mem, network) | `btop` | `fs top` |
| Process viewer and tree | `procs` | `fs ps` |
| Code statistics (lines, files, languages) | `tokei` | `fs stats` |
| Full-text search index | -- | `fs index` / `fs search` |
| Terminal UI (all tools in one screen) | -- | `fs tui` |
| Web dashboard | -- | `fs serve` |

---

## Install

### Homebrew (macOS/Linux)

```bash
brew tap mbaneshi-labs/tap
brew install fs
```

### From source

```bash
# Prerequisites: Rust 1.85+, Node 20+ (web UI only)
git clone https://github.com/mbaneshi/free-storage-app.git
cd free-storage-app
cargo build --release

# The binary lands at target/release/fs
# Copy it somewhere on your PATH:
cp target/release/fs ~/.local/bin/
```

To build with only specific features:

```bash
cargo build --release -p fs-tool --no-default-features --features finder,grep,listing
```

---

## Usage

| Command | Description |
|---|---|
| `fs find [pattern] [path]` | Find files by name, glob, type, extension, depth |
| `fs grep <pattern> [path]` | Search file contents with regex (ripgrep-powered) |
| `fs fzf` | Interactive fuzzy file finder |
| `fs ls [path]` | List directory (supports `--long`, `--tree`, `--git`) |
| `fs cat <file>...` | View file with syntax highlighting and line numbers |
| `fs usage [path]` | Disk usage tree (like `dust`) |
| `fs clean [path]` | Show cleanup recommendations (large, old, cache) |
| `fs dupes [path]` | Find duplicate files (size + xxh3 + blake3) |
| `fs disks` | Show mounted disks and usage |
| `fs top` | System monitor: CPU, memory, network, top processes |
| `fs ps` | Process list (supports `--sort cpu\|mem`, `--tree`) |
| `fs stats [path]` | Code statistics by language |
| `fs index [path]` | Build SQLite search index |
| `fs search <query>` | Full-text search against the index |
| `fs tui` | Launch the unified terminal UI |
| `fs serve` | Start the web dashboard (default port 3141) |
| `fs completions <shell>` | Generate shell completions (bash, zsh, fish) |
| `fs config show\|path\|init\|edit` | Manage configuration file |
| `fs daemon start\|stop\|status` | Background filesystem watcher |

### Global flags

- `--json` -- output as JSON (supported by most commands)
- `--verbose` / `-v` -- enable INFO-level logging
- `--no-color` -- disable ANSI color output

---

## Examples

```bash
# Find all Rust files under src/
fs find "*.rs" src/

# Find directories only, include hidden
fs find -t d --hidden .

# Grep for "TODO" in Python files, case-insensitive
fs grep -i "TODO" . -t py

# Grep with context lines
fs grep "panic" src/ -A 3 -B 1

# List files in long format with git status
fs ls -la --git

# Tree view, 2 levels deep
fs ls --tree --level 2

# View a file with syntax highlighting, lines 10-30
fs cat src/main.rs --line-range 10:30

# Disk usage of current directory, depth 4
fs usage . -d 4

# Find cleanup candidates in home directory
fs clean ~

# Find duplicate files
fs dupes ~/Documents

# Show disk mounts
fs disks

# System overview (CPU, memory, load, network, top procs)
fs top

# Process list sorted by memory, as a tree
fs ps --sort mem --tree

# Code statistics
fs stats .

# Build index, then search
fs index ~ --exclude .cache,node_modules
fs search "*.pdf" --min-size 10MB --category document

# Launch the TUI
fs tui

# Start web dashboard and open browser
fs serve --open

# JSON output for scripting
fs disks --json
fs ps --json | jq '.[] | select(.cpu_percent > 10)'

# Shell completions
fs completions zsh > ~/.zfunc/_fs

# Daemon (background filesystem watcher)
fs daemon start
fs daemon status
fs daemon stop

# Configuration
fs config init          # create default ~/.config/fs/config.toml
fs config show          # display current config
fs config edit          # open in $EDITOR
```

---

## Architecture

`fs` is a Rust workspace with **16 crates** -- a shared core library, 12 feature crates (including a fully implemented daemon), and 3 presentation layers:

```
crates/
  core/        Shared library: config, database, indexing, search, file categorization
  finder/      File finder (fd replacement) -- uses ignore crate for .gitignore support
  grep/        Content search (rg replacement) -- uses grep-* crate family
  fuzzy/       Fuzzy matching -- nucleo-matcher
  listing/     Directory listing (eza replacement) -- git status, permissions, color
  preview/     Syntax highlighting (bat replacement) -- syntect
  usage/       Disk usage tree (dust replacement) -- jwalk parallel walk
  cleanup/     Dedup + cleanup recommendations -- blake3/xxh3 hashing
  disks/       Mount/disk info (duf replacement) -- sysinfo
  system/      System monitor (btop replacement) -- sysinfo
  procs/       Process viewer (procs replacement) -- sysinfo
  codestats/   Code statistics (tokei replacement)
  daemon/      Filesystem watcher -- notify crate (fully implemented)
  tui/         Terminal UI -- ratatui + crossterm
  server/      Web API server -- axum + tower-http
  cli/         CLI binary -- clap (the fs binary itself)
```

### Data flow

```
                    +--------+
                    |  CLI   |  clap argument parsing
                    +---+----+
                        |
         +--------------+--------------+
         |              |              |
    +----+----+   +-----+----+   +----+----+
    | Feature |   |   TUI    |   |  Server |
    | crates  |   | ratatui  |   |  axum   |
    +----+----+   +-----+----+   +----+----+
         |              |              |
         +--------------+--------------+
                        |
                   +----+----+
                   |  Core   |  config, db, indexer, search
                   +---------+
                        |
                   [ SQLite DB ]
```

---

## Tech stack

| Layer | Technology | Purpose |
|---|---|---|
| Language | Rust 2024 edition | Performance, safety |
| CLI framework | clap 4 | Argument parsing, completions |
| Database | rusqlite + r2d2 | Persistent index, FTS5 |
| File walking | jwalk, ignore | Parallel traversal, .gitignore |
| Content search | grep-searcher, grep-regex | Ripgrep internals |
| Fuzzy matching | nucleo-matcher | Same engine as Helix editor |
| Syntax highlighting | syntect | TextMate grammar support |
| Hashing | blake3, xxh3 | Fast dedup (3-phase) |
| System info | sysinfo | CPU, memory, disk, process |
| Git integration | git2 (libgit2) | File status in listings |
| Filesystem events | notify | Real-time index updates |
| Terminal UI | ratatui + crossterm | Full TUI with mouse support |
| Web server | axum + tower-http | REST API, SSE, static files |
| Web frontend | SvelteKit | Interactive dashboard |
| Progress bars | indicatif | CLI progress feedback |

---

## Development

```bash
cargo build                       # Build all crates
cargo test                        # Run all tests
cargo clippy -- -D warnings       # Lint

# Run individual commands during development
cargo run -p fs-tool -- find "*.rs"
cargo run -p fs-tool -- tui
cargo run -p fs-tool -- serve --open

# Web frontend
cd frontend && npm install && npm run dev
```

---

## License

MIT
