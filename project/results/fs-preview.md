# fs-preview Implementation

## Public API

```rust
pub fn highlight(path: &Path, opts: PreviewOptions) -> Result<Vec<HighlightedLine>, PreviewError>
```

Supporting types:
- `PreviewOptions { line_range: Option<(usize, usize)>, theme: String }` — default theme: `"base16-ocean.dark"`
- `HighlightedLine { line_number: usize, content: String }` — content has ANSI color codes
- `PreviewError` — `Io`, `ThemeNotFound`, `Highlight` variants

Submodule APIs:
- `syntax::highlight_content(content: &str, path: &Path, theme_name: &str) -> Result<Vec<String>, PreviewError>`
- `syntax::detect_language(path: &Path) -> String`
- `header::file_header(path: &Path) -> String`

## CLI Command

```
# View a file with syntax highlighting
fs cat src/main.rs

# View specific line range
fs cat src/main.rs --line-range 10:20

# View multiple files
fs cat Cargo.toml src/lib.rs
```

Output: header line (filename, language, size, modified date) followed by numbered, syntax-highlighted lines.

## Tests

- `test_highlight_rs_file` — creates a temporary .rs file, highlights it, verifies 3 lines returned with correct line numbers and ANSI escape codes, checks content contains "fn" and "println"
- `test_highlight_with_line_range` — creates a 10-line file, requests lines 3-5, verifies exactly 3 lines returned with correct line numbers

## Status
DONE
