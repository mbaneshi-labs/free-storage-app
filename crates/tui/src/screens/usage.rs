//! Usage screen — interactive disk usage analysis viewer.

use crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, ListState, Paragraph};
use ratatui::Frame;
use std::path::PathBuf;

use super::{Action, Screen};

/// A flattened row from the DiskTree for display purposes.
struct UsageRow {
    /// Nesting depth (0 = root).
    depth: usize,
    /// Display name of the entry.
    name: String,
    /// Absolute path (used to drill into directories).
    path: PathBuf,
    /// Total size in bytes.
    size: u64,
    /// Percentage of parent root size (0.0 – 100.0).
    percentage: f64,
    /// Whether this entry has children (is a directory we can drill into).
    has_children: bool,
}

/// Interactive disk usage analysis screen.
pub struct UsageScreen {
    /// Current directory being analyzed.
    current_path: PathBuf,
    /// Flattened rows derived from the DiskTree.
    rows: Vec<UsageRow>,
    /// Currently selected row index.
    selected: usize,
    /// Stack of parent paths for Backspace navigation.
    path_stack: Vec<PathBuf>,
    /// Whether an analysis is in progress.
    analyzing: bool,
    /// Error message, if the last analysis failed.
    error: Option<String>,
}

impl UsageScreen {
    /// Create a new usage screen, analyzing the current working directory.
    pub fn new() -> Self {
        let current_path = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("/"));
        let mut screen = Self {
            current_path: current_path.clone(),
            rows: Vec::new(),
            selected: 0,
            path_stack: Vec::new(),
            analyzing: true,
            error: None,
        };
        screen.run_analysis(&current_path);
        screen
    }

    /// Run disk usage analysis on the given path and populate rows.
    fn run_analysis(&mut self, path: &PathBuf) {
        self.analyzing = true;
        self.error = None;
        self.rows.clear();
        self.selected = 0;

        let opts = fs_usage::UsageOptions {
            max_depth: 3,
            include_hidden: false,
        };

        match fs_usage::analyze(path.as_path(), opts) {
            Ok(tree) => {
                let total_size = tree.size;
                self.flatten_tree(&tree, 0, total_size);
                self.current_path = path.clone();
                self.analyzing = false;
            }
            Err(e) => {
                self.error = Some(format!("Error: {e}"));
                self.analyzing = false;
            }
        }
    }

    /// Recursively flatten a DiskTree into the rows vec.
    fn flatten_tree(&mut self, node: &fs_usage::tree::DiskTree, depth: usize, total_size: u64) {
        let percentage = if total_size > 0 {
            (node.size as f64 / total_size as f64) * 100.0
        } else {
            0.0
        };

        self.rows.push(UsageRow {
            depth,
            name: node.name.clone(),
            path: node.path.clone(),
            size: node.size,
            percentage,
            has_children: !node.children.is_empty(),
        });

        for child in &node.children {
            self.flatten_tree(child, depth + 1, total_size);
        }
    }
}

/// Format a byte count into a human-readable string.
fn format_size(bytes: u64) -> String {
    const KB: f64 = 1_000.0;
    const MB: f64 = 1_000_000.0;
    const GB: f64 = 1_000_000_000.0;
    const TB: f64 = 1_000_000_000_000.0;

    let b = bytes as f64;
    if b >= TB {
        format!("{:.1} TB", b / TB)
    } else if b >= GB {
        format!("{:.1} GB", b / GB)
    } else if b >= MB {
        format!("{:.1} MB", b / MB)
    } else if b >= KB {
        format!("{:.0} KB", b / KB)
    } else {
        format!("{b} B")
    }
}

/// Render a proportional bar using unicode block characters.
fn render_bar(fraction: f64, max_width: usize) -> String {
    let filled = (fraction * max_width as f64).round() as usize;
    let filled = filled.min(max_width);
    "\u{2588}".repeat(filled)
}

