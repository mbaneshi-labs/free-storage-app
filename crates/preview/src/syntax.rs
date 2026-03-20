//! Syntax highlighting using syntect.

use syntect::easy::HighlightLines;
use syntect::highlighting::{Style, ThemeSet};
use syntect::parsing::SyntaxSet;

use std::path::Path;

/// Convert a syntect `Style` to an ANSI 24-bit color escape prefix.
fn style_to_ansi(style: &Style) -> String {
    let fg = style.foreground;
    format!("\x1b[38;2;{};{};{}m", fg.r, fg.g, fg.b)
}

/// Convert a slice of syntect styled tokens into a single ANSI-colored string.
pub fn tokens_to_ansi(tokens: &[(Style, &str)]) -> String {
    let mut out = String::new();
    for (style, text) in tokens {
        out.push_str(&style_to_ansi(style));
        out.push_str(text);
    }
    out.push_str("\x1b[0m");
    out
}

/// Highlight a file's contents and return a vector of ANSI-colored line strings.
///
/// Each returned string is one line of the file with embedded ANSI color codes.
/// If the syntax cannot be detected from the extension, plain text is used.
pub fn highlight_content(
    content: &str,
    path: &Path,
    theme_name: &str,
) -> Result<Vec<String>, crate::PreviewError> {
    let ss = SyntaxSet::load_defaults_newlines();
    let ts = ThemeSet::load_defaults();

    let theme = ts
        .themes
        .get(theme_name)
        .ok_or_else(|| crate::PreviewError::ThemeNotFound(theme_name.to_string()))?;

    let syntax = path
        .extension()
        .and_then(|ext| ext.to_str())
        .and_then(|ext| ss.find_syntax_by_extension(ext))
        .unwrap_or_else(|| ss.find_syntax_plain_text());

    tracing::debug!(syntax = %syntax.name, "detected syntax");

    let mut highlighter = HighlightLines::new(syntax, theme);
    let mut lines = Vec::new();

    for line in content.lines() {
        // syntect expects lines to end with \n
        let line_with_newline = format!("{line}\n");
        let tokens = highlighter
            .highlight_line(&line_with_newline, &ss)
            .map_err(|e| crate::PreviewError::Highlight(e.to_string()))?;
        lines.push(tokens_to_ansi(&tokens));
    }

    Ok(lines)
}

/// Detect language name from file extension using syntect defaults.
pub fn detect_language(path: &Path) -> String {
    let ss = SyntaxSet::load_defaults_newlines();
    path.extension()
        .and_then(|ext| ext.to_str())
        .and_then(|ext| ss.find_syntax_by_extension(ext))
        .map(|s| s.name.clone())
        .unwrap_or_else(|| "Plain Text".to_string())
}
