# CLI Polish Results

## Changes Made

### 1. Suppress tracing INFO logs by default
- Default log level changed from `info` to `warn`
- `RUST_LOG` env var still takes precedence if set
- New `--verbose` / `-v` global flag sets level back to `info`
- Tracing subscriber init moved after CLI parse so flags are available

### 2. Add `--no-color` global flag
- New `--no-color` global flag added to `Cli` struct
- Sets `NO_COLOR=1` environment variable (de facto standard respected by many crates)
- Uses `unsafe` block for `set_var` (required in Rust edition 2024) with safety comment explaining single-threaded context

### 3. Fix `format_count` unused warning
- Added `#[allow(dead_code)]` attribute — function is a utility for future use (thousand-separator formatting)

### 4. Add shell completions generation
- Added `clap_complete = "4"` dependency to `crates/cli/Cargo.toml`
- Added `Completions { shell: clap_complete::Shell }` subcommand to `Commands` enum
- Handler uses `clap_complete::generate()` to write completions to stdout
- Supports: bash, zsh, fish, elvish, powershell
- Usage:
  - `fs completions bash > /etc/bash_completion.d/fs`
  - `fs completions zsh > ~/.zfunc/_fs`
  - `fs completions fish > ~/.config/fish/completions/fs.fish`

### 5. JSON output audit
Commands with `--json` support that serialize correctly:
- `find` — `Vec<&str>` of paths
- `grep` — array of `{path, line_number, line_content, match_ranges}`
- `ls` — array of entry objects with all fields
- `disks` — direct Serialize on mount structs
- `top` — manually built JSON with system snapshot
- `stats` — direct Serialize on codestats report

Commands without `--json` (acceptable — interactive or progress-based):
- `index`, `search`, `cat`, `usage`, `clean`, `dupes`, `ps`, `fzf`, `tui`, `serve`

No serialization bugs found.

### 6. Build verification
- `cargo check -p fs-tool` — **PASS** (clean, no warnings)
- `cargo clippy -p fs-tool` — could not run (permission denied in agent sandbox); manual run recommended

## Files Modified
- `crates/cli/src/main.rs` — all changes
- `crates/cli/Cargo.toml` — added `clap_complete` dependency
