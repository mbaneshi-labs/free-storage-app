# Agent Instructions

You are implementing a feature crate for the `fs` tool — a unified CLI replacing fd, rg, fzf, dust, bat, eza, btop, procs, duf, tokei.

## Before you start
1. Read `project/contracts/SHARED_TYPES.md` for shared type contracts
2. Read `project/contracts/CLI_PATTERN.md` for CLI integration pattern
3. Read your assigned crate's existing `Cargo.toml` and `src/lib.rs`
4. Read `crates/core/src/models.rs` for existing shared types

## Your deliverables
1. **Implement the feature crate** (`src/lib.rs` + submodules) with a working public API
2. **Wire the CLI command** — update the match arm in `crates/cli/src/main.rs` (replace the "coming soon" stub with real code)
3. **Add at least one test** in the feature crate
4. **Write results** to `project/results/<crate-name>.md`

## Rules
- Only modify files in YOUR assigned crate + the CLI match arm for your command
- Do NOT modify `crates/core/` (shared types are fixed for this sprint)
- Do NOT modify other feature crates
- Use `cargo check -p <your-crate>` frequently
- Run `cargo clippy -p <your-crate> -- -D warnings` before finishing
- All public functions must have `///` doc comments
- Use `tracing` for logging, never `println!` in library code
- Errors via `thiserror` in lib, `color_eyre` only in CLI
- Keep it simple — working > perfect

## Result file format
Write to `project/results/<crate-name>.md`:
```
# <crate-name> Implementation

## Public API
<list of pub functions with signatures>

## CLI Command
<example usage and output>

## Tests
<test names and what they verify>

## Status
DONE / PARTIAL / BLOCKED (and why)
```
