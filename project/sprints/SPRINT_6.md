# Sprint 6 — CI/CD + Daemon + Config

## Goal
Make the project production-ready: automated CI, cross-platform builds, background daemon, and user configuration.

## Rationale
CI/CD is highest ROI — every future change gets auto-tested. Daemon completes the last stub. Config makes it customizable.

## Tasks

### Task 1: GitHub Actions CI
- .github/workflows/ci.yml
- On push/PR: cargo test, cargo clippy, cargo fmt --check, frontend build
- Matrix: ubuntu-latest, macos-latest
- Cache cargo registry + target dir for speed

### Task 2: GitHub Actions Release
- .github/workflows/release.yml
- On tag push (v*): build release binaries for:
  - macOS ARM64 (aarch64-apple-darwin)
  - macOS x86_64 (x86_64-apple-darwin)
  - Linux x86_64 (x86_64-unknown-linux-gnu)
  - Linux ARM64 (aarch64-unknown-linux-gnu)
- Upload all binaries to GitHub Release
- Include frontend build in the binary (npm ci && npm run build before cargo build)

### Task 3: fs daemon implementation
- Implement crates/daemon/src/lib.rs
- Use notify-rs to watch configured directories
- Debounce events (500ms)
- On file create/modify/delete: update SQLite index incrementally
- IPC via Unix socket for CLI queries
- Commands: fs daemon start, fs daemon stop, fs daemon status
- Wire into CLI

### Task 4: Config file support
- ~/.config/fs/config.toml
- Settings: scan roots, exclude patterns, server port, theme, default depth
- fs config show — print current config
- fs config edit — open in $EDITOR
- Wire into all commands that need defaults

### Task 5: Homebrew formula
- Create Formula/fs.rb for Homebrew tap
- Create a homebrew-tap repo or add to the main repo
- Install: brew tap mbaneshi-labs/tap && brew install fs