impl Screen for UsageScreen {
    fn handle_key(&mut self, key: KeyEvent) -> Option<Action> {
        match key.code {
            // Navigate down.
            KeyCode::Char('j') | KeyCode::Down => {
                if self.selected < self.rows.len().saturating_sub(1) {
                    self.selected += 1;
                }
                Some(Action::None)
            }
            // Navigate up.
            KeyCode::Char('k') | KeyCode::Up => {
                self.selected = self.selected.saturating_sub(1);
                Some(Action::None)
            }
            // Drill into selected directory.
            KeyCode::Enter => {
                if let Some(row) = self.rows.get(self.selected) {
                    if row.has_children {
                        let new_path = row.path.clone();
                        self.path_stack.push(self.current_path.clone());
                        self.run_analysis(&new_path);
                    }
                }
                Some(Action::None)
            }
            // Go up to parent directory.
            KeyCode::Backspace => {
                if let Some(parent) = self.path_stack.pop() {
                    self.run_analysis(&parent);
                } else if let Some(parent) = self.current_path.parent().map(|p| p.to_path_buf()) {
                    self.run_analysis(&parent);
                }
                Some(Action::None)
            }
            // Refresh current analysis.
            KeyCode::Char('r') => {
                let path = self.current_path.clone();
                self.run_analysis(&path);
                Some(Action::None)
            }
            _ => None,
        }
    }

    fn draw(&self, frame: &mut Frame, area: Rect) {
        let title = format!(" Usage: {} ", self.current_path.display());
        let block = Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::DarkGray))
            .title(title);

        if self.analyzing {
            let msg = Paragraph::new("Analyzing...").block(block);
            frame.render_widget(msg, area);
            return;
        }

        if let Some(ref err) = self.error {
            let msg = Paragraph::new(err.as_str())
                .style(Style::default().fg(Color::Red))
                .block(block);
            frame.render_widget(msg, area);
            return;
        }

        if self.rows.is_empty() {
            let msg = Paragraph::new("Empty directory").block(block);
            frame.render_widget(msg, area);
            return;
        }

        // Calculate the available width for the bar.
        // Layout: "  " * depth + size(8) + " " + bar + " " + pct(5) + " " + name
        // We'll use a fixed bar width that fits reasonably.
        let bar_max_width = 20usize;

        let items: Vec<ListItem> = self
            .rows
            .iter()
            .enumerate()
            .map(|(_idx, row)| {
                let indent = "  ".repeat(row.depth);
                let size_str = format!("{:>8}", format_size(row.size));
                let pct_str = format!("{:>5.1}%", row.percentage);
                let bar = render_bar(row.percentage / 100.0, bar_max_width);

                let dir_marker = if row.has_children { "/" } else { "" };

                // Color the bar based on percentage.
                let bar_color = if row.percentage > 75.0 {
                    Color::Red
                } else if row.percentage > 40.0 {
                    Color::Yellow
                } else {
                    Color::Cyan
                };

                let name_style = if row.has_children {
                    Style::default().fg(Color::Blue).add_modifier(Modifier::BOLD)
                } else {
                    Style::default()
                };

                // Pad the bar to fixed width so columns align.
                let bar_padded = format!("{:<width$}", bar, width = bar_max_width);

                let line = Line::from(vec![
                    Span::raw(indent),
                    Span::styled(size_str, Style::default().fg(Color::Green)),
                    Span::raw(" "),
                    Span::styled(bar_padded, Style::default().fg(bar_color)),
                    Span::raw(" "),
                    Span::styled(pct_str, Style::default().fg(Color::White)),
                    Span::raw(" "),
                    Span::styled(format!("{}{}", row.name, dir_marker), name_style),
                ]);

                ListItem::new(line)
            })
            .collect();

        let list = List::new(items)
            .block(block)
            .highlight_style(Style::default().add_modifier(Modifier::REVERSED));

        let mut state = ListState::default();
        state.select(Some(self.selected));
        frame.render_stateful_widget(list, area, &mut state);
    }
}
