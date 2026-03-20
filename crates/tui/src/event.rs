//! Event handling for the TUI.
#![allow(dead_code)]

use crossterm::event::KeyEvent;

/// Events that the TUI can handle.
#[derive(Debug)]
pub enum Event {
    /// Keyboard input
    Key(KeyEvent),
    /// Terminal resize
    Resize(u16, u16),
    /// Periodic tick for animations/updates
    Tick,
}
