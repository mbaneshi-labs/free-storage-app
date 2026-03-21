# TUI Polish — Color & Layout Fixes

## Summary

Replaced all `Color::DarkGray` usage across the TUI crate with visible alternatives (`Color::Gray`, `Color::Cyan`, `Color::White`) so that text and borders are readable on dark terminal backgrounds. Fixed the status bar clock that was completely invisible (same fg and bg color).

## Changes Made

### 1. Dashboard disk table (dashboard.rs)
- **No code change needed.** Investigated the disk table Row construction at lines 150-171: it correctly calls `fs_system::format_bytes(d.used_bytes)` and `fs_system::format_bytes(d.available_bytes)`. The `MountInfo` struct in `fs_disks` properly populates these fields via `sysinfo::Disk::total_space()` and `available_space()`. The dashboard was already using `Color::Gray` for borders (fixed in a prior pass). Values will show correctly as long as the system reports non-zero disk sizes.

### 2. Color fixes — DarkGray replaced across all screens

| File | Occurrences | What changed |
|------|-------------|-------------|
| `screens/files.rs` | 7 | Borders, size text, line numbers, empty-state text -> `Color::Gray`; highlight style -> `Color::Cyan` + BOLD |
| `screens/find.rs` | 4 | Borders, placeholder text, error borders -> `Color::Gray` |
| `screens/grep.rs` | 7 | Borders, placeholder text, separator colons -> `Color::Gray`; highlight bg -> `Color::Cyan` fg |
| `screens/usage.rs` | 1 | Outer block border -> `Color::Gray` |
| `screens/system.rs` | 4 | CPU gauge border, sparkline border, memory gauge border, process table border -> `Color::Gray` |
| `screens/cleanup.rs` | 5 | Summary border, help text, unmarked checkbox, recommendations border, status line -> `Color::Gray` |
| `screens/help.rs` | 2 | Dim style variable, border -> `Color::Gray` |
| `theme.rs` | 3 | `tab_inactive`, `status_bar` bg, `border` -> `Color::Gray` |
| `widgets/status_bar.rs` | 1 | Clock text was `fg(Color::Rgb(60,60,70))` on `bg(Color::Rgb(60,60,70))` (invisible) -> `Color::White` |

### 3. Color palette now in use

- **Borders:** `Color::Gray`
- **Normal text:** `Color::White` or default
- **Highlighted/selected:** `Color::Cyan` with `Modifier::BOLD`
- **Titles:** `Color::Cyan`
- **Error text:** `Color::Red`
- **Success/positive:** `Color::Green`
- **Warning:** `Color::Yellow`
- **Muted/secondary:** `Color::Gray`

### 4. Build verification

`cargo check -p fs-tui` reports zero TUI-specific errors. There is a pre-existing bug in the `fs-fuzzy` dependency (swapped arguments to `nucleo-matcher` API) that prevents a full build, but it is unrelated to TUI code.

## Files Modified

- `/Users/bm/free-storage-app/crates/tui/src/screens/files.rs`
- `/Users/bm/free-storage-app/crates/tui/src/screens/find.rs`
- `/Users/bm/free-storage-app/crates/tui/src/screens/grep.rs`
- `/Users/bm/free-storage-app/crates/tui/src/screens/usage.rs`
- `/Users/bm/free-storage-app/crates/tui/src/screens/system.rs`
- `/Users/bm/free-storage-app/crates/tui/src/screens/cleanup.rs`
- `/Users/bm/free-storage-app/crates/tui/src/screens/help.rs`
- `/Users/bm/free-storage-app/crates/tui/src/theme.rs`
- `/Users/bm/free-storage-app/crates/tui/src/widgets/status_bar.rs`
