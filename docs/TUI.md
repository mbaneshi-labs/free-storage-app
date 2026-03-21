# Terminal UI

## Architecture

Message-passing (Elm-like) pattern:

```
Terminal Events --> Event Enum --> update(state, event) --> draw(state, frame)
                       ^                                          |
                       |                                          v
                  Background <-- Action dispatch <---------- Terminal Output
```

- **`Event`**: `Key(KeyEvent)`, `Mouse(MouseEvent)`, `Tick`, `Resize(u16, u16)`
- **`App`**: current screen, per-screen state, feature crate handles
- **`update(&mut self, event) -> Option<Action>`**: pure state mutation
- **`draw(&self, frame: &mut Frame)`**: render from state, no side effects
- **`Action`**: `Quit`, `SwitchTab(Tab)`, `Refresh`

## Screens (8 implemented)

### 1. Dashboard (Tab 1, default)

Live system overview with auto-refresh.

```
+--------------------------------------------------------------+
| fs | [1]Dashboard [2]Files [3]Find [4]Grep [5]Usage [6]Sys   |
+--------------------------------------------------------------+
|                                                              |
|  CPU: [========          ] 42%    Mem: [=============  ] 75% |
|                                                              |
|  Disks:                                                      |
|  /         [=================== ] 91%  82 GB free / 926 GB   |
|  /Volumes  [=====               ] 25%  750 GB free / 1 TB    |
|                                                              |
+--------------------------------------------------------------+
| q:quit  1-7:tabs  ?:help  r:refresh                          |
+--------------------------------------------------------------+
```

### 2. Files (Tab 2)

Directory browser with syntax-highlighted file preview.

```
+--------------------------------------------------------------+
| fs > Files   ~/free-storage-app                              |
+-------------------------------+------------------------------+
| Directory Listing             | Preview                      |
|   ..                          | fn main() {                  |
| > src/                        |     println!("Hello");       |
|   Cargo.toml          2.1 KB | }                            |
|   README.md            4.5 KB |                              |
|   Makefile             1.2 KB |                              |
+-------------------------------+------------------------------+
| j/k:navigate  Enter:open  Backspace:parent  p:preview        |
+--------------------------------------------------------------+
```

### 3. Find (Tab 3)

Interactive file finder with live results.

```
+--------------------------------------------------------------+
| fs > Find                                                    |
+--------------------------------------------------------------+
| Pattern: *.rs                                                |
|--------------------------------------------------------------|
| Results (80 matches):                                        |
|   crates/core/src/lib.rs                                     |
|   crates/finder/src/lib.rs                                   |
|   crates/grep/src/lib.rs                                     |
|   crates/cli/src/main.rs                                     |
|   ...                                                        |
+--------------------------------------------------------------+
| Type pattern to search | Enter:open | Esc:clear              |
+--------------------------------------------------------------+
```

### 4. Grep (Tab 4)

Regex content search across files.

```
+--------------------------------------------------------------+
| fs > Grep                                                    |
+--------------------------------------------------------------+
| Pattern: fn main                                             |
|--------------------------------------------------------------|
| Results:                                                     |
|   crates/cli/src/main.rs:5:  fn main() -> Result<()> {      |
|   crates/tui/src/app.rs:12:  fn main_loop(&mut self) {      |
|   ...                                                        |
+--------------------------------------------------------------+
| Type regex to search | Enter:jump to file | Esc:clear        |
+--------------------------------------------------------------+
```

### 5. Usage (Tab 5)

Disk usage tree with drill-down navigation.

```
+--------------------------------------------------------------+
| fs > Usage   ~/free-storage-app                              |
+--------------------------------------------------------------+
|  2.1 GB  target/                                             |
|  1.2 MB  crates/                                             |
|  856 KB    tui/                                              |
|  412 KB    server/                                           |
|  256 KB    cli/                                              |
|  128 KB    core/                                             |
|   64 KB  frontend/                                           |
|   32 KB  docs/                                               |
+--------------------------------------------------------------+
| Enter:drill-down  Backspace:parent  r:refresh                |
+--------------------------------------------------------------+
```

### 6. System (Tab 6)

Live CPU/memory monitoring with process table.

```
+--------------------------------------------------------------+
| fs > System                                                  |
+--------------------------------------------------------------+
| CPU [========          ] 42%   Mem [=============  ] 75%     |
| CPU History: ___/\_/\__/---\___/\_                           |
|--------------------------------------------------------------|
| PID    Name              CPU%    Mem                         |
| 1234   Chrome           12.3%   1.2 GB                      |
| 5678   rust-analyzer     8.1%   456 MB                      |
| 9012   node              3.2%   128 MB                      |
| ...                                                          |
+--------------------------------------------------------------+
| Auto-refreshing | r:manual refresh                           |
+--------------------------------------------------------------+
```

### 7. Cleanup (Tab 7)

Cleanup recommendations viewer.

```
+--------------------------------------------------------------+
| fs > Cleanup                                                 |
+--------------------------------------------------------------+
| Recommendations:                                             |
|   Cache directories          5.2 GB                          |
|   Large files (>100MB)       3.8 GB                          |
|   Old downloads (>90 days)   1.2 GB                          |
|   Duplicate files            850 MB                          |
|--------------------------------------------------------------|
| Total recoverable: 11.0 GB                                   |
+--------------------------------------------------------------+
| Enter:details  r:refresh                                     |
+--------------------------------------------------------------+
```

### 8. Help (? key)

Keybinding reference overlay.

```
+--------------------------------------------------------------+
| fs > Help                                                    |
+--------------------------------------------------------------+
| Global:                                                      |
|   q / Ctrl+c    Quit                                         |
|   1-7           Switch to tab                                |
|   Tab           Next tab                                     |
|   Shift+Tab     Previous tab                                 |
|   ?             Toggle help                                  |
|   r             Refresh current view                         |
|                                                              |
| Navigation:                                                  |
|   j / Down      Move down                                    |
|   k / Up        Move up                                      |
|   Enter         Open / expand                                |
|   Backspace     Go to parent                                 |
|   g             Go to top                                    |
|   G             Go to bottom                                 |
+--------------------------------------------------------------+
```

## Keybindings

### Global

| Key | Action |
|---|---|
| `q` / `Ctrl+c` | Quit |
| `1`-`7` | Switch tab (Dashboard/Files/Find/Grep/Usage/System/Cleanup) |
| `Tab` | Next tab |
| `Shift+Tab` | Previous tab |
| `?` | Toggle help screen |
| `r` | Refresh current view |

### Navigation (all list/table screens)

| Key | Action |
|---|---|
| `j` / `Down` | Move down |
| `k` / `Up` | Move up |
| `Enter` | Open / expand / drill-down |
| `Backspace` | Go to parent |
| `g` | Go to top |
| `G` | Go to bottom |

### Find / Grep screens

| Key | Action |
|---|---|
| (typing) | Update search pattern |
| `Enter` | Open selected result |
| `Esc` | Clear search |

### Files screen

| Key | Action |
|---|---|
| `Enter` | Open directory / preview file |
| `Backspace` | Navigate to parent directory |
| `p` | Toggle preview pane |

## Color Scheme

Dark theme optimized for dark terminal backgrounds:
- Tab bar: highlighted tab in cyan
- Status bar: dim text
- Gauges: green (low), yellow (medium), red (high)
- File types: directories in blue, executables in green, symlinks in cyan
- Search matches: highlighted in yellow
