//! File header display with metadata.

use std::fs;
use std::path::Path;
use std::time::UNIX_EPOCH;

/// Generate a header line for a file showing filename, language, size, and modified date.
///
/// Returns a formatted string like:
/// `--- src/main.rs | Rust | 1.2 KB | 2025-03-20 14:30 ---`
pub fn file_header(path: &Path) -> String {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.to_string_lossy().into_owned());

    let language = crate::syntax::detect_language(path);

    let (size_str, modified_str) = match fs::metadata(path) {
        Ok(meta) => {
            let size = format_size(meta.len());
            let modified = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| format_timestamp(d.as_secs() as i64))
                .unwrap_or_else(|| "unknown".to_string());
            (size, modified)
        }
        Err(_) => ("?".to_string(), "?".to_string()),
    };

    format!(
        "\x1b[1;90m--- {name} | {language} | {size_str} | {modified_str} ---\x1b[0m"
    )
}

/// Format bytes into a human-readable size.
fn format_size(bytes: u64) -> String {
    if bytes < 1_024 {
        format!("{bytes} B")
    } else if bytes < 1_048_576 {
        format!("{:.1} KB", bytes as f64 / 1_024.0)
    } else if bytes < 1_073_741_824 {
        format!("{:.1} MB", bytes as f64 / 1_048_576.0)
    } else {
        format!("{:.1} GB", bytes as f64 / 1_073_741_824.0)
    }
}

/// Format a unix timestamp into a human-readable date.
fn format_timestamp(ts: i64) -> String {
    // Simple UTC formatting without pulling in chrono
    let secs_per_day: i64 = 86400;
    let days = ts / secs_per_day;
    let remaining = ts % secs_per_day;
    let hours = remaining / 3600;
    let minutes = (remaining % 3600) / 60;

    // Days since epoch to Y-M-D (simplified)
    let (year, month, day) = days_to_ymd(days);
    format!("{year:04}-{month:02}-{day:02} {hours:02}:{minutes:02}")
}

/// Convert days since Unix epoch to (year, month, day).
fn days_to_ymd(days: i64) -> (i64, i64, i64) {
    // Algorithm from http://howardhinnant.github.io/date_algorithms.html
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y, m, d)
}
