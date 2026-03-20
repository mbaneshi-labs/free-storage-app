//! fs TUI — Unified terminal interface
//!
//! Rich terminal UI built with ratatui + crossterm.
//! Combines file finding, browsing, search, usage analysis,
//! system monitoring, and more in one tabbed interface.

mod app;
mod event;
pub mod screens;
pub mod theme;
pub mod widgets;

use std::io;
use std::panic;

use color_eyre::eyre::Result;
use crossterm::{
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;

use app::App;
use event::{Event, EventHandler};

/// Launch the unified terminal UI.
///
/// Sets up the terminal (alternate screen, raw mode), runs the main event
/// loop, and restores the terminal on exit or panic.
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
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;
    terminal.clear()?;

    // Create app and event handler.
    let mut app = App::new();
    let events = EventHandler::new();

    // Main loop.
    loop {
        terminal.draw(|frame| app.draw(frame))?;

        match events.next()? {
            Event::Key(key) => app.handle_key(key),
            Event::Tick => app.tick(),
            Event::Resize(_, _) => {
                // Ratatui handles resize automatically on next draw.
            }
        }

        if app.should_quit {
            break;
        }
    }

    // Restore terminal.
    restore_terminal()?;

    Ok(())
}

/// Restore the terminal to its original state.
fn restore_terminal() -> Result<()> {
    disable_raw_mode()?;
    execute!(io::stdout(), LeaveAlternateScreen)?;
    Ok(())
}
