//! fs TUI — Unified terminal interface

mod app;
mod event;
pub mod screens;
pub mod theme;
pub mod widgets;

use std::io;
use std::panic;

use color_eyre::eyre::Result;
use crossterm::{
    cursor,
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;

use app::App;
use event::{Event, EventHandler};

/// Launch the unified terminal UI.
pub fn run() -> Result<()> {
    // Install a panic hook that restores the terminal before printing the panic.
    let original_hook = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        let _ = restore_terminal();
        original_hook(info);
    }));

    // Set up terminal.
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, cursor::Hide)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Show loading screen while App initializes (snapshot() sleeps briefly).
    terminal.draw(|frame| {
        use ratatui::style::{Color, Style};
        use ratatui::widgets::{Block, Borders, Paragraph};
        let p = Paragraph::new("\n  Loading fs TUI...\n\n  Gathering system info...")
            .style(Style::default().fg(Color::Cyan))
            .block(Block::default().borders(Borders::ALL).title(" fs "));
        frame.render_widget(p, frame.area());
    })?;

    // Create app (this calls fs_system::snapshot() which takes ~200ms).
    let mut app = App::new();
    let events = EventHandler::new();

    // Main loop — draw first, then wait for event.
    loop {
        terminal.draw(|frame| app.draw(frame))?;

        match events.next()? {
            Event::Key(key) => app.handle_key(key),
            Event::Tick => app.tick(),
            Event::Resize(_, _) => {} // ratatui handles resize on next draw
        }

        if app.should_quit {
            break;
        }
    }

    restore_terminal()?;
    Ok(())
}

/// Restore the terminal to its original state.
fn restore_terminal() -> Result<()> {
    disable_raw_mode()?;
    execute!(io::stdout(), LeaveAlternateScreen, cursor::Show)?;
    Ok(())
}
