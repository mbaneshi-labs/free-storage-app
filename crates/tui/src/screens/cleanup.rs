//! Cleanup screen — recommendations viewer for large/old files and cache dirs.

use std::collections::HashSet;
use std::path::PathBuf;

use crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, ListState, Paragraph};
use ratatui::Frame;

use super::{Action, Screen};

/// Cleanup recommendations screen.
pub struct CleanupScreen {
    /// All loaded recommendations.
    recommendations: Vec<fs_cleanup::Recommendation>,
    /// Index of the currently selected item.
    selected: usize,
    /// Set of indices marked for deletion.
    marked: HashSet<usize>,
    /// Total recoverable bytes across all recommendations.
    total_recoverable: u64,
    /// Error message if loading failed.
    error: Option<String>,
}

impl CleanupScreen {
    /// Create a new cleanup screen, loading recommendations from the home directory.
    pub fn new() -> Self {
        let home = dirs_home();
        match fs_cleanup::recommend(&home) {
            Ok(recs) => {
                let total_recoverable = recs.iter().map(|r| r.size).sum();
                Self {
                    recommendations: recs,
                    selected: 0,
                    marked: HashSet::new(),
                    total_recoverable,
                    error: None,
                }
            }
            Err(e) => Self {
                recommendations: Vec::new(),
                selected: 0,
                marked: HashSet::new(),
                total_recoverable: 0,
                error: Some(format!("Error loading recommendations: {e}")),
            },
        }
    }

    /// Return the color for a recommendation kind.
    fn kind_color(kind: fs_cleanup::RecommendationKind) -> Color {
        match kind {
            fs_cleanup::RecommendationKind::LargeFile => Color::Yellow,
            fs_cleanup::RecommendationKind::OldFile => Color::Gray,
            fs_cleanup::RecommendationKind::CacheDir => Color::Cyan,
        }
    }

    /// Return a short label for a recommendation kind.
    fn kind_label(kind: fs_cleanup::RecommendationKind) -> &'static str {
        match kind {
            fs_cleanup::RecommendationKind::LargeFile => "Large File",
            fs_cleanup::RecommendationKind::OldFile => "Old File",
            fs_cleanup::RecommendationKind::CacheDir => "Cache Dir",
        }
    }
}

impl Screen for CleanupScreen {
    fn handle_key(&mut self, key: KeyEvent) -> Option<Action> {
        match key.code {
            // Navigate down.
            KeyCode::Char('j') | KeyCode::Down => {
                if self.selected < self.recommendations.len().saturating_sub(1) {
                    self.selected += 1;
                }
                Some(Action::None)
            }
            // Navigate up.
            KeyCode::Char('k') | KeyCode::Up => {
                self.selected = self.selected.saturating_sub(1);
                Some(Action::None)
            }
            // Toggle mark for deletion.
            KeyCode::Char('d') => {
                if !self.recommendations.is_empty() {
                    if self.marked.contains(&self.selected) {
                        self.marked.remove(&self.selected);
                    } else {
                        self.marked.insert(self.selected);
                    }
                }
                Some(Action::None)
            }
            // Execute deletions on marked items.
            KeyCode::Char('x') => {
                if !self.marked.is_empty() {
                    let paths: Vec<std::path::PathBuf> = self
                        .marked
                        .iter()
                        .filter_map(|&i| self.recommendations.get(i))
                        .map(|r| r.path.clone())
                        .collect();

                    match fs_cleanup::actions::trash_paths(&paths) {
                        Ok(record) => {
                            // Remove marked items from the list (in reverse order).
                            let mut indices: Vec<usize> =
                                self.marked.iter().copied().collect();
                            indices.sort_unstable_by(|a, b| b.cmp(a));
                            for idx in indices {
                                if idx < self.recommendations.len() {
                                    self.recommendations.remove(idx);
                                }
                            }
                            self.marked.clear();
                            self.total_recoverable = self
                                .recommendations
                                .iter()
                                .map(|r| r.size)
                                .sum();
                            if self.selected >= self.recommendations.len()
                                && !self.recommendations.is_empty()
                            {
                                self.selected =
                                    self.recommendations.len() - 1;
                            }
                            self.error = None;
                            let _ = record; // logged via tracing
                        }
                        Err(e) => {
                            self.error =
                                Some(format!("Trash failed: {e}"));
                        }
                    }
                }
                Some(Action::None)
            }
            _ => None,
        }
    }

