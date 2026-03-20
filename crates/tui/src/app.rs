//! Application state, tab switching, and global keybind handling.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::Frame;

use crate::screens::cleanup::CleanupScreen;
use crate::screens::dashboard::DashboardScreen;
use crate::screens::files::FilesScreen;
use crate::screens::find::FindScreen;
use crate::screens::grep::GrepScreen;
use crate::screens::help::HelpScreen;
use crate::screens::system::SystemScreen;
use crate::screens::usage::UsageScreen;
use crate::screens::{Action, Screen};
use crate::widgets::{status_bar, tab_bar};

/// Tab indices.
const TAB_DASHBOARD: usize = 0;
const TAB_HELP: usize = 7;

/// Tab context labels for the status bar.
const TAB_LABELS: &[&str] = &[
    "Dashboard", "Files", "Find", "Grep", "Usage", "System", "Cleanup", "Help",
];

/// Main application state.
pub struct App {
    /// Currently active tab index.
    pub active_tab: usize,
    /// Whether the app should quit on the next iteration.
    pub should_quit: bool,

    // Screen instances.
    dashboard: DashboardScreen,
    files: FilesScreen,
    find: FindScreen,
    grep: GrepScreen,
    usage: UsageScreen,
    system: SystemScreen,
    cleanup: CleanupScreen,
    help: HelpScreen,
}

impl App {
    /// Create a new application with all screens initialized.
    pub fn new() -> Self {
        Self {
            active_tab: TAB_DASHBOARD,
            should_quit: false,
            dashboard: DashboardScreen::new(),
            files: FilesScreen::new(),
            find: FindScreen::new(),
            grep: GrepScreen::new(),
            usage: UsageScreen::new(),
            system: SystemScreen::new(),
            cleanup: CleanupScreen::new(),
            help: HelpScreen::new(),
        }
    }

    /// Switch to the given tab index.
    pub fn set_tab(&mut self, tab: usize) {
        if tab < tab_bar::TAB_COUNT {
            self.active_tab = tab;
        }
    }

    /// Handle a key event. Global keys are processed first; remaining events
    /// are delegated to the active screen.
    pub fn handle_key(&mut self, key: KeyEvent) {
        // Ctrl-C always quits.
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            self.should_quit = true;
            return;
        }

        // Global keybindings.
        match key.code {
            KeyCode::Char('q') => {
                self.should_quit = true;
                return;
            }
            KeyCode::Char('1') => { self.set_tab(0); return; }
            KeyCode::Char('2') => { self.set_tab(1); return; }
            KeyCode::Char('3') => { self.set_tab(2); return; }
            KeyCode::Char('4') => { self.set_tab(3); return; }
            KeyCode::Char('5') => { self.set_tab(4); return; }
            KeyCode::Char('6') => { self.set_tab(5); return; }
            KeyCode::Char('7') => { self.set_tab(6); return; }
            KeyCode::Char('?') => { self.set_tab(TAB_HELP); return; }
            KeyCode::Tab => {
                self.set_tab((self.active_tab + 1) % tab_bar::TAB_COUNT);
                return;
            }
            KeyCode::BackTab => {
                self.set_tab(
                    if self.active_tab == 0 {
                        tab_bar::TAB_COUNT - 1
                    } else {
                        self.active_tab - 1
                    },
                );
                return;
            }
            _ => {}
        }

        // Delegate to the active screen.
        let action = self.active_screen_mut().handle_key(key);
        if let Some(action) = action {
            match action {
                Action::Quit => self.should_quit = true,
                Action::SwitchTab(t) => self.set_tab(t),
                Action::None => {}
            }
        }
    }

    /// Forward tick to the active screen.
    pub fn tick(&mut self) {
        self.active_screen_mut().tick();
    }

    /// Render the full UI: tab bar, active screen content, status bar.
    pub fn draw(&self, frame: &mut Frame) {
        let size = frame.area();

        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(2),  // tab bar
                Constraint::Min(1),    // screen content
                Constraint::Length(1), // status bar
            ])
            .split(size);

        // Tab bar.
        tab_bar::draw(frame, chunks[0], self.active_tab);

        // Active screen content.
        self.active_screen().draw(frame, chunks[1]);

        // Status bar.
        let context = TAB_LABELS
            .get(self.active_tab)
            .copied()
            .unwrap_or("Unknown");
        status_bar::draw(frame, chunks[2], context);
    }

    /// Get a reference to the currently active screen.
    fn active_screen(&self) -> &dyn Screen {
        match self.active_tab {
            0 => &self.dashboard,
            1 => &self.files,
            2 => &self.find,
            3 => &self.grep,
            4 => &self.usage,
            5 => &self.system,
            6 => &self.cleanup,
            7 => &self.help,
            _ => &self.help,
        }
    }

    /// Get a mutable reference to the currently active screen.
    fn active_screen_mut(&mut self) -> &mut dyn Screen {
        match self.active_tab {
            0 => &mut self.dashboard,
            1 => &mut self.files,
            2 => &mut self.find,
            3 => &mut self.grep,
            4 => &mut self.usage,
            5 => &mut self.system,
            6 => &mut self.cleanup,
            7 => &mut self.help,
            _ => &mut self.help,
        }
    }
}
