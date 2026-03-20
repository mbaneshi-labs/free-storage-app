//! Find screen — interactive file finder.

use crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, ListState, Paragraph};
use ratatui::Frame;
use std::path::PathBuf;

use super::{Action, Screen};

/// Find screen state.
pub struct FindScreen {
    /// Current search input string.
    input: String,
    /// Cursor position within the input string.
    cursor: usize,
    /// Search results from the last query.
    results: Vec<fs_finder::FindResult>,
    /// Currently selected result index.
    selected: usize,
    /// Error message from last search, if any.
    error: Option<String>,
    /// Root directory to search from.
    search_root: PathBuf,
}

impl FindScreen {
    /// Create a new find screen, searching from the home directory.
    pub fn new() -> Self {
        let search_root = dirs_home().unwrap_or_else(|| PathBuf::from("."));
        Self {
            input: String::new(),
            cursor: 0,
            results: Vec::new(),
            selected: 0,
            error: None,
            search_root,
        }
    }

    /// Execute the find search with the current input.
    fn execute_search(&mut self) {
        let query = fs_finder::FindQuery {
            pattern: if self.input.is_empty() {
                None
            } else {
                Some(self.input.clone())
            },
            path: self.search_root.clone(),
            max_depth: Some(5),
            ..Default::default()
        };
        match fs_finder::find(query) {
            Ok(results) => {
                self.results = results;
                self.error = None;
                self.selected = 0;
            }
            Err(e) => {
                self.error = Some(format!("Error: {e}"));
                self.results.clear();
                self.selected = 0;
            }
        }
    }
}

/// Get the user's home directory.
fn dirs_home() -> Option<PathBuf> {
    std::env::var_os("HOME").map(PathBuf::from)
}

impl Screen for FindScreen {
    fn handle_key(&mut self, key: KeyEvent) -> Option<Action> {
        match key.code {
            // Execute search
            KeyCode::Enter => {
                self.execute_search();
                Some(Action::None)
            }
            // Clear input
            KeyCode::Esc => {
                self.input.clear();
                self.cursor = 0;
                self.results.clear();
                self.error = None;
                self.selected = 0;
                Some(Action::None)
            }
            // Navigate results
            KeyCode::Down => {
                if self.selected < self.results.len().saturating_sub(1) {
                    self.selected += 1;
                }
                Some(Action::None)
            }
            KeyCode::Up => {
                self.selected = self.selected.saturating_sub(1);
                Some(Action::None)
            }
            // Backspace deletes character before cursor
            KeyCode::Backspace => {
                if self.cursor > 0 {
                    self.cursor -= 1;
                    self.input.remove(self.cursor);
                }
                Some(Action::None)
            }
            // Delete key removes character at cursor
            KeyCode::Delete => {
                if self.cursor < self.input.len() {
                    self.input.remove(self.cursor);
                }
                Some(Action::None)
            }
            // Left/Right for cursor movement
            KeyCode::Left => {
                self.cursor = self.cursor.saturating_sub(1);
                Some(Action::None)
            }
            KeyCode::Right => {
                if self.cursor < self.input.len() {
                    self.cursor += 1;
                }
                Some(Action::None)
            }
            // Type characters to build pattern; j/k navigate when results exist
            KeyCode::Char(c) => {
                if (c == 'j' || c == 'k') && !self.results.is_empty() && self.input.is_empty() {
                    // j/k navigate results when input is empty
                    match c {
                        'j' => {
                            if self.selected < self.results.len().saturating_sub(1) {
                                self.selected += 1;
                            }
                        }
                        'k' => {
                            self.selected = self.selected.saturating_sub(1);
                        }
                        _ => unreachable!(),
                    }
                } else {
                    // Normal character input
                    self.input.insert(self.cursor, c);
                    self.cursor += 1;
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
                Constraint::Length(3), // input bar
                Constraint::Min(3),   // results list
            ])
            .split(area);

        // --- Input bar ---
        let input_display = Line::from(vec![
            Span::styled(
                "Pattern: ",
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(&self.input),
        ]);
        let hint = if self.input.is_empty() {
            " (type pattern, Enter to search, Esc to clear) "
        } else {
            " (Enter to search) "
        };
        let input_widget = Paragraph::new(input_display).block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Cyan))
                .title(" Find ")
                .title_bottom(Line::from(hint).centered()),
        );
        frame.render_widget(input_widget, chunks[0]);

        // Place cursor in the input field
        frame.set_cursor_position((
            chunks[0].x + 1 + "Pattern: ".len() as u16 + self.cursor as u16,
            chunks[0].y + 1,
        ));

        // --- Results list ---
        if let Some(ref err) = self.error {
            let err_widget = Paragraph::new(err.as_str())
                .style(Style::default().fg(Color::Red))
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .border_style(Style::default().fg(Color::DarkGray))
                        .title(" Results "),
                );
            frame.render_widget(err_widget, chunks[1]);
        } else if self.results.is_empty() {
            let empty_msg = if self.input.is_empty() {
                "Enter a pattern and press Enter to search"
            } else {
                "No results. Press Enter to search."
            };
            let empty_widget = Paragraph::new(empty_msg)
                .style(Style::default().fg(Color::DarkGray))
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .border_style(Style::default().fg(Color::DarkGray))
                        .title(" Results (0) "),
                );
            frame.render_widget(empty_widget, chunks[1]);
        } else {
            let items: Vec<ListItem> = self
                .results
                .iter()
                .enumerate()
                .map(|(i, r)| {
                    let style = if r.is_dir {
                        Style::default().fg(Color::Blue)
                    } else if r.is_symlink {
                        Style::default().fg(Color::Magenta)
                    } else {
                        Style::default()
                    };
                    let marker = if r.is_dir {
                        "/"
                    } else if r.is_symlink {
                        "@"
                    } else {
                        ""
                    };
                    let display = format!("{}{}", r.path.display(), marker);
                    let line_style = if i == self.selected {
                        style.add_modifier(Modifier::REVERSED)
                    } else {
                        style
                    };
                    ListItem::new(display).style(line_style)
                })
                .collect();

            let title = format!(" Results ({}) ", self.results.len());
            let list = List::new(items).block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(Color::DarkGray))
                    .title(title),
            );

            let mut state = ListState::default();
            state.select(Some(self.selected));
            frame.render_stateful_widget(list, chunks[1], &mut state);
        }
    }
}
