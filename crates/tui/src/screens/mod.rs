//! Screen trait and per-tab screen modules.

pub mod cleanup;
pub mod dashboard;
pub mod files;
pub mod find;
pub mod grep;
pub mod help;
pub mod system;
pub mod usage;

use crossterm::event::KeyEvent;
use ratatui::Frame;
use ratatui::layout::Rect;

/// Actions a screen can request from the application.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// Quit the application.
    Quit,
    /// Switch to the tab at the given index.
    SwitchTab(usize),
    /// No-op — event was consumed but nothing to propagate.
    None,
}

/// Every tab screen implements this trait.
pub trait Screen {
    /// Handle a key event. Return `Some(action)` if the key was consumed.
    fn handle_key(&mut self, key: KeyEvent) -> Option<Action>;

    /// Called every tick (250 ms). Override for live-updating screens.
    fn tick(&mut self) {}

    /// Render the screen into the given area.
    fn draw(&self, frame: &mut Frame, area: Rect);
}
