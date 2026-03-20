//! File filtering by type, name pattern, extension, and more.
//!
//! Auto-detects whether a pattern should be treated as regex or glob:
//! if the pattern contains regex metacharacters it is compiled as a regex,
//! otherwise it is treated as a glob.

use globset::{Glob, GlobMatcher};
use regex::Regex;
use std::path::Path;

use crate::{FileType, FinderError};

/// A compiled pattern matcher — either regex or glob.
pub enum PatternMatcher {
    /// Regex-based pattern.
    Regex(Regex),
    /// Glob-based pattern.
    Glob(GlobMatcher),
}

impl PatternMatcher {
    /// Compile a pattern string. Auto-detects regex vs glob.
    ///
    /// If the pattern contains any of `^$|+?{}()[]\\` it is treated as regex.
    /// Otherwise it is treated as a glob (with implicit `*` wrapping if no glob chars present).
    pub fn new(pattern: &str) -> Result<Self, FinderError> {
        if is_regex_pattern(pattern) {
            let re = Regex::new(pattern).map_err(|e| FinderError::Pattern(e.to_string()))?;
            Ok(Self::Regex(re))
        } else {
            // If the pattern has no glob metacharacters, wrap with * for substring match
            let glob_pattern = if pattern.contains('*') || pattern.contains('?') || pattern.contains('[') {
                pattern.to_string()
            } else {
                format!("*{pattern}*")
            };
            let glob = Glob::new(&glob_pattern)
                .map_err(|e| FinderError::Pattern(e.to_string()))?
                .compile_matcher();
            Ok(Self::Glob(glob))
        }
    }

    /// Test whether a file name matches this pattern.
    pub fn is_match(&self, name: &str) -> bool {
        match self {
            Self::Regex(re) => re.is_match(name),
            Self::Glob(g) => g.is_match(name),
        }
    }
}

/// Returns true if the pattern looks like it contains regex metacharacters
/// beyond what glob uses.
fn is_regex_pattern(pattern: &str) -> bool {
    // These characters are regex-specific (not used in simple globs)
    pattern.contains('^')
        || pattern.contains('$')
        || pattern.contains('|')
        || pattern.contains('+')
        || pattern.contains('(')
        || pattern.contains(')')
        || pattern.contains('{')
        || pattern.contains('}')
        || pattern.contains("\\d")
        || pattern.contains("\\w")
        || pattern.contains("\\s")
}

/// Check if a directory entry matches the requested file type filter.
pub fn matches_file_type(path: &Path, file_type: &FileType, metadata: &std::fs::Metadata) -> bool {
    match file_type {
        FileType::Any => true,
        FileType::File => metadata.is_file(),
        FileType::Dir => metadata.is_dir(),
        FileType::Symlink => path.symlink_metadata().map(|m| m.is_symlink()).unwrap_or(false),
    }
}

/// Check if a path matches the extension filter.
pub fn matches_extension(path: &Path, extension: &str) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case(extension))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_glob_pattern() {
        let m = PatternMatcher::new("*.rs").unwrap();
        assert!(m.is_match("lib.rs"));
        assert!(!m.is_match("lib.py"));
    }

    #[test]
    fn test_regex_pattern() {
        let m = PatternMatcher::new("^lib\\.(rs|py)$").unwrap();
        assert!(m.is_match("lib.rs"));
        assert!(m.is_match("lib.py"));
        assert!(!m.is_match("main.rs"));
    }

    #[test]
    fn test_substring_pattern() {
        let m = PatternMatcher::new("lib").unwrap();
        assert!(m.is_match("lib.rs"));
        assert!(m.is_match("mylib.so"));
    }
}
