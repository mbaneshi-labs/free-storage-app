//! Files screen — file browser with syntax-highlighted preview.

use std::path::PathBuf;

use crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, ListState, Paragraph, Wrap};
use ratatui::Frame;

use super::{Action, Screen};

/// Input mode for the file browser.
#[derive(Debug, Clone, PartialEq, Eq)]
enum InputMode {
    /// Normal browsing mode.
    Normal,
    /// Renaming the selected file.
    Rename(String),
    /// Creating a new file or directory.
    Create(String),
    /// Confirm deletion of the selected file.
    ConfirmDelete,
}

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
    /// Current input mode.
    mode: InputMode,
    /// Status message shown temporarily after an action.
    status_msg: Option<String>,
    /// Set of selected indices for bulk operations.
    marked: std::collections::HashSet<usize>,
    /// Yank buffer for copy/cut operations.
    yank: Option<(PathBuf, bool)>, // (path, is_cut)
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
            mode: InputMode::Normal,
            status_msg: None,
            marked: std::collections::HashSet::new(),
            yank: None,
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

    /// Handle keys in rename mode.
    fn handle_rename_key(&mut self, key: KeyEvent) -> Option<Action> {
        let buf = match &mut self.mode {
            InputMode::Rename(b) => b,
            _ => return None,
        };
        match key.code {
            KeyCode::Esc => {
                self.mode = InputMode::Normal;
            }
            KeyCode::Enter => {
                let new_name = buf.clone();
                self.mode = InputMode::Normal;
                if let Some(entry) = self.entries.get(self.selected) {
                    let dst = self.current_dir.join(&new_name);
                    match fs_cleanup::actions::move_path(&entry.path, &dst) {
                        Ok(_) => {
                            self.status_msg = Some(format!("Renamed to {new_name}"));
                            self.reload();
                        }
                        Err(e) => {
                            self.error = Some(format!("Rename failed: {e}"));
                        }
                    }
                }
            }
            KeyCode::Backspace => {
                buf.pop();
            }
            KeyCode::Char(c) => {
                buf.push(c);
            }
            _ => {}
        }
        Some(Action::None)
    }

    /// Handle keys in create mode.
    fn handle_create_key(&mut self, key: KeyEvent) -> Option<Action> {
        let buf = match &mut self.mode {
            InputMode::Create(b) => b,
            _ => return None,
        };
        match key.code {
            KeyCode::Esc => {
                self.mode = InputMode::Normal;
            }
            KeyCode::Enter => {
                let name = buf.clone();
                self.mode = InputMode::Normal;
                let path = self.current_dir.join(&name);
                // If name ends with /, create directory; else create file.
                let result = if name.ends_with('/') {
                    fs_cleanup::actions::mkdir(&path)
                        .map(|_| ())
                } else {
                    std::fs::File::create(&path)
                        .map(|_| ())
                        .map_err(|e| fs_cleanup::CleanupError::Io(e))
                };
                match result {
                    Ok(()) => {
                        self.status_msg = Some(format!("Created {name}"));
                        self.reload();
                    }
                    Err(e) => {
                        self.error = Some(format!("Create failed: {e}"));
                    }
                }
            }
            KeyCode::Backspace => {
                buf.pop();
            }
            KeyCode::Char(c) => {
                buf.push(c);
            }
            _ => {}
        }
        Some(Action::None)
    }

    /// Handle keys in delete confirmation mode.
    fn handle_confirm_delete_key(&mut self, key: KeyEvent) -> Option<Action> {
        match key.code {
            KeyCode::Char('y') | KeyCode::Enter => {
                self.mode = InputMode::Normal;
                let paths: Vec<PathBuf> = if self.marked.is_empty() {
                    self.entries
                        .get(self.selected)
                        .map(|e| vec![e.path.clone()])
                        .unwrap_or_default()
                } else {
                    self.marked
                        .iter()
                        .filter_map(|&i| self.entries.get(i))
                        .map(|e| e.path.clone())
                        .collect()
                };

                if !paths.is_empty() {
                    match fs_cleanup::actions::trash_paths(&paths) {
                        Ok(record) => {
                            self.status_msg = Some(format!(
                                "Trashed {} item(s)",
                                record.paths.len(),
                            ));
                            self.marked.clear();
                            self.reload();
                        }
                        Err(e) => {
                            self.error = Some(format!("Trash failed: {e}"));
                        }
                    }
                }
            }
            _ => {
                self.mode = InputMode::Normal;
                self.status_msg = Some("Delete cancelled".to_string());
            }
        }
        Some(Action::None)
    }

    /// Paste yanked/cut file into current directory.
    fn paste(&mut self) {
        let Some((src, is_cut)) = self.yank.take() else {
            self.status_msg = Some("Nothing to paste".to_string());
            return;
        };

        let result = if is_cut {
            fs_cleanup::actions::move_path(&src, &self.current_dir)
        } else {
            fs_cleanup::actions::copy_path(&src, &self.current_dir)
        };

        match result {
            Ok(_) => {
                let verb = if is_cut { "Moved" } else { "Copied" };
                self.status_msg = Some(format!(
                    "{verb} {}",
                    src.file_name()
                        .unwrap_or_default()
                        .to_string_lossy(),
                ));
                self.reload();
            }
            Err(e) => {
                // Put it back so user can retry.
                self.yank = Some((src, is_cut));
                self.error = Some(format!("Paste failed: {e}"));
            }
        }
    }

    /// Reload the current directory listing.
    fn reload(&mut self) {
        let dir = self.current_dir.clone();
        self.load_dir(&dir);
        if self.selected >= self.entries.len() && !self.entries.is_empty() {
            self.selected = self.entries.len() - 1;
        }
        self.load_preview();
    }
}

