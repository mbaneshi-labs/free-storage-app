# TUI Architecture Contract

## Overview
The TUI is built with ratatui + crossterm using a message-passing (Elm) architecture.

## Event Loop
```
loop {
    terminal.draw(|frame| app.draw(frame))?;

    match event_rx.recv()? {
        Event::Key(key) => {
            if let Some(action) = app.handle_key(key) {
                match action {
                    Action::Quit => break,
                    Action::SwitchTab(tab) => app.set_tab(tab),
                    _ => {}
                }
            }
        }
        Event::Tick => app.tick(),
        Event::Resize(w, h) => { /* handled by ratatui */ }
    }
}
```

## App State
```rust
pub struct App {
    pub active_tab: Tab,
    pub screens: Screens,
    pub should_quit: bool,
}

pub enum Tab {
    Dashboard,  // 1
    Files,      // 2
    Find,       // 3
    Grep,       // 4
    Usage,      // 5
    System,     // 6
    Cleanup,    // 7
    Help,       // ?
}

pub struct Screens {
    pub dashboard: DashboardScreen,
    pub files: FilesScreen,
    pub find: FindScreen,
    pub grep: GrepScreen,
    pub usage: UsageScreen,
    pub system: SystemScreen,
    pub cleanup: CleanupScreen,
}
```

## Screen Trait
Every screen implements:
```rust
pub trait Screen {
    fn handle_key(&mut self, key: KeyEvent) -> Option<Action>;
    fn tick(&mut self);  // called every 250ms for live updates
    fn draw(&self, frame: &mut Frame, area: Rect);
}
```

## Layout
```
┌─[1]Dashboard─[2]Files─[3]Find─[4]Grep─[5]Usage─[6]System─[7]Cleanup─[?]Help─┐
│                                                                                │
│                           Screen Content Area                                  │
│                        (delegated to active screen)                            │
│                                                                                │
├────────────────────────────────────────────────────────────────────────────────┤
│ status: [tab hint] [context info] [time]                                       │
└────────────────────────────────────────────────────────────────────────────────┘
```

## Global Keybindings (handled in App before delegating to screen)
- `q` / `Ctrl-C`: quit
- `1`-`7`: switch to tab N
- `?`: help tab
- `Tab`: next tab
- `Shift-Tab`: previous tab

## Screen-specific keybindings are handled by each Screen impl.

## Color Theme
```rust
pub struct Theme {
    pub tab_active: Style,      // cyan bold
    pub tab_inactive: Style,    // dark gray
    pub header: Style,          // white bold
    pub status_bar: Style,      // dark bg, gray text
    pub selected: Style,        // reverse video
    pub border: Style,          // dark gray
    pub highlight: Style,       // yellow
    pub error: Style,           // red
    pub success: Style,         // green
}
```

## Important: Concurrent Screen Updates
- System screen needs a background timer (1s) to refresh CPU/mem
- Find screen needs debounced input (300ms) before triggering search
- Usage screen runs analysis in background, updates when done
- Use `tokio::sync::mpsc` channels for background → screen communication
```

## File Organization
```
crates/tui/src/
├── lib.rs           # pub fn run() entry point
├── app.rs           # App state, tab switching, global keybinds
├── event.rs         # Event enum, event loop, tick timer
├── theme.rs         # Color theme definitions
├── screens/
│   ├── mod.rs       # Screen trait + Screens struct
│   ├── dashboard.rs
│   ├── files.rs
│   ├── find.rs
│   ├── grep.rs
│   ├── usage.rs
│   ├── system.rs
│   ├── cleanup.rs
│   └── help.rs
└── widgets/
    ├── mod.rs
    ├── tab_bar.rs    # Top tab bar widget
    └── status_bar.rs # Bottom status bar widget
```
