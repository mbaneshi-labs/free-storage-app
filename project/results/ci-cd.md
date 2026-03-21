# CI/CD Pipeline Results

## Files Created

- `.github/workflows/ci.yml` -- Continuous integration workflow
- `.github/workflows/release.yml` -- Release build and publish workflow

## CI Workflow (`ci.yml`)

**Triggers:** Push to `main`, pull requests targeting `main`.

### Jobs

| Job | Runner | Purpose |
|-----|--------|---------|
| `test` | ubuntu-latest, macos-latest | Rust formatting check, Clippy lints, build, and test across OS matrix |
| `frontend` | ubuntu-latest | Node.js 20 frontend: install, type-check, build |

**Rust toolchain:** 1.85 (pinned) with `clippy` and `rustfmt` components.
**Caching:** `Swatinem/rust-cache@v2` for Cargo artifacts, `actions/setup-node@v4` npm cache for frontend.

## Release Workflow (`release.yml`)

**Trigger:** Push of tags matching `v*`.

### Build Matrix

| Target | OS | Artifact Name |
|--------|----|---------------|
| `aarch64-apple-darwin` | macos-latest | `fs-macos-arm64` |
| `x86_64-apple-darwin` | macos-latest | `fs-macos-x64` |
| `x86_64-unknown-linux-gnu` | ubuntu-latest | `fs-linux-x64` |
| `aarch64-unknown-linux-gnu` | ubuntu-latest | `fs-linux-arm64` |

### Release Process

1. **Build job** -- Compiles `fs-tool` for each target, builds frontend, uploads binary artifacts.
2. **Release job** -- Downloads all artifacts, creates a GitHub Release with auto-generated release notes via `softprops/action-gh-release@v2`.

Cross-compilation for `aarch64-unknown-linux-gnu` installs `gcc-aarch64-linux-gnu` and sets the appropriate linker environment variable.

## Verification

```
$ ls .github/workflows/
ci.yml
release.yml
```

Both workflow files are in place and ready for use.
