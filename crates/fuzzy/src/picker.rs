//! Interactive picker UI for fuzzy selection.

use std::io;

use crossterm::{
    cursor,
    event::{self, Event, KeyCode, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Constraint, Layout};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, Paragraph};
use ratatui::Terminal;

use crate::matcher;

/// Launch a full-screen interactive fuzzy picker.
///
/// Returns the selected item, or `None` if the user cancelled (Esc / Ctrl-C).
pub fn pick(items: Vec<String>) -> color_eyre::eyre::Result<Option<String>> {
    // Set up terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, cursor::Hide)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let result = run_picker(&mut terminal, &items);

    // Restore terminal — always, even on error
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen, cursor::Show)?;

    result
}

fn run_picker(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    items: &[String],
) -> color_eyre::eyre::Result<Option<String>> {
    let mut pattern = String::new();
    let mut selected: usize = 0;
    let mut filtered: Vec<(usize, u32)> = matcher::filter_and_sort("", items);

    loop {
        // Draw UI
        terminal.draw(|frame| {
            let area = frame.area();
            let chunks = Layout::vertical([
                Constraint::Length(3), // input
                Constraint::Min(1),   // list
                Constraint::Length(1), // status bar
            ])
            .split(area);

            // Input line
            let input_text = format!("> {pattern}");
            let input = Paragraph::new(input_text)
                .style(Style::default().fg(Color::Yellow))
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .title(" Fuzzy Find "),
                );
            frame.render_widget(input, chunks[0]);

            // Filtered list
            let visible_height = chunks[1].height as usize;
            let total = filtered.len();

            // Ensure selected is in bounds
            let sel = if total == 0 { 0 } else { selected.min(total - 1) };

            // Calculate scroll offset to keep selection visible
            let scroll_offset = if sel >= visible_height {
                sel - visible_height + 1
            } else {
                0
            };

            let list_items: Vec<ListItem> = filtered
                .iter()
                .skip(scroll_offset)
                .take(visible_height)
                .enumerate()
                .map(|(display_idx, (orig_idx, _score))| {
                    let item_str = &items[*orig_idx];
                    let actual_idx = display_idx + scroll_offset;
                    let is_selected = actual_idx == sel;

                    // Build highlighted spans
                    let indices = matcher::match_indices(&pattern, item_str);
                    let index_set: std::collections::HashSet<u32> =
                        indices.into_iter().collect();

                    let mut spans: Vec<Span> = Vec::new();
                    // Selection indicator
                    if is_selected {
                        spans.push(Span::styled(
                            "▸ ",
                            Style::default()
                                .fg(Color::Cyan)
                                .add_modifier(Modifier::BOLD),
                        ));
                    } else {
                        spans.push(Span::raw("  "));
                    }

                    for (ci, ch) in item_str.chars().enumerate() {
                        if index_set.contains(&(ci as u32)) {
                            spans.push(Span::styled(
                                ch.to_string(),
                                Style::default()
                                    .fg(Color::Red)
                                    .add_modifier(Modifier::BOLD),
                            ));
                        } else if is_selected {
                            spans.push(Span::styled(
                                ch.to_string(),
                                Style::default().fg(Color::White),
                            ));
                        } else {
                            spans.push(Span::raw(ch.to_string()));
                        }
                    }

                    let line = Line::from(spans);
                    if is_selected {
                        ListItem::new(line)
                            .style(Style::default().bg(Color::DarkGray))
                    } else {
                        ListItem::new(line)
                    }
                })
                .collect();

            let list = List::new(list_items);
            frame.render_widget(list, chunks[1]);

            // Status bar
            let status = format!("  {}/{}", total, items.len());
            let status_bar =
                Paragraph::new(status).style(Style::default().fg(Color::DarkGray));
            frame.render_widget(status_bar, chunks[2]);
        })?;

        // Handle input
        if event::poll(std::time::Duration::from_millis(50))? {
            if let Event::Key(key) = event::read()? {
                let total = filtered.len();
                match key.code {
                    KeyCode::Esc => return Ok(None),
                    KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                        return Ok(None);
                    }
                    KeyCode::Enter => {
                        if total > 0 {
                            let sel = selected.min(total - 1);
                            let (orig_idx, _) = filtered[sel];
                            return Ok(Some(items[orig_idx].clone()));
                        }
                        return Ok(None);
                    }
                    KeyCode::Up | KeyCode::BackTab => {
                        if total > 0 {
                            selected = if selected == 0 { total - 1 } else { selected - 1 };
                        }
                    }
                    KeyCode::Down | KeyCode::Tab => {
                        if total > 0 {
                            selected = if selected + 1 >= total { 0 } else { selected + 1 };
                        }
                    }
                    KeyCode::Char('k') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                        if total > 0 {
                            selected = if selected == 0 { total - 1 } else { selected - 1 };
                        }
                    }
                    KeyCode::Char('j') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                        if total > 0 {
                            selected = if selected + 1 >= total { 0 } else { selected + 1 };
                        }
                    }
                    KeyCode::Backspace => {
                        pattern.pop();
                        filtered = matcher::filter_and_sort(&pattern, items);
                        selected = 0;
                    }
                    KeyCode::Char(c) => {
                        pattern.push(c);
                        filtered = matcher::filter_and_sort(&pattern, items);
                        selected = 0;
                    }
                    _ => {}
                }
            }
        }
    }
}
