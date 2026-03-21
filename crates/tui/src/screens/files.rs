//! Files screen — file browser with syntax-highlighted preview.

use std::path::PathBuf;

use crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, ListState, Paragraph, Wrap};
use ratatui::Frame;

use super::{Action, Screen};

/// File browser screen with directory listing and syntax-highlighted preview.
pub struct FilesScreen {
    /// Current directory being browsed.
    current_dir: PathBuf,
    /// Directory entries (sorted: dirs first, then files).
    entries: Vec<fs_listing::ListEntry>,
    /// Currently selected index in the entries list.
    selected: usize,
    /// Preview lines for the currently selected file (plain text, ANSI stripped).
    preview_lines: Vec<String>,
    /// Error message to display instead of normal content.
    error: Option<String>,
}

impl FilesScreen {
    /// Create a new files screen starting in the home directory.
    pub fn new() -> Self {
        let home = dirs_home();
        let mut screen = Self {
            current_dir: home.clone(),
            entries: Vec::new(),
            selected: 0,
            preview_lines: Vec::new(),
            error: None,
        };
        screen.load_dir(&home);
        screen.load_preview();
        screen
    }

    /// Load directory entries for the given path.
    fn load_dir(&mut self, path: &PathBuf) {
        let opts = fs_listing::ListOptions {
            long: false,
            all: false,
            tree: false,
            level: 1,
            sort: fs_listing::SortField::Name,
            git: false,
        };
        match fs_listing::list(path, &opts) {
            Ok(entries) => {
                self.entries = entries;
                self.error = None;
            }
            Err(e) => {
                self.entries.clear();
                self.error = Some(format!("Error: {e}"));
            }
        }
        self.current_dir = path.clone();
        self.selected = 0;
    }

    /// Load preview for the currently selected entry.
    fn load_preview(&mut self) {
        self.preview_lines.clear();

        if self.entries.is_empty() {
            return;
        }

        let entry = &self.entries[self.selected];

        if entry.is_dir {
            // Show child summary for directories.
            self.preview_lines = dir_summary(&entry.path);
        } else {
            // Syntax-highlighted preview for files.
            let opts = fs_preview::PreviewOptions {
                line_range: Some((1, 200)),
                theme: "base16-ocean.dark".to_string(),
            };
            match fs_preview::highlight(&entry.path, opts) {
                Ok(lines) => {
                    self.preview_lines = lines
                        .into_iter()
                        .map(|hl| strip_ansi(&hl.content))
                        .collect();
                }
                Err(e) => {
                    self.preview_lines = vec![format!("Error: {e}")];
                }
            }
        }
    }

    /// Navigate into a directory (Enter key).
    fn enter_selected(&mut self) {
        if self.entries.is_empty() {
            return;
        }
        let entry = &self.entries[self.selected];
        if entry.is_dir {
            let path = entry.path.clone();
            self.load_dir(&path);
            self.load_preview();
        }
    }

    /// Navigate to parent directory (Backspace key).
    fn go_parent(&mut self) {
        if let Some(parent) = self.current_dir.parent() {
            let parent = parent.to_path_buf();
            self.load_dir(&parent);
            self.load_preview();
        }
    }
}

impl Screen for FilesScreen {
    fn handle_key(&mut self, key: KeyEvent) -> Option<Action> {
        match key.code {
            KeyCode::Char('j') | KeyCode::Down => {
                if self.selected < self.entries.len().saturating_sub(1) {
                    self.selected += 1;
                    self.load_preview();
                }
                Some(Action::None)
            }
            KeyCode::Char('k') | KeyCode::Up => {
                if self.selected > 0 {
                    self.selected = self.selected.saturating_sub(1);
                    self.load_preview();
                }
                Some(Action::None)
            }
            KeyCode::Enter => {
                self.enter_selected();
                Some(Action::None)
            }
            KeyCode::Backspace => {
                self.go_parent();
                Some(Action::None)
            }
            _ => None,
        }
    }

