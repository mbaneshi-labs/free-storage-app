# Terminal UI

## Architecture

Message-passing (Elm-like) pattern:

```
Terminal Events ──→ Event Enum ──→ update(state, event) ──→ draw(state, frame)
                       ↑                                          │
                       │                                          ↓
                  Background ←── Action dispatch ←───────── Terminal Output
                  (scan, dedup)
```

- **`Event`**: `Key(KeyEvent)`, `Mouse(MouseEvent)`, `Tick`, `ScanProgress(Progress)`, `SearchResults(Vec<SearchResult>)`, `Resize(u16, u16)`
- **`App`**: current screen, per-screen state, core handle
- **`update(&mut self, event) -> Option<Action>`**: pure state mutation
- **`draw(&self, frame: &mut Frame)`**: render from state, no side effects
- **`Action`**: `Quit`, `StartScan`, `Search(String)`, `OpenFile(PathBuf)`, `DeleteFile(PathBuf)`, `SwitchTab(Tab)`

## Screens

### Dashboard (default)

```
┌──────────────────────────────────────────────────────┐
│ FreeStorage            [S]can  [/]Search    12.4 TB  │
├──────┬───────────────────────────────────────────────┤
│      │  Disk Usage by Category                       │
│ Tabs │  ████████████ Documents    45.2 GB  (34%)     │
│      │  █████████    Images       32.1 GB  (24%)     │
│ [1]D │  ████████     Video        28.4 GB  (21%)     │
│ [2]B │  █████        Code         15.7 GB  (12%)     │
│ [3]S │  ███          Archives      8.3 GB   (6%)     │
│ [4]U │  ██           Cache         3.1 GB   (2%)     │
│ [5]? │  █            Other         1.2 GB   (1%)     │
│      │───────────────────────────────────────────────│
│      │  Top 10 Largest Files               Size      │
│      │  1. ~/Videos/movie.mkv             4.2 GB     │
│      │  2. ~/backup.tar.gz               2.1 GB     │
│      │  3. ~/Photos/album.zip            1.8 GB     │
│      │  ...                                          │
├──────┴───────────────────────────────────────────────┤
│ 234,567 files │ 131 GB │ Last scan: 2m ago │ ●watch  │
└──────────────────────────────────────────────────────┘
```

### File Browser

```
┌──────────────────────────────────────────────────────┐
│ FreeStorage > Browse   ~/Documents          12.4 TB  │
├──────┬─────────────────┬─────────────────────────────┤
│      │ Directory Tree  │ Files (sorted by size ▼)    │
│ Tabs │ ▼ ~/            │ Name          Size   Modified│
│      │   ▼ Documents/  │ report.pdf   12 MB  Mar 15  │
│      │     ▶ Work/     │ thesis.docx   8 MB  Mar 10  │
│      │     ▶ Personal/ │ notes.txt    24 KB  Mar 18  │
│      │   ▶ Downloads/  │ ...                         │
│      │   ▶ Pictures/   │                             │
│      │   ▶ Videos/     │                             │
│      │   ▶ .config/    │                             │
│      │                 │                             │
├──────┴─────────────────┴─────────────────────────────┤
│ report.pdf │ 12.4 MB │ Modified: 2024-03-15 │ PDF    │
└──────────────────────────────────────────────────────┘
```

### Search

```
┌──────────────────────────────────────────────────────┐
│ FreeStorage > Search                        12.4 TB  │
├──────┬───────────────────────────────────────────────┤
│      │ Search: *.pdf______________________________   │
│ Tabs │ Filters: [>10MB] [Documents] [Last 30 days]   │
│      │───────────────────────────────────────────────│
│      │ Results (42 matches)                          │
│      │ Path                        Size    Modified  │
│      │ ~/Documents/report.pdf     12 MB   Mar 15    │
│      │ ~/Work/proposal.pdf         8 MB   Mar 10    │
│      │ ~/Downloads/manual.pdf      5 MB   Feb 28    │
│      │ ...                                           │
├──────┴───────────────────────────────────────────────┤
│ 42 results │ Total: 156 MB │ ↑↓ navigate │ Enter open│
└──────────────────────────────────────────────────────┘
```

### Duplicates

```
┌──────────────────────────────────────────────────────┐
│ FreeStorage > Duplicates    Wasted: 2.1 GB  12.4 TB  │
├──────┬───────────────────────────────────────────────┤
│      │ Duplicate Groups (42 groups, 2.1 GB wasted)   │
│ Tabs │                                               │
│      │ ▼ Group 1 — photo.jpg (4.2 MB × 3 copies)    │
│      │   [ ] ~/Photos/2024/photo.jpg                 │
│      │   [x] ~/Downloads/photo.jpg                   │
│      │   [x] ~/Desktop/photo.jpg                     │
│      │ ▶ Group 2 — backup.zip (1.8 GB × 2 copies)   │
│      │ ▶ Group 3 — song.mp3 (12 MB × 4 copies)      │
│      │ ...                                           │
├──────┴───────────────────────────────────────────────┤
│ Space: toggle │ d: delete selected │ x: execute      │
└──────────────────────────────────────────────────────┘
```

### Help

Displays all keybindings and a brief guide.

## Keybindings

### Global

| Key | Action |
|---|---|
| `q` / `Ctrl+c` | Quit |
| `1`–`5` | Switch tab (Dashboard/Browser/Search/Duplicates/Help) |
| `Tab` | Next tab |
| `Shift+Tab` | Previous tab |
| `/` | Focus search input |
| `s` | Start scan |
| `r` | Refresh / re-scan |
| `?` | Help screen |

### Navigation

| Key | Action |
|---|---|
| `j` / `↓` | Move down |
| `k` / `↑` | Move up |
| `h` / `←` | Collapse / go to parent |
| `l` / `→` / `Enter` | Expand / open |
| `g` | Go to top |
| `G` | Go to bottom |
| `Ctrl+d` | Half page down |
| `Ctrl+u` | Half page up |

### File Operations

| Key | Action |
|---|---|
| `o` | Open file in system default app |
| `y` | Copy file path to clipboard |
| `Space` | Toggle selection |
| `d` | Mark for deletion |
| `x` | Execute pending deletions (with confirmation) |

## Widgets

| Widget | ratatui Component | Purpose |
|---|---|---|
| `HeaderBar` | Custom | App title, actions, total size |
| `TabSidebar` | `Tabs` | Vertical tab navigation |
| `CategoryBars` | `BarChart` | Horizontal bars for disk usage by category |
| `FileTable` | `Table` | Sortable, scrollable file list |
| `TreeView` | `tui-tree-widget` | Collapsible directory tree |
| `SearchInput` | `tui-input` | Text input with cursor |
| `ProgressBar` | `Gauge` / `LineGauge` | Scan/dedup progress |
| `StatusBar` | Custom | Bottom status line |
| `Dialog` | Custom | Modal confirmation dialogs |
| `Treemap` | Custom (~300 lines) | Block-character treemap using squarified algorithm |

## Color Scheme

Dark theme with category-specific colors:

| Category | Color |
|---|---|
| Documents | Blue (`#60a5fa`) |
| Images | Green (`#4ade80`) |
| Video | Red (`#f87171`) |
| Audio | Purple (`#c084fc`) |
| Code | Yellow (`#facc15`) |
| Archives | Orange (`#fb923c`) |
| Cache | Gray (`#9ca3af`) |
| Other | Dim white |

Defined as a `Theme` struct for easy customization.
