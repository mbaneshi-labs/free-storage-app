//! Content search engine (ripgrep replacement).
//!
//! Uses the grep-* crate family from the ripgrep project for fast regex-based
//! content search across files. Uses `ignore::WalkBuilder` for parallel,
//! gitignore-aware file discovery.

pub mod printer;
pub mod searcher;

use serde::Serialize;
use std::ops::Range;
use std::path::PathBuf;

/// Errors that can occur during grep operations.
#[derive(Debug, thiserror::Error)]
pub enum GrepError {
    /// Invalid regex pattern.
    #[error("invalid pattern: {0}")]
    InvalidPattern(String),

    /// I/O error during search.
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),

    /// Search error from the grep-searcher crate.
    #[error("search error: {0}")]
    Search(String),
}

/// Result type for grep operations.
pub type Result<T> = std::result::Result<T, GrepError>;

/// A query describing what and where to search.
#[derive(Debug, Clone)]
pub struct GrepQuery {
    /// The regex pattern to search for.
    pub pattern: String,
    /// Root path to search (file or directory).
    pub path: PathBuf,
    /// Whether to search case-insensitively.
    pub case_insensitive: bool,
    /// Optional file type filter (e.g. "rust", "py", "js").
    pub file_type: Option<String>,
    /// Lines of context to show before each match.
    pub context_before: usize,
    /// Lines of context to show after each match.
    pub context_after: usize,
}

/// A serializable byte range (start..end).
#[derive(Debug, Clone, Serialize)]
pub struct MatchRange {
    pub start: usize,
    pub end: usize,
}

impl From<Range<usize>> for MatchRange {
    fn from(r: Range<usize>) -> Self {
        Self { start: r.start, end: r.end }
    }
}

impl From<&MatchRange> for Range<usize> {
    fn from(r: &MatchRange) -> Self {
        r.start..r.end
    }
}

/// A single match found in a file.
#[derive(Debug, Clone, Serialize)]
pub struct GrepMatch {
    /// Path to the file containing the match.
    pub path: PathBuf,
    /// 1-based line number.
    pub line_number: u64,
    /// Full content of the matching line (without trailing newline).
    pub line_content: String,
    /// Byte ranges within `line_content` that matched the pattern.
    pub match_ranges: Vec<MatchRange>,
}

/// Search for a pattern in files under the given path.
///
/// Returns a `Vec<GrepMatch>` with all matches found. Uses parallel directory
/// walking (via `ignore::WalkBuilder`) and the grep-searcher `Sink` API to
/// collect matches efficiently.
///
/// # Example
/// ```no_run
/// use fs_grep::{GrepQuery, search};
/// use std::path::PathBuf;
///
/// let query = GrepQuery {
///     pattern: "fn main".into(),
///     path: PathBuf::from("."),
///     case_insensitive: false,
///     file_type: Some("rust".into()),
///     context_before: 0,
///     context_after: 0,
/// };
/// let matches = search(query).unwrap();
/// for m in &matches {
///     println!("{}:{}:{}", m.path.display(), m.line_number, m.line_content);
/// }
/// ```
#[must_use = "search results should not be discarded"]
pub fn search(query: GrepQuery) -> Result<Vec<GrepMatch>> {
    searcher::run_search(&query)
}

/// Convenience: search and return formatted, colored output lines.
pub fn search_formatted(query: &GrepQuery) -> Result<String> {
    let matches = searcher::run_search(query)?;
    Ok(printer::format_matches(&matches))
}