    fn draw(&self, frame: &mut Frame, area: Rect) {
        // 40/60 horizontal split.
        let chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(40), Constraint::Percentage(60)])
            .split(area);

        // --- Left pane: directory listing ---
        let dir_title = format!(" {} ", self.current_dir.display());
        let items: Vec<ListItem> = self
            .entries
            .iter()
            .map(|entry| {
                let size_str = if entry.is_dir {
                    " <DIR>".to_string()
                } else {
                    format!(" {}", fs_listing::columns::format_size(entry.size))
                };
                let name_style = if entry.is_dir {
                    Style::default()
                        .fg(Color::Blue)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default()
                };
                let line = Line::from(vec![
                    Span::styled(&entry.name, name_style),
                    Span::styled(size_str, Style::default().fg(Color::Gray)),
                ]);
                ListItem::new(line)
            })
            .collect();

        let file_list = List::new(items)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(Color::Gray))
                    .title(dir_title),
            )
            .highlight_style(
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            );

        let mut list_state = ListState::default();
        if !self.entries.is_empty() {
            list_state.select(Some(self.selected));
        }
        frame.render_stateful_widget(file_list, chunks[0], &mut list_state);

        // --- Right pane: preview ---
        let preview_title = if self.entries.is_empty() {
            " Preview ".to_string()
        } else {
            let entry = &self.entries[self.selected];
            format!(" {} ", entry.name)
        };

        if let Some(ref err) = self.error {
            let err_paragraph = Paragraph::new(err.as_str())
                .style(Style::default().fg(Color::Red))
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .border_style(Style::default().fg(Color::Gray))
                        .title(" Preview "),
                )
                .wrap(Wrap { trim: false });
            frame.render_widget(err_paragraph, chunks[1]);
        } else if self.preview_lines.is_empty() {
            let empty = Paragraph::new(if self.entries.is_empty() {
                "Empty directory"
            } else {
                "No preview available"
            })
            .style(Style::default().fg(Color::Gray))
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(Color::Gray))
                    .title(preview_title.as_str()),
            );
            frame.render_widget(empty, chunks[1]);
        } else {
            let lines: Vec<Line> = self
                .preview_lines
                .iter()
                .enumerate()
                .map(|(i, text)| {
                    Line::from(vec![
                        Span::styled(
                            format!("{:>4} ", i + 1),
                            Style::default().fg(Color::Gray),
                        ),
                        Span::raw(text),
                    ])
                })
                .collect();

            let preview = Paragraph::new(lines)
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .border_style(Style::default().fg(Color::Gray))
                        .title(preview_title.as_str()),
                )
                .wrap(Wrap { trim: false });
            frame.render_widget(preview, chunks[1]);
        }
    }
}

/// Get the user's home directory, falling back to root.
fn dirs_home() -> PathBuf {
    std::env::var("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("/"))
}

/// Produce a summary of a directory's children (count + total size).
fn dir_summary(path: &PathBuf) -> Vec<String> {
    let opts = fs_listing::ListOptions {
        all: true,
        ..Default::default()
    };
    match fs_listing::list(path, &opts) {
        Ok(entries) => {
            let dir_count = entries.iter().filter(|e| e.is_dir).count();
            let file_count = entries.iter().filter(|e| !e.is_dir).count();
            let total_size: u64 = entries.iter().map(|e| e.size).sum();
            vec![
                format!("{} directories, {} files", dir_count, file_count),
                format!("Total size: {}", fs_listing::columns::format_size(total_size)),
            ]
        }
        Err(e) => vec![format!("Error reading directory: {e}")],
    }
}

/// Strip ANSI escape codes from a string.
fn strip_ansi(s: &str) -> String {
    let mut result = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            // Skip until we hit a letter (end of ANSI sequence).
            for inner in chars.by_ref() {
                if inner.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            result.push(c);
        }
    }
    result
}
