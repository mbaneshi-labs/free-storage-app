# Homebrew Formula for `fs`

This directory contains the Homebrew formula for installing the `fs` tool.

## Setting up the tap

To use this formula, users need to tap this repository first:

```bash
brew tap mbaneshi-labs/tap https://github.com/mbaneshi-labs/free-storage-app
brew install fs
```

## Publishing as a proper Homebrew tap

For a cleaner setup, create a dedicated tap repository:

1. Create a new GitHub repo named `homebrew-tap` under the `mbaneshi-labs` organization.
2. Copy `fs.rb` into that repository's root (or a `Formula/` directory).
3. Users can then install with:

```bash
brew tap mbaneshi-labs/tap
brew install fs
```

Homebrew automatically resolves `mbaneshi-labs/tap` to `https://github.com/mbaneshi-labs/homebrew-tap`.

## Updating the formula

When releasing a new version:

1. Create a new GitHub release with a tag (e.g., `v0.2.0`).
2. Download the tarball and compute its sha256:
   ```bash
   curl -sL https://github.com/mbaneshi-labs/free-storage-app/archive/refs/tags/v0.2.0.tar.gz | shasum -a 256
   ```
3. Update `url` and `sha256` in `fs.rb`.
4. Optionally update the `version` field if it does not match the tag.

## Requirements

The formula depends on:

- **Rust** (build-time) -- compiles the `fs` binary
- **Node.js** (build-time) -- builds the SvelteKit web frontend
