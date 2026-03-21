//! Display formatting for disk usage output.
//!
//! Formats a `DiskTree` in the style of `dust`, with proportional bars
//! and percentages.

use crate::tree::DiskTree;
use fs_core::format::human_bytes as format_size;

/// Maximum width for the size bar (in characters).
const BAR_WIDTH: usize = 40;

/// Render a proportional bar using unicode block characters.
fn render_bar(fraction: f64) -> String {
    let filled = (fraction * BAR_WIDTH as f64).round() as usize;
    let filled = filled.min(BAR_WIDTH);
    let bar: String = "\u{2588}".repeat(filled);
    bar
}

/// Format a `DiskTree` for display on the terminal, in the style of `dust`.
///
/// Returns a string containing the full formatted output.
pub fn format_tree(tree: &DiskTree) -> String {
    let total_size = tree.size;
    let mut lines: Vec<String> = Vec::new();

    // Collect all rows (children first, then root).
    collect_lines(tree, total_size, &mut lines, 0, true);

    lines.join("\n")
}

/// Recursively collect formatted lines for the tree.
///
/// Children are printed first (bottom-up style like dust), then the current node.
fn collect_lines(
    node: &DiskTree,
    total_size: u64,
    lines: &mut Vec<String>,
    depth: usize,
    is_root: bool,
) {
    // Process children first (deepest nodes print first in dust style).
    let child_count = node.children.len();
    for (i, child) in node.children.iter().enumerate() {
        let is_first_child = i == 0;
        collect_lines(child, total_size, lines, depth + 1, false);
        let _ = is_first_child;
    }

    // Format this node.
    let fraction = if total_size > 0 {
        node.size as f64 / total_size as f64
    } else {
        0.0
    };
    let percent = (fraction * 100.0).round() as u32;
    let bar = render_bar(fraction);
    let size_str = format_size(node.size);

    // Build the tree connector.
    let connector = if is_root {
        if child_count > 0 {
            format!("{}\u{250c}\u{2500}\u{2534}", "  ".repeat(depth))
        } else {
            format!("{}\u{2500}\u{2500}\u{2500}", "  ".repeat(depth))
        }
    } else {
        let prefix = "  ".repeat(depth.saturating_sub(1));
        if depth > 0 {
            format!("{}\u{251c}\u{2500}\u{2500}", prefix)
        } else {
            format!("{}\u{251c}\u{2500}\u{2500}", prefix)
        }
    };

    let display_name = if is_root { "." } else { &node.name };

    lines.push(format!(
        "{size_str:>8} {connector} {display_name:<16} {bar:<width$} {percent:>3}%",
        width = BAR_WIDTH,
    ));
}
