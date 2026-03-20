//! Color theme definitions for the TUI.

use ratatui::style::{Color, Modifier, Style};

/// Central theme holding all UI styles.
pub struct Theme {
    /// Active (selected) tab style.
    pub tab_active: Style,
    /// Inactive tab style.
    pub tab_inactive: Style,
    /// Section headers.
    pub header: Style,
    /// Bottom status bar.
    pub status_bar: Style,
    /// Currently selected row / item.
    pub selected: Style,
    /// Border style.
    pub border: Style,
    /// Highlighted / important text.
    pub highlight: Style,
    /// Error text.
    pub error: Style,
    /// Success text.
    pub success: Style,
}

/// Return the default color theme.
pub fn default_theme() -> Theme {
    Theme {
        tab_active: Style::default()
            .fg(Color::Cyan)
            .add_modifier(Modifier::BOLD),
        tab_inactive: Style::default().fg(Color::DarkGray),
        header: Style::default()
            .fg(Color::White)
            .add_modifier(Modifier::BOLD),
        status_bar: Style::default()
            .fg(Color::Gray)
            .bg(Color::DarkGray),
        selected: Style::default().add_modifier(Modifier::REVERSED),
        border: Style::default().fg(Color::DarkGray),
        highlight: Style::default().fg(Color::Yellow),
        error: Style::default().fg(Color::Red),
        success: Style::default().fg(Color::Green),
    }
}
