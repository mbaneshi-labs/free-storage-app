# Sprint 3 — TUI Screens + Web Dashboard

## Goal
Implement all 6 TUI stub screens and build out the SvelteKit web dashboard pages.

## TUI Screen Contracts

All screens live in `crates/tui/src/screens/` and implement:
```rust
pub trait Screen {
    fn handle_key(&mut self, key: KeyEvent) -> Option<Action>;
    fn tick(&mut self) {}
    fn draw(&self, frame: &mut Frame, area: Rect);
}
```

Each screen file already exists as a stub with `new()` and the trait impl returning "Coming soon".
Replace the stub with a real implementation. Do NOT modify app.rs, event.rs, lib.rs, or other screens.

### Task 1: TUI Files Screen (crates/tui/src/screens/files.rs)
- **Layout:** 40/60 horizontal split — left: file list, right: preview
- **Left pane:** List files in current directory using `fs_listing::list()`. Show name, size, modified. Directories first, then files. Color dirs blue.
- **Right pane:** For selected file, show syntax-highlighted preview using `fs_preview::highlight()`. For directories, show child count + total size.
- **State:** `current_dir: PathBuf`, `entries: Vec<ListEntry>`, `selected: usize`, `preview_lines: Vec<String>`
- **Keybinds:** j/k or ↑↓ navigate, Enter = cd into dir or open file, Backspace/h = parent dir, / = start search filter
- **On init:** List home directory

### Task 2: TUI Find Screen (crates/tui/src/screens/find.rs)
- **Layout:** Input bar at top, results list below
- **Input:** Text input for pattern. On each keystroke (debounced), run `fs_finder::find()` with current input
- **Results:** Scrollable list of file paths. j/k navigate, Enter switches to Files screen at that path.
- **State:** `input: String`, `cursor: usize`, `results: Vec<FindResult>`, `selected: usize`
- **Keybinds:** Type to search, j/k navigate results, Enter go to file, Esc clear input
- **Debounce:** Don't search on every keystroke — wait 200ms after last key. For simplicity, search on Enter only (live filtering can come later).

### Task 3: TUI Grep Screen (crates/tui/src/screens/grep.rs)
- **Layout:** Input bar at top, match results below with file:line:content format
- **Input:** Text input for regex pattern. Press Enter to execute search.
- **Results:** Scrollable list of GrepMatch results. Show path in one color, line number in another, content with match highlighted.
- **State:** `input: String`, `results: Vec<GrepMatch>`, `selected: usize`, `searching: bool`
- **Keybinds:** Type pattern, Enter to search, j/k navigate results, Esc clear

### Task 4: TUI Usage Screen (crates/tui/src/screens/usage.rs)
- **Layout:** Full-width tree display (like dust output but interactive)
- **Content:** Call `fs_usage::analyze()` on init for home dir (or current dir). Display tree with bars.
- **State:** `tree: Option<DiskTree>`, `selected: usize`, `current_path: PathBuf`, `flat_entries: Vec<(depth, name, size, pct)>`
- **Keybinds:** j/k navigate, Enter drill into directory (re-analyze), Backspace go up, r refresh
- **On init:** Analyze current working directory with depth=3

### Task 5: TUI System Screen (crates/tui/src/screens/system.rs)
- **Layout:** Top half: CPU sparklines per core + memory bar. Bottom half: process table.
- **Top section:** CPU usage per core as sparkline (ratatui Sparkline widget), overall CPU gauge, memory gauge with used/total.
- **Bottom section:** Process table (PID, NAME, CPU%, MEM) from `fs_procs::list()`, sortable.
- **State:** `snapshot: Option<SystemSnapshot>`, `processes: Vec<ProcessInfo>`, `cpu_history: Vec<Vec<u64>>` (per-core history for sparklines, last 60 readings), `proc_selected: usize`
- **Tick:** Refresh every 4 ticks (1s). Push CPU readings to history ring buffer.
- **Keybinds:** j/k navigate process list, s toggle sort (cpu/mem/name)

### Task 6: TUI Cleanup Screen (crates/tui/src/screens/cleanup.rs)
- **Layout:** Top: summary stats. Bottom: scrollable list of recommendations.
- **Content:** Call `fs_cleanup::recommend()` on init. Show large files, old files, cache dirs.
- **State:** `recommendations: Vec<Recommendation>`, `selected: usize`, `total_recoverable: u64`
- **Keybinds:** j/k navigate, d mark for deletion (toggle), x execute deletions (with confirm dialog — for now just show "not implemented yet")

### Task 7: SvelteKit Dashboard Pages
- **Dir:** frontend/
- Fix any build issues
- Create pages: `/usage`, `/system`, `/files`
- Dashboard (`/`): fetch /api/system + /api/disks, show cards with CPU gauge, memory bar, disk bars
- Usage (`/usage`): fetch /api/usage, render tree as nested list with bars
- System (`/system`): fetch /api/system + /api/ps, show stats + process table
- All pages use Tailwind dark theme, fetch from API client
