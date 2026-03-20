//! Horizontal tab bar widget.

use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Tabs};
use ratatui::Frame;

/// Tab descriptors: (number label, name).
const TAB_NAMES: &[(&str, &str)] = &[
    ("1", "Dashboard"),
    ("2", "Files"),
    ("3", "Find"),
    ("4", "Grep"),
    ("5", "Usage"),
    ("6", "System"),
    ("7", "Cleanup"),
    ("?", "Help"),
];

/// Render the tab bar into the given area.
pub fn draw(frame: &mut Frame, area: Rect, active_tab: usize) {
    let titles: Vec<Line> = TAB_NAMES
        .iter()
        .enumerate()
        .map(|(i, (num, name))| {
            if i == active_tab {
                Line::from(vec![
                    Span::styled(
                        format!("[{num}]"),
                        Style::default()
                            .fg(Color::Cyan)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(
                        format!("{name}"),
                        Style::default()
                            .fg(Color::Cyan)
                            .add_modifier(Modifier::BOLD),
                    ),
                ])
            } else {
                Line::from(vec![
                    Span::styled(format!("[{num}]"), Style::default().fg(Color::DarkGray)),
                    Span::styled(format!("{name}"), Style::default().fg(Color::DarkGray)),
                ])
            }
        })
        .collect();

    let tabs = Tabs::new(titles)
        .select(active_tab)
        .highlight_style(
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )
        .divider(Span::styled(" | ", Style::default().fg(Color::DarkGray)))
        .block(
            Block::default()
                .borders(Borders::BOTTOM)
                .border_style(Style::default().fg(Color::DarkGray)),
        );

    frame.render_widget(tabs, area);
}

/// Total number of tabs.
pub const TAB_COUNT: usize = 8;
