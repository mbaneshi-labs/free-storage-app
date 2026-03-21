//! Syntax-highlighted file preview (bat replacement).
//!
//! Uses syntect for highlighting. Main entry point: [`highlight`].

pub mod header;
pub mod syntax;

use std::fs;
use std::path::Path;

/// Errors that can occur during file preview.
#[derive(Debug, thiserror::Error)]
pub enum PreviewError {
    /// Failed to read the file.
    #[error("failed to read file: {0}")]
    Io(#[from] std::io::Error),

    /// The requested theme was not found.
    #[error("theme not found: {0}")]
    ThemeNotFound(String),

    /// Syntax highlighting failed.
    #[error("highlighting error: {0}")]
    Highlight(String),
}

/// Options for the preview/highlight operation.
#[derive(Debug, Clone)]
pub struct PreviewOptions {
    /// Optional line range (start, end) — 1-based, inclusive.
    pub line_range: Option<(usize, usize)>,
    /// Syntect theme name.
    pub theme: String,
}

impl Default for PreviewOptions {
    fn default() -> Self {
        Self {
            line_range: None,
            theme: "base16-ocean.dark".to_string(),
        }
    }
}

/// A single highlighted line of output.
#[derive(Debug, Clone, serde::Serialize)]
pub struct HighlightedLine {
    /// 1-based line number.
    pub line_number: usize,
    /// The line content with ANSI color codes.
    pub content: String,
}

/// Highlight a file and return styled lines.
///
/// Reads the file at `path`, applies syntax highlighting, and returns
/// a vector of [`HighlightedLine`] structs. If `opts.line_range` is set,
/// only lines within that range (1-based, inclusive) are returned.
///
/// # Errors
///
/// Returns [`PreviewError`] if the file cannot be read, the theme is
/// not found, or highlighting fails.
pub fn highlight(path: &Path, opts: PreviewOptions) -> Result<Vec<HighlightedLine>, PreviewError> {
    let content = fs::read_to_string(path)?;

    tracing::debug!(path = %path.display(), "highlighting file");

    let all_lines = syntax::highlight_content(&content, path, &opts.theme)?;

    let (start, end) = match opts.line_range {
        Some((s, e)) => (s.max(1), e.min(all_lines.len())),
        None => (1, all_lines.len()),
    };

    let result = all_lines
        .into_iter()
        .enumerate()
        .filter_map(|(i, content)| {
            let line_num = i + 1; // 1-based
            if line_num >= start && line_num <= end {
                Some(HighlightedLine {
                    line_number: line_num,
                    content,
                })
            } else {
                None
            }
        })
        .collect();

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn test_highlight_rs_file() {
        // Create a temporary .rs file
        let dir = std::env::temp_dir().join("fs-preview-test");
        let _ = fs::create_dir_all(&dir);
        let file_path = dir.join("example.rs");
        {
            let mut f = fs::File::create(&file_path).unwrap();
            writeln!(f, "fn main() {{").unwrap();
            writeln!(f, "    println!(\"hello\");").unwrap();
            writeln!(f, "}}").unwrap();
        }

        let opts = PreviewOptions::default();
        let lines = highlight(&file_path, opts).unwrap();

        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0].line_number, 1);
        assert_eq!(lines[1].line_number, 2);
        assert_eq!(lines[2].line_number, 3);

        // Each line should contain ANSI escape codes
        for line in &lines {
            assert!(
                line.content.contains("\x1b["),
                "line {} should contain ANSI codes",
                line.line_number
            );
        }

        // Content should contain the original text (amid ANSI codes)
        assert!(lines[0].content.contains("fn"));
        assert!(lines[1].content.contains("println"));

        // Clean up
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_highlight_with_line_range() {
        let dir = std::env::temp_dir().join("fs-preview-test-range");
        let _ = fs::create_dir_all(&dir);
        let file_path = dir.join("range.rs");
        {
            let mut f = fs::File::create(&file_path).unwrap();
            for i in 1..=10 {
                writeln!(f, "// line {i}").unwrap();
            }
        }

        let opts = PreviewOptions {
            line_range: Some((3, 5)),
            ..Default::default()
        };
        let lines = highlight(&file_path, opts).unwrap();

        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0].line_number, 3);
        assert_eq!(lines[1].line_number, 4);
        assert_eq!(lines[2].line_number, 5);

        let _ = fs::remove_dir_all(&dir);
    }
}
