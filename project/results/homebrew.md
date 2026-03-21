# Homebrew Formula -- Results

## What was done

### 1. Created `HomebrewFormula/fs.rb`
- Full Homebrew formula for the `fs` tool
- Downloads the v0.1.0 tarball from GitHub releases
- Build-time dependencies: `rust` and `node`
- Build steps: frontend (`npm ci && npm run build`), then Rust binary (`cargo build --release -p fs-tool`)
- Installs the `fs` binary and generates shell completions for bash, zsh, and fish
- Includes a basic test block (`fs --version`)

### 2. Updated `README.md`
- Added a "Homebrew (macOS/Linux)" install section above the existing "From source" section
- Instructions: `brew tap mbaneshi-labs/tap` then `brew install fs`

### 3. Created `HomebrewFormula/README.md`
- Documents how to set up and use the tap
- Explains how to publish as a proper `homebrew-tap` repository
- Covers the formula update workflow for new releases

### 4. sha256 placeholder
The sha256 in the formula is a placeholder. To fill it in, run:

```bash
curl -sL https://github.com/mbaneshi-labs/free-storage-app/archive/refs/tags/v0.1.0.tar.gz | shasum -a 256
```

Then replace the `sha256` line in `HomebrewFormula/fs.rb` with the actual hash.

## Files created / modified

| File | Action |
|---|---|
| `HomebrewFormula/fs.rb` | Created -- Homebrew formula |
| `HomebrewFormula/README.md` | Created -- Tap setup documentation |
| `README.md` | Modified -- Added Homebrew install section |

## Next steps

1. **Compute the real sha256** by running the curl command above and updating `fs.rb`.
2. **Create a dedicated tap repo** (`mbaneshi-labs/homebrew-tap`) on GitHub and copy `fs.rb` into it so that `brew tap mbaneshi-labs/tap` resolves automatically.
3. **Test the formula** locally:
   ```bash
   brew install --build-from-source ./HomebrewFormula/fs.rb
   ```
4. **Automate updates** -- consider adding a GitHub Actions workflow that updates the formula sha256 and version on each new release.
