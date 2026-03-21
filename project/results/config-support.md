# Config Support Implementation

## Changes

### 1. `crates/core/src/config.rs` — Enhanced config module
- Added `TuiConfig` struct with `tick_rate_ms` (default: 250)
- Added `UsageConfig` struct with `default_depth` (default: 3)
- Added `DaemonConfig` struct with `enabled`, `watch_debounce_ms`, `reconcile_interval_hours`
- Added `config_path()` → `~/.config/fs/config.toml`
- Added `load_from(path)` for loading from a specific path
- Added `save(config, path)` — serializes config as TOML, creates parent dirs
- Added `create_default_config()` — writes well-commented default config file
- Added `DEFAULT_CONFIG_TOML` constant with explanatory comments
- Added 5 unit tests: default values, round-trip save/load, missing file fallback, path validation, TOML parsing

### 2. `crates/cli/src/commands/config.rs` — New CLI command module
- `show` — prints current merged config as TOML
- `path` — prints config file path
- `init` — creates default config (reports if already exists)
- `edit` — opens config in $EDITOR/$VISUAL (creates default first if needed)

### 3. `crates/cli/src/main.rs` — CLI integration
- Added `Config { action: ConfigAction }` variant to `Commands` enum
- Added `ConfigAction` subcommand enum (Show, Path, Init, Edit)
- Changed `Usage.depth` from `default_value = "3"` to `Option<usize>`, resolved from `config.usage.default_depth`
- Changed `Serve.port` from `default_value = "3141"` to `Option<u16>`, resolved from `config.server.port`
- Config loaded once at top of `main()` match block

### 4. `crates/cli/src/commands/mod.rs` — Registered config module
### 5. `crates/cli/Cargo.toml` — Added `toml.workspace = true` dependency

## Verification
- `cargo check -p fs-core` — clean
- `cargo check -p fs-tool` — clean
- `cargo test -p fs-core -- config` — 5/5 tests pass
- Pre-existing daemon crate errors unrelated to this change