/// Map a file type short name to extensions recognized by `ignore::types`.
///
/// Common mappings: "rust" -> rs, "py"/"python" -> py, "js" -> js, etc.
/// Returns `None` if the type is not recognized (caller can fall back to using
/// it as a raw glob).
pub fn resolve_file_type(name: &str) -> Option<&'static [&'static str]> {
    match name {
        "rust" | "rs" => Some(&["rs"]),
        "python" | "py" => Some(&["py", "pyi"]),
        "javascript" | "js" => Some(&["js", "mjs", "cjs"]),
        "typescript" | "ts" => Some(&["ts", "mts", "cts"]),
        "go" => Some(&["go"]),
        "java" => Some(&["java"]),
        "c" => Some(&["c", "h"]),
        "cpp" | "c++" | "cxx" => Some(&["cpp", "cxx", "cc", "hpp", "hxx", "hh", "h"]),
        "ruby" | "rb" => Some(&["rb"]),
        "php" => Some(&["php"]),
        "swift" => Some(&["swift"]),
        "kotlin" | "kt" => Some(&["kt", "kts"]),
        "scala" => Some(&["scala"]),
        "shell" | "sh" | "bash" => Some(&["sh", "bash", "zsh"]),
        "html" => Some(&["html", "htm"]),
        "css" => Some(&["css"]),
        "json" => Some(&["json"]),
        "yaml" | "yml" => Some(&["yaml", "yml"]),
        "toml" => Some(&["toml"]),
        "xml" => Some(&["xml"]),
        "sql" => Some(&["sql"]),
        "markdown" | "md" => Some(&["md", "markdown"]),
        "zig" => Some(&["zig"]),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_pub_fn_in_own_crate() {
        // Search for "pub fn" in this crate's own source files.
        let crate_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src");
        let query = GrepQuery {
            pattern: "pub fn".into(),
            path: crate_dir,
            case_insensitive: false,
            file_type: None,
            context_before: 0,
            context_after: 0,
        };
        let matches = search(query).expect("search should succeed");
        assert!(
            !matches.is_empty(),
            "should find at least one 'pub fn' in this crate"
        );
        // Every match should contain "pub fn"
        for m in &matches {
            assert!(
                m.line_content.contains("pub fn"),
                "match line should contain 'pub fn': {}",
                m.line_content
            );
        }
        // Should have valid line numbers
        for m in &matches {
            assert!(m.line_number > 0, "line numbers should be 1-based");
        }
    }

    #[test]
    fn search_case_insensitive() {
        let crate_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src");
        let query = GrepQuery {
            pattern: "GREPQUERY".into(),
            path: crate_dir,
            case_insensitive: true,
            file_type: None,
            context_before: 0,
            context_after: 0,
        };
        let matches = search(query).expect("search should succeed");
        assert!(
            !matches.is_empty(),
            "case-insensitive search for GREPQUERY should find GrepQuery"
        );
    }

    #[test]
    fn search_invalid_pattern_errors() {
        let crate_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src");
        let query = GrepQuery {
            pattern: "[invalid".into(),
            path: crate_dir,
            case_insensitive: false,
            file_type: None,
            context_before: 0,
            context_after: 0,
        };
        let result = search(query);
        assert!(result.is_err(), "invalid regex should return an error");
    }

    #[test]
    fn search_nonexistent_path() {
        let query = GrepQuery {
            pattern: "test".into(),
            path: PathBuf::from("/nonexistent/path/that/does/not/exist"),
            case_insensitive: false,
            file_type: None,
            context_before: 0,
            context_after: 0,
        };
        // Should succeed with empty results, not panic
        let result = search(query);
        assert!(result.is_ok());
        assert!(result.unwrap().is_empty());
    }

    #[test]
    fn match_ranges_are_correct() {
        let crate_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src");
        let query = GrepQuery {
            pattern: "GrepMatch".into(),
            path: crate_dir.clone(),
            case_insensitive: false,
            file_type: None,
            context_before: 0,
            context_after: 0,
        };
        let matches = search(query).expect("search should succeed");
        for m in &matches {
            for range in &m.match_ranges {
                let slice = &m.line_content[range.start..range.end];
                assert_eq!(slice, "GrepMatch", "match range should extract 'GrepMatch'");
            }
        }
    }

    #[test]
    fn printer_formats_output() {
        let matches = vec![GrepMatch {
            path: PathBuf::from("test.rs"),
            line_number: 42,
            line_content: "pub fn search() -> Result<()>".into(),
            match_ranges: vec![MatchRange { start: 7, end: 13 }],
        }];
        let output = printer::format_matches(&matches);
        assert!(output.contains("test.rs"));
        assert!(output.contains("42"));
        assert!(output.contains("search"));
    }
}
