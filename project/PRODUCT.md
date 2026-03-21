# fs -- Product Document

## Product Vision
One unified tool for all file, directory, and system operations. Replaces 11 CLI tools with a single 9.8 MB Rust binary that has 20 CLI subcommands, a rich TUI with 8 screens, and an embedded web dashboard with 4 pages. Ships with CI/CD, a background daemon, config file support, and a Homebrew formula.

## Target User
Developers, sysadmins, power users who currently juggle fd, rg, fzf, dust, bat, eza, htop, etc.

## Core Principles
1. **Instant** -- every command must feel fast. No startup lag.
2. **Composable** -- pipe-friendly, one-path-per-line output, `--json` on supported commands.
3. **Unified** -- consistent flags, shared config, one install.
4. **Progressive** -- works without daemon/index. Index is an optimization, not a requirement.

## What Shipped (v0.1.0)

### CLI Commands (20)
| Command | Replaces | --json |
|---------|----------|--------|
| `fs find` | fd | Yes |
| `fs grep` | ripgrep | Yes |
| `fs fzf` | fzf | -- |
| `fs ls` | eza | Yes |
| `fs cat` | bat | -- |
| `fs usage` | dust | -- |
| `fs clean` | ncdu | -- |
| `fs dupes` | -- | -- |
| `fs disks` | duf | Yes |
| `fs top` | btop | Yes |
| `fs ps` | procs | -- |
| `fs stats` | tokei | Yes |
| `fs index` | -- | -- |
| `fs search` | -- | -- |
| `fs tui` | -- | -- |
| `fs serve` | -- | -- |
| `fs completions` | -- | -- |
| `fs config` | -- | -- |
| `fs daemon` | -- | -- |

### TUI (8 screens)
Dashboard, Files, Find, Grep, Usage, System, Cleanup, Help -- all working with keyboard navigation and auto-refresh.

### Web Dashboard (4 pages)
Dashboard (`/`), System (`/system`), Usage (`/usage`), Files (`/files`) -- all working with auto-refresh.

### REST API (12 endpoints)
health, disks, system, ps, stats, find, usage, grep, cleanup/recommend, cleanup/dupes, ls, cat

## Architecture Summary
- 16 Rust crates in a workspace
- `fs-core` is the shared foundation (models, config, db, output)
- 12 feature crates (finder, grep, fuzzy, usage, preview, listing, system, procs, disks, codestats, cleanup, daemon)
- 3 integration crates (cli, tui, server)
- All feature crates depend only on `fs-core`, never on each other
- Feature crates expose synchronous `pub fn` APIs returning iterators or structs
- CLI/TUI/Server are thin wrappers calling feature crate APIs
- SvelteKit frontend embedded in binary via rust-embed

## Quality Metrics (actual)
- 83 tests passing (zero stubs remaining)
- 0 compile warnings (`cargo clippy -- -D warnings` clean)
- 0 compile errors
- ~6,000 lines of Rust across ~80 source files
- 9.8 MB release binary (LTO + strip)
- 131 total source files
- CI/CD via GitHub Actions (build + test + clippy on every PR)

## Quality Bar
- Every crate compiles with `cargo clippy -- -D warnings`
- Every public function has a doc comment
- Every feature crate has at least one test
- Output matches or exceeds the tool it replaces

## Known Limitations
1. ~~`fs daemon` is a stub~~ -- **Resolved in Sprint 6.** Daemon is fully implemented.
2. TUI colors optimized for dark terminals only
3. Frontend must be built before Rust compile for embedding to work
4. No Windows support (uses Unix-specific APIs)
5. CI is in place (GitHub Actions); cross-compilation targets (Linux, Windows) not yet added
