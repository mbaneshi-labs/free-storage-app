//! Disk information display and formatting.
//!
//! Provides a formatted table with aligned columns and colored usage bars.

use crate::MountInfo;
use bytesize::ByteSize;

/// Width of the usage bar in characters.
const BAR_WIDTH: usize = 20;

/// Format a list of [`MountInfo`] as an aligned table with colored usage bars.
///
/// Returns a `String` containing the full table, ready to print.
pub fn format_table(mounts: &[MountInfo]) -> String {
    if mounts.is_empty() {
        return String::from("No mounted filesystems found.");
    }

    // Compute column widths based on content
    let name_w = mounts
        .iter()
        .map(|m| m.name.len())
        .max()
        .unwrap_or(4)
        .max(10);
    let mp_w = mounts
        .iter()
        .map(|m| m.mount_point.len())
        .max()
        .unwrap_or(5)
        .max(10);
    let fs_w = mounts
        .iter()
        .map(|m| m.fs_type.len())
        .max()
        .unwrap_or(4)
        .max(4);

    let mut out = String::new();

    // Header
    out.push_str(&format!(
        "{:<name_w$}  {:<mp_w$}  {:<fs_w$}  {:>8}  {:>8}  {:>8}  {:>5}  {:<bar_w$}  {}\n",
        "DEVICE",
        "MOUNTED ON",
        "TYPE",
        "SIZE",
        "USED",
        "AVAIL",
        "USE%",
        "BAR",
        "REM",
        name_w = name_w,
        mp_w = mp_w,
        fs_w = fs_w,
        bar_w = BAR_WIDTH,
    ));

    // Separator
    let total_w = name_w + 2 + mp_w + 2 + fs_w + 2 + 8 + 2 + 8 + 2 + 8 + 2 + 5 + 2 + BAR_WIDTH + 2 + 3;
    out.push_str(&"─".repeat(total_w));
    out.push('\n');

    // Rows
    for m in mounts {
        let bar = usage_bar(m.use_percent);
        let rem = if m.is_removable { "yes" } else { " no" };

        out.push_str(&format!(
            "{:<name_w$}  {:<mp_w$}  {:<fs_w$}  {:>8}  {:>8}  {:>8}  {:>4.1}%  {}  {}\n",
            m.name,
            m.mount_point,
            m.fs_type,
            format_bytes(m.total_bytes),
            format_bytes(m.used_bytes),
            format_bytes(m.available_bytes),
            m.use_percent,
            bar,
            rem,
            name_w = name_w,
            mp_w = mp_w,
            fs_w = fs_w,
        ));
    }

    out
}

/// Create a colored usage bar string.
///
/// The bar uses ANSI colors:
/// - Green for usage <= 60%
/// - Yellow for usage <= 80%
/// - Red for usage > 80%
fn usage_bar(percent: f64) -> String {
    let filled = ((percent / 100.0) * BAR_WIDTH as f64).round() as usize;
    let filled = filled.min(BAR_WIDTH);
    let empty = BAR_WIDTH - filled;

    let color_code = if percent > 80.0 {
        "\x1b[31m" // red
    } else if percent > 60.0 {
        "\x1b[33m" // yellow
    } else {
        "\x1b[32m" // green
    };

    format!(
        "{color_code}{}\x1b[90m{}\x1b[0m",
        "█".repeat(filled),
        "░".repeat(empty),
    )
}

/// Format bytes into a human-readable string.
fn format_bytes(bytes: u64) -> String {
    if bytes == 0 {
        return "0 B".to_string();
    }
    ByteSize(bytes).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_table_empty() {
        let result = format_table(&[]);
        assert_eq!(result, "No mounted filesystems found.");
    }

    #[test]
    fn test_usage_bar_contains_ansi() {
        let bar = usage_bar(50.0);
        assert!(bar.contains("\x1b[32m"), "50% should be green");

        let bar = usage_bar(70.0);
        assert!(bar.contains("\x1b[33m"), "70% should be yellow");

        let bar = usage_bar(90.0);
        assert!(bar.contains("\x1b[31m"), "90% should be red");
    }
}
