# fs — Product Document

## Product Vision
One unified tool for all file, directory, and system operations. Replaces 11+ CLI tools with a single Rust binary that has CLI subcommands, a rich TUI, and an embedded web dashboard.

## Target User
Developers, sysadmins, power users who currently juggle fd, rg, fzf, dust, bat, eza, htop, etc.

## Core Principles
1. **Instant** — every command must feel fast. No startup lag.
2. **Composable** — pipe-friendly, one-path-per-line output, `--json` everywhere.
3. **Unified** — consistent flags, shared config, one install.
4. **Progressive** — works without daemon/index. Index is an optimization, not a requirement.

## Architecture Summary
- 15 Rust crates in a workspace
- `fs-core` is the shared foundation (models, config, db, output)
- 12 feature crates (finder, grep, fuzzy, usage, preview, listing, system, procs, disks, codestats, cleanup, daemon)
- 3 integration crates (cli, tui, server)
- All feature crates depend only on `fs-core`, never on each other
- Feature crates expose `pub fn` APIs returning iterators or structs
- CLI/TUI/Server are thin wrappers calling feature crate APIs

## Quality Bar
- Every crate must compile with `cargo clippy -- -D warnings`
- Every public function must have a doc comment
- Every crate must have at least one integration test
- Output must match or exceed the tool it replaces
