//! Fuzzy string matching using nucleo-matcher.

use nucleo_matcher::pattern::{Atom, AtomKind, CaseMatching, Normalization};
use nucleo_matcher::{Config, Matcher, Utf32Str};

/// Returns a fuzzy match score if `pattern` matches `item`, or `None` if no match.
pub fn score(pattern: &str, item: &str) -> Option<u32> {
    if pattern.is_empty() {
        return Some(0);
    }

    let mut matcher = Matcher::new(Config::DEFAULT.match_paths());
    let atom = Atom::new(
        pattern,
        CaseMatching::Smart,
        Normalization::Smart,
        AtomKind::Fuzzy,
        false,
    );

    let mut buf = Vec::new();
    let haystack = Utf32Str::new(item, &mut buf);
    atom.score(haystack, &mut matcher).map(|s| s as u32)
}

/// Returns indices of matching characters in `item` for the given `pattern`.
pub fn match_indices(pattern: &str, item: &str) -> Vec<u32> {
    if pattern.is_empty() {
        return Vec::new();
    }

    let mut matcher = Matcher::new(Config::DEFAULT.match_paths());
    let atom = Atom::new(
        pattern,
        CaseMatching::Smart,
        Normalization::Smart,
        AtomKind::Fuzzy,
        false,
    );

    let mut buf = Vec::new();
    let haystack = Utf32Str::new(item, &mut buf);
    let mut indices = Vec::new();
    atom.indices(haystack, &mut matcher, &mut indices);
    indices
}

/// Filters items by `pattern` and returns `(original_index, score)` pairs,
/// sorted by score descending (best match first).
pub fn filter_and_sort(pattern: &str, items: &[String]) -> Vec<(usize, u32)> {
    if pattern.is_empty() {
        return items.iter().enumerate().map(|(i, _)| (i, 0)).collect();
    }

    let mut results: Vec<(usize, u32)> = items
        .iter()
        .enumerate()
        .filter_map(|(i, item)| score(pattern, item).map(|s| (i, s)))
        .collect();

    results.sort_by(|a, b| b.1.cmp(&a.1));
    results
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_score_matching() {
        let s = score("main", "main.rs");
        assert!(s.is_some(), "Expected 'main' to match 'main.rs'");
        assert!(s.unwrap() > 0, "Expected a positive score");
    }

    #[test]
    fn test_score_no_match() {
        let s = score("xyz", "main.rs");
        assert!(s.is_none(), "Expected 'xyz' not to match 'main.rs'");
    }

    #[test]
    fn test_filter_and_sort() {
        let items = vec![
            "README.md".to_string(),
            "main.rs".to_string(),
            "lib.rs".to_string(),
            "maintenance.log".to_string(),
        ];
        let results = filter_and_sort("main", &items);
        assert!(!results.is_empty());
        // "main.rs" should be in the results
        assert!(results.iter().any(|(i, _)| *i == 1));
    }

    #[test]
    fn test_empty_pattern_returns_all() {
        let items = vec!["a.rs".to_string(), "b.rs".to_string()];
        let results = filter_and_sort("", &items);
        assert_eq!(results.len(), 2);
    }
}
