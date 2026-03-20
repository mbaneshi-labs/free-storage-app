# fs-grep Implementation

## Public API

```rust
// Main search function
pub fn search(query: GrepQuery) -> Result<Vec<GrepMatch>>

// Search and return pre-formatted colored output
pub fn search_formatted(query: &GrepQuery) -> Result<String>

// Resolve file type name to extensions (e.g. "rust" -> ["rs"])
pub fn resolve_file_type(name: &str) -> Option<&'static [&'static str]>
```

### Types
```rust
pub struct GrepQuery {
    pub pattern: String,
    pub path: PathBuf,
    pub case_insensitive: bool,
    pub file_type: Option<String>,
    pub context_before: usize,
    pub context_after: usize,
}

pub struct GrepMatch {
    pub path: PathBuf,
    pub line_number: u64,
    pub line_content: String,
    pub match_ranges: Vec<Range<usize>>,
}

pub enum GrepError {
    InvalidPattern(String),
    Io(std::io::Error),
    Search(String),
}
```

### Submodules
- `fs_grep::searcher::run_search(&GrepQuery) -> Result<Vec<GrepMatch>>` - core search engine
- `fs_grep::printer::format_matches(&[GrepMatch]) -> String` - ANSI colored output
- `fs_grep::printer::format_matches_plain(&[GrepMatch]) -> String` - plain text output

## CLI Command

```bash
# Basic search
fs grep "pub fn" ./src

# Case insensitive with context
fs grep -i -B 2 -A 3 "error" .

# Filter by file type
fs grep --type rust "impl.*Display" .

# JSON output
fs grep --json "TODO" .
```

Example output:
```
src/lib.rs:78:pub fn search(query: GrepQuery) -> Result<Vec<GrepMatch>> {
src/lib.rs:83:pub fn search_formatted(query: &GrepQuery) -> Result<String> {

9 matches found.
```

## Tests

| Test | Verifies |
|------|----------|
| `search_pub_fn_in_own_crate` | Finds "pub fn" in own source; matches contain expected text; line numbers are 1-based |
| `search_case_insensitive` | Case-insensitive flag works (searches "GREPQUERY" finds "GrepQuery") |
| `search_invalid_pattern_errors` | Invalid regex `[invalid` returns `GrepError::InvalidPattern` |
| `search_nonexistent_path` | Non-existent path returns Ok(empty), not an error |
| `match_ranges_are_correct` | `match_ranges` correctly index into `line_content` to extract matched text |
| `printer_formats_output` | `format_matches` includes path, line number, and content |
| `highlight_no_ranges` | No ranges returns line unchanged |
| `highlight_single_range` | Single range wraps text in ANSI bold red |
| `highlight_multiple_ranges` | Multiple ranges each get highlighted |

## Status
DONE
