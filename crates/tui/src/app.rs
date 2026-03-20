//! Application state and update logic.
#![allow(dead_code)]

/// The active screen/tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Dashboard,
    Browser,
    Search,
    Duplicates,
    Help,
}

/// Main application state.
pub struct App {
    pub screen: Screen,
    pub should_quit: bool,
}

impl App {
    pub fn new() -> Self {
        Self {
            screen: Screen::Dashboard,
            should_quit: false,
        }
    }
}
