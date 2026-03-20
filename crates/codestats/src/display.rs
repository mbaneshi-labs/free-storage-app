//! Code statistics display and formatting.

use crate::CodeReport;
use std::fmt;

/// Format a number with thousand separators.
fn fmt_num(n: usize) -> String {
    let s = n.to_string();
    let mut result = String::new();
    for (i, c) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            result.push(',');
        }
        result.push(c);
    }
    result.chars().rev().collect()
}

/// A wrapper that formats a `CodeReport` as a table.
pub struct TableDisplay<'a>(pub &'a CodeReport);

impl<'a> fmt::Display for TableDisplay<'a> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let report = self.0;

        if report.languages.is_empty() {
            return writeln!(f, "No code files found.");
        }

        // Compute column widths.
        let name_w = report
            .languages
            .iter()
            .map(|l| l.name.len())
            .max()
            .unwrap_or(8)
            .max(8);

        let num_w = 10;
        let separator = format!(
            "{:<name_w$}   {:>num_w$}   {:>num_w$}   {:>num_w$}   {:>num_w$}   {:>num_w$}",
            "-".repeat(name_w),
            "-".repeat(num_w),
            "-".repeat(num_w),
            "-".repeat(num_w),
            "-".repeat(num_w),
            "-".repeat(num_w),
            name_w = name_w,
            num_w = num_w,
        );

        // Header
        writeln!(
            f,
            "{:<name_w$}   {:>num_w$}   {:>num_w$}   {:>num_w$}   {:>num_w$}   {:>num_w$}",
            "LANGUAGE",
            "FILES",
            "CODE",
            "COMMENTS",
            "BLANKS",
            "TOTAL",
            name_w = name_w,
            num_w = num_w,
        )?;
        writeln!(f, "{separator}")?;

        // Per-language rows
        for lang in &report.languages {
            writeln!(
                f,
                "{:<name_w$}   {:>num_w$}   {:>num_w$}   {:>num_w$}   {:>num_w$}   {:>num_w$}",
                lang.name,
                fmt_num(lang.files),
                fmt_num(lang.code),
                fmt_num(lang.comments),
                fmt_num(lang.blanks),
                fmt_num(lang.total()),
                name_w = name_w,
                num_w = num_w,
            )?;
        }

        // Totals
        writeln!(f, "{separator}")?;
        writeln!(
            f,
            "{:<name_w$}   {:>num_w$}   {:>num_w$}   {:>num_w$}   {:>num_w$}   {:>num_w$}",
            "Total",
            fmt_num(report.total_files),
            fmt_num(report.total_code),
            fmt_num(report.total_comments),
            fmt_num(report.total_blanks),
            fmt_num(report.total_lines),
            name_w = name_w,
            num_w = num_w,
        )?;

        Ok(())
    }
}