impl Screen for FilesScreen {
    fn handle_key(&mut self, key: KeyEvent) -> Option<Action> {
        match &self.mode {
            InputMode::Rename(_) => {
                return self.handle_rename_key(key);
            }
            InputMode::Create(_) => {
                return self.handle_create_key(key);
            }
            InputMode::ConfirmDelete => {
                return self.handle_confirm_delete_key(key);
            }
            InputMode::Normal => {}
        }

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
            // Toggle selection for bulk ops.
            KeyCode::Char(' ') => {
                if !self.entries.is_empty() {
                    if self.marked.contains(&self.selected) {
                        self.marked.remove(&self.selected);
                    } else {
                        self.marked.insert(self.selected);
                    }
                }
                Some(Action::None)
            }
            // Rename selected file.
            KeyCode::Char('r') => {
                if let Some(entry) = self.entries.get(self.selected) {
                    self.mode = InputMode::Rename(entry.name.clone());
                }
                Some(Action::None)
            }
            // Delete selected (or marked) to trash.
            KeyCode::Char('d') | KeyCode::Delete => {
                if !self.entries.is_empty() {
                    self.mode = InputMode::ConfirmDelete;
                }
                Some(Action::None)
            }
            // Create new file/directory.
            KeyCode::Char('a') => {
                self.mode = InputMode::Create(String::new());
                Some(Action::None)
            }
            // Yank (copy) selected file.
            KeyCode::Char('y') => {
                if let Some(entry) = self.entries.get(self.selected) {
                    self.yank = Some((entry.path.clone(), false));
                    self.status_msg = Some(format!("Yanked: {}", entry.name));
                }
                Some(Action::None)
            }
            // Cut selected file.
            KeyCode::Char('x') => {
                if let Some(entry) = self.entries.get(self.selected) {
                    self.yank = Some((entry.path.clone(), true));
                    self.status_msg = Some(format!("Cut: {}", entry.name));
                }
                Some(Action::None)
            }
            // Paste yanked file into current directory.
            KeyCode::Char('p') => {
                self.paste();
                Some(Action::None)
            }
            _ => None,
        }
    }

    fn draw(&self, frame: &mut Frame, area: Rect) {
        // Vertical: main content + status/input line.
        let outer = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(1), Constraint::Length(1)])
            .split(area);

        // Draw status/input line at bottom.
        let status_text = match &self.mode {
            InputMode::Rename(buf) => {
                format!("Rename: {buf}|  (Enter=confirm, Esc=cancel)")
            }
            InputMode::Create(buf) => {
                format!("Create: {buf}|  (end with / for dir, Enter=confirm, Esc=cancel)")
            }
            InputMode::ConfirmDelete => {
                let count = if self.marked.is_empty() { 1 } else { self.marked.len() };
                format!("Delete {count} item(s) to trash? (y=yes, any other key=cancel)")
            }
            InputMode::Normal => {
                if let Some(ref msg) = self.status_msg {
                    msg.clone()
                } else {
                    let sel = if self.marked.is_empty() {
                        String::new()
                    } else {
                        format!("  {} selected", self.marked.len())
                    };
                    let yank = if let Some((ref p, cut)) = self.yank {
                        let verb = if cut { "cut" } else { "yank" };
                        format!("  [{verb}: {}]", p.file_name().unwrap_or_default().to_string_lossy())
                    } else {
                        String::new()
                    };
                    format!(
                        "r:rename d:delete a:create y:yank x:cut p:paste Space:select{sel}{yank}"
                    )
                }
            }
        };
        let status_style = match &self.mode {
            InputMode::ConfirmDelete => Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
            InputMode::Rename(_) | InputMode::Create(_) => Style::default().fg(Color::Yellow),
            InputMode::Normal => Style::default().fg(Color::Gray),
        };
        frame.render_widget(
            Paragraph::new(Span::styled(status_text, status_style)),
            outer[1],
        );

        // 40/60 horizontal split for file list / preview.
        let chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(40), Constraint::Percentage(60)])
            .split(outer[0]);

        // --- Left pane: directory listing ---
        let dir_title = format!(" {} ", self.current_dir.display());
        let items: Vec<ListItem> = self
            .entries
            .iter()
            .enumerate()
            .map(|(i, entry)| {
                let marker = if self.marked.contains(&i) { "* " } else { "  " };
                let size_str = if entry.is_dir {
                    " <DIR>".to_string()
                } else {
                    format!(" {}", fs_listing::columns::format_size(entry.size))
                };
                let name_style = if self.marked.contains(&i) {
                    Style::default()
                        .fg(Color::Yellow)
                        .add_modifier(Modifier::BOLD)
                } else if entry.is_dir {
                    Style::default()
                        .fg(Color::Blue)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default()
                };
                let line = Line::from(vec![
                    Span::styled(
                        marker,
                        Style::default().fg(Color::Yellow),
                    ),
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
