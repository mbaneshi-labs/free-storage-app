# TUI Screen Implementation Rules

## File to modify
Each agent modifies ONLY its assigned screen file in `crates/tui/src/screens/`.
Do NOT modify: `app.rs`, `event.rs`, `lib.rs`, `mod.rs`, `tab_bar.rs`, `status_bar.rs`, `theme.rs`, `dashboard.rs`, `help.rs`, or any other screen file.

## How to read the existing code
Before implementing, read these files to understand the patterns:
- `crates/tui/src/screens/mod.rs` — Screen trait definition
- `crates/tui/src/screens/dashboard.rs` — Reference implementation (working screen with live data)
- `crates/tui/src/theme.rs` — Available styles

## Pattern to follow (from dashboard.rs)
```rust
use crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::Rect;
use ratatui::Frame;
use crate::screens::{Action, Screen};

pub struct MyScreen {
    // state fields
}

impl MyScreen {
    pub fn new() -> Self {
        // Initialize state, optionally load data
        Self { /* ... */ }
    }
}

impl Screen for MyScreen {
    fn handle_key(&mut self, key: KeyEvent) -> Option<Action> {
        match key.code {
            KeyCode::Char('q') => Some(Action::Quit),
            // screen-specific keys
            _ => None,
        }
    }

    fn tick(&mut self) {
        // Called every 250ms. Use a counter to throttle expensive ops.
    }

    fn draw(&self, frame: &mut Frame, area: Rect) {
        // Use ratatui widgets to render into `area`
    }
}
```

## Available ratatui widgets
- `Paragraph` — text blocks
- `List` / `ListItem` — scrollable lists
- `Table` / `Row` / `Cell` — data tables
- `Gauge` — progress bars
- `Sparkline` — mini line charts
- `Block` — borders and titles
- `Layout` — split areas (horizontal/vertical)
- `Tabs` — tab strips

## Scrollable list pattern
```rust
// State
selected: usize,
items: Vec<Something>,

// Navigation in handle_key
KeyCode::Char('j') | KeyCode::Down => {
    if self.selected < self.items.len().saturating_sub(1) {
        self.selected += 1;
    }
}
KeyCode::Char('k') | KeyCode::Up => {
    self.selected = self.selected.saturating_sub(1);
}

// In draw — use ListState
let mut state = ratatui::widgets::ListState::default();
state.select(Some(self.selected));
frame.render_stateful_widget(list, area, &mut state);
```

## Error handling
Feature crate calls can fail. Wrap in match/unwrap_or_default and show "Error: ..." in the UI rather than panicking. The TUI must never crash.

## Compile check
Run `cargo check -p fs-tui` after implementing. Do NOT run the TUI interactively.
Write results to `project/results/tui-<screen-name>.md`.
