//! Code statistics (tokei replacement).
//!
//! Line counting by language, powered by the `tokei` library.

pub mod display;

use serde::{Deserialize, Serialize};
use std::path::Path;

/// Errors that can occur during code statistics gathering.
#[derive(Debug, thiserror::Error)]
pub enum CodeStatsError {
    /// The provided path does not exist.
    #[error("path does not exist: {0}")]
    PathNotFound(String),
}

/// Statistics for a single programming language.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LanguageStats {
    /// Name of the language.
    pub name: String,
    /// Number of files for this language.
    pub files: usize,
    /// Lines of code (excluding comments and blanks).
    pub code: usize,
    /// Comment lines.
    pub comments: usize,
    /// Blank lines.
    pub blanks: usize,
}

impl LanguageStats {
    /// Total lines (code + comments + blanks).
    pub fn total(&self) -> usize {
        self.code + self.comments + self.blanks
    }
}

/// Aggregate code statistics report for a directory.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeReport {
    /// Total lines of code across all languages.
    pub total_code: usize,
    /// Total comment lines across all languages.
    pub total_comments: usize,
    /// Total blank lines across all languages.
    pub total_blanks: usize,
    /// Total lines (code + comments + blanks).
    pub total_lines: usize,
    /// Total number of files analyzed.
    pub total_files: usize,
    /// Per-language breakdown, sorted by code lines descending.
    pub languages: Vec<LanguageStats>,
}

/// Count code statistics for the given path.
///
/// Uses tokei to analyze all recognized programming languages in the directory.
///
/// # Errors
///
/// Returns `CodeStatsError::PathNotFound` if the path does not exist.
pub fn count(path: &Path) -> Result<CodeReport, CodeStatsError> {
    if !path.exists() {
        return Err(CodeStatsError::PathNotFound(
            path.display().to_string(),
        ));
    }

    tracing::info!("counting code statistics for {}", path.display());

    let mut languages = tokei::Languages::new();
    languages.get_statistics(&[path], &[], &tokei::Config::default());

    let mut lang_stats: Vec<LanguageStats> = languages
        .iter()
        .filter(|(_, lang)| !lang.is_empty())
        .map(|(lang_type, lang)| LanguageStats {
            name: lang_type.to_string(),
            files: lang.reports.len(),
            code: lang.code,
            comments: lang.comments,
            blanks: lang.blanks,
        })
        .collect();

    // Sort by code lines descending.
    lang_stats.sort_by(|a, b| b.code.cmp(&a.code));

    let total_code: usize = lang_stats.iter().map(|l| l.code).sum();
    let total_comments: usize = lang_stats.iter().map(|l| l.comments).sum();
    let total_blanks: usize = lang_stats.iter().map(|l| l.blanks).sum();
    let total_files: usize = lang_stats.iter().map(|l| l.files).sum();

    Ok(CodeReport {
        total_code,
        total_comments,
        total_blanks,
        total_lines: total_code + total_comments + total_blanks,
        total_files,
        languages: lang_stats,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn count_own_workspace_has_rust() {
        // Count the workspace root — it must contain Rust files with code > 0.
        let workspace_root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        let report = count(workspace_root).expect("should succeed on workspace root");

        let rust = report
            .languages
            .iter()
            .find(|l| l.name == "Rust");

        assert!(
            rust.is_some(),
            "Rust should appear in code statistics for the workspace"
        );
        let rust = rust.unwrap();
        assert!(
            rust.code > 0,
            "Rust code lines should be > 0, got {}",
            rust.code
        );
        assert!(
            rust.files > 0,
            "Rust file count should be > 0, got {}",
            rust.files
        );
        assert!(
            report.total_lines > 0,
            "Total lines should be > 0, got {}",
            report.total_lines
        );
    }

    #[test]
    fn count_nonexistent_path_errors() {
        let result = count(Path::new("/nonexistent/path/that/does/not/exist"));
        assert!(result.is_err());
    }
}
