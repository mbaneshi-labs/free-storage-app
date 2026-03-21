# fs-fuzzy Implementation

## Public API
- `pub fn score(pattern: &str, item: &str) -> Option<u32>` -- fuzzy match score via nucleo-matcher, None if no match
- `pub fn match_indices(pattern: &str, item: &str) -> Vec<u32>` -- character indices that matched the pattern
- `pub fn filter_and_sort(pattern: &str, items: &[String]) -> Vec<(usize, u32)>` -- filter + sort by score descending
- `pub fn pick(items: Vec<String>) -> Result<Option<String>>` -- full-screen interactive TUI picker

## Modules
- `matcher` -- fuzzy scoring and filtering using `nucleo_matcher` (Atom with Smart case, Smart normalization, Fuzzy kind)
- `picker` -- interactive ratatui + crossterm TUI with input line, highlighted matches, scrollable list

## Picker Keybinds
- Type characters to filter
- Up/Down or Ctrl-k/Ctrl-j to navigate
- Enter to select
- Esc or Ctrl-C to cancel
- Backspace to delete filter characters

## CLI Command
```
# Pipe any line-based input into fzf
fs find "*.rs" | fs fzf

# Select from arbitrary list
echo -e "foo\nbar\nbaz" | fs fzf
```
- Reads all lines from stdin
- Launches interactive picker
- Prints selected item to stdout
- Exits 130 on cancel (Ctrl-C convention), 1 on empty input

## Tests (4 passing)
- `test_score_matching` -- "main" vs "main.rs" returns Some with positive score
- `test_score_no_match` -- "xyz" vs "main.rs" returns None
- `test_filter_and_sort` -- filters list, "main.rs" present in results for pattern "main"
- `test_empty_pattern_returns_all` -- empty pattern returns all items

## Files Modified
- `crates/fuzzy/src/matcher.rs` -- new, fuzzy scoring implementation
- `crates/fuzzy/src/picker.rs` -- new, interactive TUI picker
- `crates/fuzzy/src/lib.rs` -- updated with re-exports
- `crates/fuzzy/Cargo.toml` -- added color-eyre dependency
- `crates/cli/src/main.rs` -- wired Commands::Fzf to read stdin and launch picker

## Verification
- `cargo check -p fs-fuzzy` -- pass
- `cargo check -p fs-tool` -- pass
- `cargo test -p fs-fuzzy` -- 4/4 pass
