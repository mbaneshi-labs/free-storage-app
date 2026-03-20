//! Grep screen — content search with results.

use crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, ListState, Paragraph};
use ratatui::Frame;
use std::path::PathBuf;

use super::{Action, Screen};

/// Grep screen state.
pub struct GrepScreen {
    /// Current search pattern input.
    input: String,
    /// Search results.
    results: Vec<fs_grep::GrepMatch>,
    /// Currently selected result index.
    selected: usize,
    /// Whether a search is in progress (or was just executed).
    searching: bool,
    /// Error message from last search, if any.
    error: Option<String>,
    /// Directory to search in.
    search_dir: PathBuf,
}

impl GrepScreen {
    /// Create a new grep screen.
    pub fn new() -> Self {
        let search_dir = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        Self {
            input: String::new(),
            results: Vec::new(),
            selected: 0,
            searching: false,
            error: None,
            search_dir,
        }
    }

    /// Execute a grep search with the current input pattern.
    fn execute_search(&mut self) {
        if self.input.is_empty() {
            self.results.clear();
            self.selected = 0;
            self.error = None;
            return;
        }

        self.searching = true;
        self.error = None;

        let query = fs_grep::GrepQuery {
            pattern: self.input.clone(),
            path: self.search_dir.clone(),
            case_insensitive: false,
            file_type: None,
            context_before: 0,
            context_after: 0,
        };

        match fs_grep::search(query) {
            Ok(matches) => {
                self.results = matches;
                self.selected = 0;
            }
            Err(e) => {
                self.error = Some(e.to_string());
                self.results.clear();
                self.selected = 0;
            }
        }

        self.searching = false;
    }
}

impl Screen for GrepScreen {
    fn handle_key(&mut self, key: KeyEvent) -> Option<Action> {
        match key.code {
            KeyCode::Enter => {
                self.execute_search();
                Some(Action::None)
            }
            KeyCode::Esc => {
                self.input.clear();
                self.results.clear();
                self.selected = 0;
                self.error = None;
                Some(Action::None)
            }
            KeyCode::Backspace => {
                self.input.pop();
                Some(Action::None)
            }
            KeyCode::Char('j') | KeyCode::Down
                if !self.results.is_empty() =>
            {
                if self.selected < self.results.len().saturating_sub(1) {
                    self.selected += 1;
                }
                Some(Action::None)
            }
            KeyCode::Char('k') | KeyCode::Up
                if !self.results.is_empty() =>
            {
                self.selected = self.selected.saturating_sub(1);
                Some(Action::None)
            }
            KeyCode::Char(c) => {
                self.input.push(c);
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
        let input_display = format!(" {}", self.input);
        let cursor_indicator = if self.input.is_empty() {
            "type pattern, Enter to search"
        } else {
            ""
        };

        let input_spans = if self.input.is_empty() {
            vec![
                Span::styled(" ", Style::default()),
                Span::styled(
                    cursor_indicator,
                    Style::default().fg(Color::DarkGray),
                ),
            ]
        } else {
            vec![
                Span::styled(&input_display, Style::default().fg(Color::White)),
                Span::styled("_", Style::default().fg(Color::Gray)),
            ]
        };

        let input_paragraph = Paragraph::new(Line::from(input_spans)).block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Cyan))
                .title(" Grep Pattern "),
        );
        frame.render_widget(input_paragraph, chunks[0]);

        // --- Results area ---
        if let Some(ref err) = self.error {
            let error_msg = Paragraph::new(format!("Error: {}", err))
                .style(Style::default().fg(Color::Red))
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .border_style(Style::default().fg(Color::DarkGray))
                        .title(" Results "),
                );
            frame.render_widget(error_msg, chunks[1]);
            return;
        }

        if self.results.is_empty() {
            let status = if self.searching {
                "Searching..."
            } else if self.input.is_empty() {
                "Enter a regex pattern and press Enter to search"
            } else {
                "No matches found"
            };
            let empty_msg = Paragraph::new(status)
                .style(Style::default().fg(Color::DarkGray))
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .border_style(Style::default().fg(Color::DarkGray))
                        .title(" Results "),
                );
            frame.render_widget(empty_msg, chunks[1]);
            return;
        }

        let title = format!(" Results ({} matches) ", self.results.len());

        let items: Vec<ListItem> = self
            .results
            .iter()
            .map(|m| {
                let path_str = m.path.display().to_string();
                let spans = vec![
                    Span::styled(
                        path_str,
                        Style::default()
                            .fg(Color::Magenta)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(":", Style::default().fg(Color::DarkGray)),
                    Span::styled(
                        m.line_number.to_string(),
                        Style::default().fg(Color::Yellow),
                    ),
                    Span::styled(":", Style::default().fg(Color::DarkGray)),
                    Span::styled(
                        m.line_content.clone(),
                        Style::default().fg(Color::White),
                    ),
                ];
                ListItem::new(Line::from(spans))
            })
            .collect();

        let list = List::new(items)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(Color::DarkGray))
                    .title(title),
            )
            .highlight_style(
                Style::default()
                    .bg(Color::DarkGray)
                    .add_modifier(Modifier::BOLD),
            )
            .highlight_symbol(">> ");

        let mut state = ListState::default();
        state.select(Some(self.selected));
        frame.render_stateful_widget(list, chunks[1], &mut state);
    }
}
