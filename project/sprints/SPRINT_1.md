# Sprint 1 — Core Feature Crates

## Goal
Implement all 12 feature crates with working CLI commands. Each crate should have a functional public API, CLI integration, and at least one test.

## Task Assignments

### Task 1: fs-disks (duf replacement)
- **Crate:** `crates/disks/`
- **Deps:** sysinfo
- **Deliverable:** `fs disks` shows all mounted filesystems with size/used/avail/use% in a formatted table
- **API:** `pub fn mounts() -> Result<Vec<MountInfo>>` where MountInfo has: name, mount_point, fs_type, total, used, available, use_percent, is_removable
- **Test:** At least one mount point returned, total > 0

### Task 2: fs-system (btop replacement)
- **Crate:** `crates/system/`
- **Deps:** sysinfo
- **Deliverable:** `fs top` shows a one-shot system snapshot: CPU %, memory, disk I/O, top 10 processes
- **API:** `pub fn snapshot() -> Result<SystemSnapshot>` with CpuInfo, MemoryInfo, top processes
- **Test:** CPU count > 0, total memory > 0

### Task 3: fs-procs (procs replacement)
- **Crate:** `crates/procs/`
- **Deps:** sysinfo
- **Deliverable:** `fs ps` shows process list sorted by CPU/mem, with `--tree` for process tree
- **API:** `pub fn list(opts: ProcOptions) -> Result<Vec<ProcessInfo>>` where ProcessInfo has: pid, name, cpu%, mem, user, command
- **Test:** Current process appears in list

### Task 4: fs-usage (dust replacement)
- **Crate:** `crates/usage/`
- **Deps:** jwalk, rayon
- **Deliverable:** `fs usage` shows disk usage tree with bars, sorted by size descending
- **API:** `pub fn analyze(path, opts) -> Result<DiskTree>` where DiskTree has nested entries with sizes
- **Test:** Analyze crate's own directory, verify size > 0

### Task 5: fs-finder (fd replacement)
- **Crate:** `crates/finder/`
- **Deps:** ignore, regex, globset, rayon
- **Deliverable:** `fs find "*.rs"` finds files with .gitignore support, parallel walking
- **API:** `pub fn find(query: FindQuery) -> Result<Vec<FindResult>>` with pattern, path, type filter, extension, depth, hidden flags
- **Test:** Find .rs files in own crate

### Task 6: fs-grep (ripgrep replacement)
- **Crate:** `crates/grep/`
- **Deps:** grep-regex, grep-searcher, grep-matcher, grep-printer, ignore
- **Deliverable:** `fs grep "pattern"` searches file contents with colored output
- **API:** `pub fn search(query: GrepQuery) -> Result<Vec<GrepMatch>>` with pattern, path, case-insensitive, context lines, file type
- **Test:** Search for "fn main" in own crate

### Task 7: fs-preview (bat replacement)
- **Crate:** `crates/preview/`
- **Deps:** syntect
- **Deliverable:** `fs cat file.rs` shows file with syntax highlighting and line numbers
- **API:** `pub fn highlight(path, opts) -> Result<Vec<HighlightedLine>>` where each line has styled spans
- **Test:** Highlight a .rs file, verify lines returned

### Task 8: fs-listing (eza replacement)
- **Crate:** `crates/listing/`
- **Deps:** git2, lscolors, uzers, chrono
- **Deliverable:** `fs ls` shows files with colors, `fs ls -l` with permissions/size/date, `fs ls --git` with git status
- **API:** `pub fn list(path, opts) -> Result<Vec<ListEntry>>` where ListEntry has: name, size, modified, permissions, owner, git_status
- **Test:** List own crate's directory

### Task 9: fs-codestats (tokei replacement)
- **Crate:** `crates/codestats/`
- **Deps:** tokei (as library)
- **Deliverable:** `fs stats` shows code/comment/blank line counts by language in a table
- **API:** `pub fn count(path) -> Result<CodeReport>` wrapping tokei's Languages API
- **Test:** Count lines in own workspace

### Task 10: fs-cleanup (dedup + recommendations)
- **Crate:** `crates/cleanup/`
- **Deps:** blake3, xxhash-rust, rayon
- **Deliverable:** `fs dupes` finds duplicate files using three-phase hashing
- **API:** `pub fn find_duplicates(path, callback) -> Result<Vec<DuplicateGroup>>`
- **Test:** Create temp files with identical content, verify detected

### Task 11: fs-fuzzy (fzf replacement)
- **Crate:** `crates/fuzzy/`
- **Deps:** nucleo-matcher, ratatui, crossterm
- **Deliverable:** `fs fzf` reads stdin, provides interactive fuzzy picker
- **API:** `pub fn score(pattern, item) -> Option<Score>` for the matcher, plus a TUI picker widget
- **Test:** Score "main" against "main.rs" returns high score

### Task 12: fs-daemon (background service)
- **Crate:** `crates/daemon/`
- **Deps:** notify, tokio, serde, serde_json
- **Deliverable:** Filesystem watcher + IPC socket (defer to Sprint 2 if needed)
- **API:** `pub async fn start(config) -> Result<()>`
- **Priority:** LOWEST — other crates work without it
