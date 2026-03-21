# CLI Split: Extract per-command modules from main.rs

**Status:** Complete
**Date:** 2026-03-21

## Summary

Split the 879-line `crates/cli/src/main.rs` into 13 command modules plus a utility module. The main match dispatch now delegates to `commands::<cmd>::run(...)` calls, each 1-3 lines.

## Files created

| File | Lines | Description |
|------|-------|-------------|
| `commands/mod.rs` | 19 | Module declarations (feature-gated) |
| `commands/util.rs` | 42 | `parse_size`, `parse_category`, `format_count` helpers |
| `commands/find.rs` | 36 | `fs find` — file finder |
| `commands/grep.rs` | 40 | `fs grep` — content search |
| `commands/ls.rs` | 52 | `fs ls` — directory listing |
| `commands/cat.rs` | 43 | `fs cat` — file preview |
| `commands/usage.rs` | 14 | `fs usage` — disk usage analysis |
| `commands/clean.rs` | 54 | `fs clean` — cleanup recommendations |
| `commands/dupes.rs` | 50 | `fs dupes` — duplicate finder |
| `commands/disks.rs` | 12 | `fs disks` — mount info |
| `commands/top.rs` | 77 | `fs top` — system monitor |
| `commands/ps.rs` | 56 | `fs ps` — process viewer |
| `commands/stats.rs` | 14 | `fs stats` — code statistics |
| `commands/index.rs` | 34 | `fs index` — search index builder |
| `commands/search.rs` | 21 | `fs search` — index search |

## Files modified

| File | Before | After | Description |
|------|--------|-------|-------------|
| `main.rs` | 879 lines | 409 lines | Struct definitions + thin dispatch |

## main.rs structure (after)

- Lines 1-51: Sort enum types (`LsSortField`, `PsSortField`) with `ValueEnum` and `From` impls (added by concurrent agent, preserved)
- Lines 53-286: `Cli` struct + `Commands` enum (unchanged)
- Lines 288-292: `default_home()` helper (unchanged)
- Lines 294-409: `main()` function — init + match dispatch (each arm is 1-3 lines)

The `main()` function body is 115 lines total (init + dispatch). The match block itself is ~90 lines with each arm being a one-liner delegation except `Fzf` (stdin-based, 10 lines inline) and `Serve` (async runtime, 10 lines inline).

## Commands not extracted

- **Fzf** — reads stdin interactively; kept inline (10 lines, no feature crate to justify a module)
- **Tui** — single `fs_tui::run()?` call; kept inline
- **Serve** — tokio runtime setup; kept inline
- **Completions** — single `clap_complete::generate()` call; kept inline

## Verification

```
$ cargo check -p fs-tool
    Checking fs-tool v0.1.0
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.32s
```

No warnings. No errors.

## Notes

- The concurrent architecture review agent had already replaced stringly-typed sort fields with `ValueEnum` enums (`LsSortField`, `PsSortField`). The command modules (`ls.rs`, `ps.rs`) accept the typed `fs_listing::SortField` and `fs_procs::filter::SortField` directly; conversion happens at the call site in main.rs via `.into()`.
- Helper functions (`parse_size`, `parse_category`, `format_count`) moved to `commands/util.rs`. They are used by `commands/search.rs` via `super::util::*`.
- Each command module uses only `color_eyre::eyre::Result` and its feature crate — no shared state, making them independently testable.
