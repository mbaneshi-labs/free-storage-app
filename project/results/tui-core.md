# TUI Core Framework Implementation

## Public API
- `pub fn run() -> Result<()>` — entry point that sets up terminal, runs event loop, restores on exit/panic

## Architecture
- **Elm-style event loop**: crossterm polling thread -> mpsc channel -> App dispatch
- **Screen trait**: `handle_key()`, `tick()`, `draw()` with `Action` return type
- **8 tabs**: Dashboard, Files, Find, Grep, Usage, System, Cleanup, Help
- **Global keybinds**: q/Ctrl-C quit, 1-7 tab switch, ? help, Tab/Shift-Tab cycle

## Files Created
- `crates/tui/src/event.rs` — Event enum + EventHandler with background polling thread (250ms tick)
- `crates/tui/src/theme.rs` — Theme struct with default_theme() (cyan active, dark gray borders, etc.)
- `crates/tui/src/app.rs` — App state, global keybind handling, tab switching, draw layout
- `crates/tui/src/screens/mod.rs` — Screen trait + Action enum
- `crates/tui/src/screens/dashboard.rs` — Live system overview (hostname, OS, uptime, CPU gauge, memory gauge, disk table); refreshes every 4 ticks (1s)
- `crates/tui/src/screens/help.rs` — Static keybinding reference
- `crates/tui/src/screens/files.rs` — Placeholder ("Coming soon")
- `crates/tui/src/screens/find.rs` — Placeholder
- `crates/tui/src/screens/grep.rs` — Placeholder
- `crates/tui/src/screens/usage.rs` — Placeholder
- `crates/tui/src/screens/system.rs` — Placeholder
- `crates/tui/src/screens/cleanup.rs` — Placeholder
- `crates/tui/src/widgets/mod.rs` — Widget module
- `crates/tui/src/widgets/tab_bar.rs` — Horizontal tab bar with numbered labels
- `crates/tui/src/widgets/status_bar.rs` — Bottom bar with keybind hints + clock

## Files Deleted
- `crates/tui/src/app.rs` (old stub)
- `crates/tui/src/event.rs` (old stub)
- `crates/tui/src/ui.rs` (old stub)

## CLI Command
```
fs tui
```
Launches the full-screen TUI. Already wired in `crates/cli/src/main.rs` (Commands::Tui arm calls `fs_tui::run()`).

## Tests
No unit tests added (TUI is inherently interactive). The Screen trait and App struct are testable but the primary verification is `cargo check`.

## Verification
- `cargo check -p fs-tui` — clean (0 errors, 0 warnings)
- `cargo check -p fs-tool` — clean (CLI compiles with TUI integration)

## Status
DONE
