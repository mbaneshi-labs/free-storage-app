# Sprint 4 — Polish, Ship, Complete

## Goal
Fix all rough edges, implement remaining features, push to GitHub, make it installable.

## Task Assignments

### Task 1: GitHub Setup + README
- Init git repo in /Users/bm/free-storage-app
- Create repo on GitHub under mbaneshi account
- Write proper README.md with: description, features list, install instructions, usage examples, screenshots placeholder
- Add CLAUDE.md, .gitignore updates
- Initial commit + push
- Result: project/results/github-setup.md

### Task 2: TUI Polish — Fix Colors & Layout
- Fix disk table: Used/Avail columns show empty — investigate and fix
- Make all screens use consistent, visible colors (avoid DarkGray on dark terminals)
- Fix all screens: files, find, grep, usage, system, cleanup — ensure text is bright enough
- Test each screen renders properly
- Fix any compile warnings
- Result: project/results/tui-polish.md

### Task 3: fs fzf — Interactive Fuzzy Picker
- Implement crates/fuzzy/src/lib.rs using nucleo-matcher
- Reads items from stdin (pipe-friendly: `fs find | fs fzf`)
- Interactive TUI picker: type to filter, j/k navigate, Enter select
- Output selected item(s) to stdout
- Wire Commands::Fzf in CLI
- Add test
- Result: project/results/fs-fuzzy.md

### Task 4: Web Dashboard Polish
- Fix frontend build if needed
- Test all 4 pages work with real API data
- Add auto-refresh to dashboard (every 5s)
- Add error states (show "Server not running" if API unreachable)
- Style polish: ensure all tables/bars render correctly
- Result: project/results/web-polish.md

### Task 5: Server — Embed Frontend + Open Browser
- Ensure rust-embed serves frontend/build/ correctly
- Verify fs serve --open opens browser to working dashboard
- Add /api/cleanup/recommend endpoint
- Add /api/cleanup/dupes endpoint
- Result: project/results/server-polish.md

### Task 6: CLI — Final Polish
- Ensure all commands produce clean output (no tracing noise)
- Test every command works: find, grep, ls, cat, usage, disks, top, ps, stats, dupes, clean, search, index
- Fix any broken commands
- Add --help examples to each subcommand
- Run cargo clippy across entire workspace, fix all warnings
- Result: project/results/cli-final.md

### Task 7: Add fs to PATH + Install Script
- Create install.sh that: builds release, copies to /usr/local/bin/fs or ~/.local/bin/fs
- Add shell completion install instructions
- Create a Makefile or justfile with: build, install, test, clean targets
- Result: project/results/install.md