    fn draw(&self, frame: &mut Frame, area: Rect) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(5), // summary stats
                Constraint::Min(5),   // recommendation list
                Constraint::Length(1), // status line
            ])
            .split(area);

        // --- Summary stats ---
        let marked_count = self.marked.len();
        let marked_size: u64 = self
            .marked
            .iter()
            .filter_map(|&i| self.recommendations.get(i))
            .map(|r| r.size)
            .sum();

        let summary_lines = if let Some(ref err) = self.error {
            vec![
                Line::from(Span::styled(
                    err.as_str(),
                    Style::default().fg(Color::Red),
                )),
            ]
        } else {
            vec![
                Line::from(vec![
                    Span::styled("Items found: ", Style::default().add_modifier(Modifier::BOLD)),
                    Span::raw(format!("{}", self.recommendations.len())),
                    Span::raw("    "),
                    Span::styled(
                        "Recoverable space: ",
                        Style::default().add_modifier(Modifier::BOLD),
                    ),
                    Span::raw(fs_cleanup::format_size(self.total_recoverable)),
                ]),
                Line::from(vec![
                    Span::styled("Marked: ", Style::default().add_modifier(Modifier::BOLD)),
                    Span::raw(format!("{marked_count}")),
                    Span::raw("    "),
                    Span::styled(
                        "Marked size: ",
                        Style::default().add_modifier(Modifier::BOLD),
                    ),
                    Span::raw(fs_cleanup::format_size(marked_size)),
                ]),
                Line::from(Span::styled(
                    "j/k: navigate  d: mark/unmark  x: trash marked items",
                    Style::default().fg(Color::Gray),
                )),
            ]
        };

        let summary = Paragraph::new(summary_lines).block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Gray))
                .title(" Cleanup Summary "),
        );
        frame.render_widget(summary, chunks[0]);

        // --- Recommendation list ---
        let items: Vec<ListItem> = self
            .recommendations
            .iter()
            .enumerate()
            .map(|(i, rec)| {
                let color = Self::kind_color(rec.kind);
                let label = Self::kind_label(rec.kind);
                let marker = if self.marked.contains(&i) { "[x] " } else { "[ ] " };
                let path_str = rec.path.display().to_string();
                let size_str = fs_cleanup::format_size(rec.size);

                let line = Line::from(vec![
                    Span::styled(
                        marker,
                        if self.marked.contains(&i) {
                            Style::default().fg(Color::Red).add_modifier(Modifier::BOLD)
                        } else {
                            Style::default().fg(Color::Gray)
                        },
                    ),
                    Span::styled(
                        format!("{label:<10}"),
                        Style::default().fg(color).add_modifier(Modifier::BOLD),
                    ),
                    Span::raw(" "),
                    Span::styled(
                        format!("{size_str:>10}"),
                        Style::default().fg(Color::White),
                    ),
                    Span::raw("  "),
                    Span::raw(path_str),
                ]);
                ListItem::new(line)
            })
            .collect();

        let list = List::new(items)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(Color::Gray))
                    .title(" Recommendations "),
            )
            .highlight_style(Style::default().add_modifier(Modifier::REVERSED));

        let mut list_state = ListState::default();
        if !self.recommendations.is_empty() {
            list_state.select(Some(self.selected));
        }
        frame.render_stateful_widget(list, chunks[1], &mut list_state);

        // --- Status line ---
        let status_text = if self.recommendations.is_empty() && self.error.is_none() {
            "No recommendations found.".to_string()
        } else {
            format!(
                " {} of {} selected | {} marked for deletion",
                self.selected + 1,
                self.recommendations.len(),
                marked_count,
            )
        };
        let status = Paragraph::new(Span::styled(
            status_text,
            Style::default().fg(Color::Gray),
        ));
        frame.render_widget(status, chunks[2]);
    }
}

/// Get the user's home directory, falling back to current directory.
fn dirs_home() -> PathBuf {
    std::env::var("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("."))
}
