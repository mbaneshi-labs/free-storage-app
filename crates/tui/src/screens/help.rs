//! Help screen — displays all keybindings.

use crossterm::event::KeyEvent;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph};
use ratatui::Frame;

use super::{Action, Screen};

/// Help screen (static text).
pub struct HelpScreen;

impl HelpScreen {
    /// Create a new help screen.
    pub fn new() -> Self {
        Self
    }
}

impl Screen for HelpScreen {
    fn handle_key(&mut self, _key: KeyEvent) -> Option<Action> {
        None
    }

    fn draw(&self, frame: &mut Frame, area: Rect) {
        let bold = Style::default().add_modifier(Modifier::BOLD);
        let cyan = Style::default().fg(Color::Cyan);
        let _dim = Style::default().fg(Color::DarkGray);

        let lines = vec![
            Line::from(Span::styled("Global Keybindings", bold)),
            Line::from(""),
            Line::from(vec![
                Span::styled("  q  / Ctrl-C   ", cyan),
                Span::raw("Quit"),
            ]),
            Line::from(vec![
                Span::styled("  1 - 7         ", cyan),
                Span::raw("Switch to tab by number"),
            ]),
            Line::from(vec![
                Span::styled("  ?             ", cyan),
                Span::raw("Toggle help screen"),
            ]),
            Line::from(vec![
                Span::styled("  Tab           ", cyan),
                Span::raw("Next tab"),
            ]),
            Line::from(vec![
                Span::styled("  Shift+Tab     ", cyan),
                Span::raw("Previous tab"),
            ]),
            Line::from(""),
            Line::from(Span::styled("Tab Overview", bold)),
            Line::from(""),
            Line::from(vec![
                Span::styled("  [1] Dashboard ", cyan),
                Span::raw("System overview — CPU, memory, disks"),
            ]),
            Line::from(vec![
                Span::styled("  [2] Files     ", cyan),
                Span::raw("File browser with preview"),
            ]),
            Line::from(vec![
                Span::styled("  [3] Find      ", cyan),
                Span::raw("Find files by name (fd)"),
            ]),
            Line::from(vec![
                Span::styled("  [4] Grep      ", cyan),
                Span::raw("Search file contents (rg)"),
            ]),
            Line::from(vec![
                Span::styled("  [5] Usage     ", cyan),
                Span::raw("Disk usage analysis (dust)"),
            ]),
            Line::from(vec![
                Span::styled("  [6] System    ", cyan),
                Span::raw("Process monitor (btop)"),
            ]),
            Line::from(vec![
                Span::styled("  [7] Cleanup   ", cyan),
                Span::raw("Find large/old files, duplicates"),
            ]),
            Line::from(""),
            Line::from(Span::styled("Screen-specific Keys", bold)),
            Line::from(""),
            Line::from(vec![
                Span::styled("  Up / Down     ", cyan),
                Span::raw("Navigate lists"),
            ]),
            Line::from(vec![
                Span::styled("  Enter         ", cyan),
                Span::raw("Select / confirm"),
            ]),
            Line::from(vec![
                Span::styled("  Esc           ", cyan),
                Span::raw("Cancel / go back"),
            ]),
            Line::from(vec![
                Span::styled("  /             ", cyan),
                Span::raw("Start search input (on applicable screens)"),
            ]),
        ];

        let help = Paragraph::new(lines).block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::DarkGray))
                .title(" Help — Keybindings "),
        );
        frame.render_widget(help, area);
    }
}
