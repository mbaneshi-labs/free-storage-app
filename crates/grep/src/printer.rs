//! Search result formatting and display.
//!
//! Formats `GrepMatch` results with ANSI color highlighting on matched
//! portions. Output follows the standard `path:line:content` format
//! familiar from ripgrep/grep.

use crate::{GrepMatch, MatchRange};
use std::fmt::Write;

// ANSI color codes
const MAGENTA: &str = "\x1b[35m";
const GREEN: &str = "\x1b[32m";
const RED_BOLD: &str = "\x1b[1;31m";
const RESET: &str = "\x1b[0m";

/// Format a list of matches with ANSI colors.
///
/// Output format: `path:line_number:content` with the path in magenta,
/// line number in green, and matched portions in bold red.
pub fn format_matches(matches: &[GrepMatch]) -> String {
    let mut output = String::new();
    let mut last_path: Option<&std::path::Path> = None;

    for m in matches {
        // Print a blank separator line between different files
        if let Some(prev) = last_path {
            if prev != m.path {
                output.push('\n');
            }
        }
        last_path = Some(&m.path);

        let _ = write!(
            output,
            "{MAGENTA}{}{RESET}:{GREEN}{}{RESET}:{}",
            m.path.display(),
            m.line_number,
            highlight_line(&m.line_content, &m.match_ranges),
        );
        output.push('\n');
    }

    output
}

/// Format a list of matches without ANSI colors (plain text).
///
/// Useful for piped output or `--json` mode.
pub fn format_matches_plain(matches: &[GrepMatch]) -> String {
    let mut output = String::new();

    for m in matches {
        let _ = writeln!(
            output,
            "{}:{}:{}",
            m.path.display(),
            m.line_number,
            m.line_content,
        );
    }

    output
}

/// Highlight matched ranges within a line using ANSI bold red.
fn highlight_line(line: &str, ranges: &[MatchRange]) -> String {
    if ranges.is_empty() {
        return line.to_string();
    }

    let mut result = String::with_capacity(line.len() + ranges.len() * 20);
    let mut last_end = 0;

    for range in ranges {
        let start = range.start.min(line.len());
        let end = range.end.min(line.len());

        if start > last_end {
            result.push_str(&line[last_end..start]);
        }
        result.push_str(RED_BOLD);
        result.push_str(&line[start..end]);
        result.push_str(RESET);
        last_end = end;
    }

    if last_end < line.len() {
        result.push_str(&line[last_end..]);
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn highlight_no_ranges() {
        assert_eq!(highlight_line("hello world", &[]), "hello world");
    }

    #[test]
    fn highlight_single_range() {
        let result = highlight_line("hello world", &[MatchRange { start: 0, end: 5 }]);
        assert!(result.contains(RED_BOLD));
        assert!(result.contains("hello"));
        assert!(result.contains(RESET));
    }

    #[test]
    fn highlight_multiple_ranges() {
        let result = highlight_line("foo bar baz", &[MatchRange { start: 0, end: 3 }, MatchRange { start: 8, end: 11 }]);
        // Should have two highlighted sections
        let count = result.matches(RED_BOLD).count();
        assert_eq!(count, 2);
    }
}
