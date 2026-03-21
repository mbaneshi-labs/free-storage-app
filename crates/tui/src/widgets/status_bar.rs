//! Bottom status bar widget.

use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use ratatui::Frame;

/// Render the status bar into the given area.
pub fn draw(frame: &mut Frame, area: Rect, context: &str) {
    let now = chrono::Local::now().format("%H:%M:%S").to_string();

    let bar = Paragraph::new(Line::from(vec![
        Span::styled(" q", Style::default().fg(Color::Cyan)),
        Span::styled(":quit ", Style::default().fg(Color::Gray)),
        Span::styled("Tab", Style::default().fg(Color::Cyan)),
        Span::styled(":next ", Style::default().fg(Color::Gray)),
        Span::styled("?", Style::default().fg(Color::Cyan)),
        Span::styled(":help  ", Style::default().fg(Color::Gray)),
        Span::styled(context, Style::default().fg(Color::Gray)),
        // Right-align the clock by padding — simple approach.
        Span::raw("  "),
        Span::styled(now, Style::default().fg(Color::White)),
    ]))
    .style(Style::default().bg(Color::Rgb(60, 60, 70)));

    frame.render_widget(bar, area);
}
