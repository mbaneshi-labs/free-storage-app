# fs-codestats Implementation

## Public API
```rust
pub fn count(path: &Path) -> Result<CodeReport, CodeStatsError>

pub struct CodeReport {
    pub total_code: usize,
    pub total_comments: usize,
    pub total_blanks: usize,
    pub total_lines: usize,
    pub total_files: usize,
    pub languages: Vec<LanguageStats>,
}

pub struct LanguageStats {
    pub name: String,
    pub files: usize,
    pub code: usize,
    pub comments: usize,
    pub blanks: usize,
}

impl LanguageStats {
    pub fn total(&self) -> usize
}

pub struct display::TableDisplay<'a>(pub &'a CodeReport)  // impl Display
```

## CLI Command
```
# Table output
fs stats .
fs stats /path/to/project

# JSON output
fs stats --json .
```

Example output:
```
LANGUAGE       FILES         CODE     COMMENTS       BLANKS        TOTAL
--------   ----------   ----------   ----------   ----------   ----------
Rust               42        1,234          300          200        1,734
TOML               15          180           20           40          240
--------   ----------   ----------   ----------   ----------   ----------
Total              57        1,414          320          240        1,974
```

## Tests
- `count_own_workspace_has_rust` — counts the workspace root, verifies Rust appears with code > 0 and files > 0
- `count_nonexistent_path_errors` — verifies PathNotFound error for invalid paths

## Status
DONE
