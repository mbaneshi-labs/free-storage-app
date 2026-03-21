# Roadmap

## Sprint 1: Core Feature Crates -- DONE

- [x] Set up Cargo workspace with 16 crates
- [x] Define `core::models` -- all shared types
- [x] Implement `core::db` -- schema creation, migrations, PRAGMAs
- [x] Implement `core::scanner` -- jwalk parallel walk
- [x] Implement `core::indexer` -- scan-to-DB pipeline
- [x] Implement fs-finder (fd replacement)
- [x] Implement fs-grep (ripgrep replacement)
- [x] Implement fs-usage (dust replacement)
- [x] Implement fs-preview (bat replacement)
- [x] Implement fs-listing (eza replacement)
- [x] Implement fs-system (btop replacement)
- [x] Implement fs-procs (procs replacement)
- [x] Implement fs-disks (duf replacement)
- [x] Implement fs-codestats (tokei replacement)
- [x] Implement fs-cleanup (dedup + recommendations)
- [x] 45 tests passing

## Sprint 2: TUI + Server + CLI Polish -- DONE

- [x] TUI core framework (message-passing architecture)
- [x] TUI Dashboard screen (live CPU/mem/disk stats)
- [x] TUI Help screen (keybinding reference)
- [x] Axum server with 8 API routes
- [x] CLI polish (--verbose, --no-color, completions)
- [x] SvelteKit scaffold (adapter-static, Tailwind 4)

## Sprint 3: TUI Screens + Web Pages -- DONE

- [x] TUI Files screen (directory browser + syntax preview)
- [x] TUI Find screen (interactive file finder)
- [x] TUI Grep screen (regex content search)
- [x] TUI Usage screen (disk usage tree, drill-down)
- [x] TUI System screen (CPU sparklines, process table)
- [x] TUI Cleanup screen (recommendations viewer)
- [x] SvelteKit Dashboard page (CPU/mem bars, disk table)
- [x] SvelteKit System page (process table)
- [x] SvelteKit Usage page (tree view, drill-down)
- [x] SvelteKit Files page (search + file list)
- [x] 49 tests passing

## Sprint 4: Polish + Ship -- DONE

- [x] TUI color fixes for dark terminals
- [x] fs-fuzzy crate (fzf replacement with nucleo-matcher)
- [x] Web polish (auto-refresh, error handling)
- [x] Server: 4 new endpoints (ls, cat, cleanup/recommend, cleanup/dupes)
- [x] CLI final polish (fs fzf, fs search, fs completions)
- [x] GitHub repository setup (public)
- [x] Makefile + install.sh
- [x] GitHub Release v0.1.0 with macOS ARM64 binary
- [x] Documentation site on GitHub Pages (3 pages)
- [x] 53 tests passing, 0 warnings

## Future -- Not Yet Started

### High Priority
- [ ] Cross-compilation (Linux x86_64/ARM64, macOS x86_64, Windows) + CI with GitHub Actions
- [ ] `fs daemon` implementation -- background filesystem watcher for real-time index updates
- [ ] TUI screen polish -- CPU history sparklines fill over time, Files screen search/filter
- [ ] More tests -- integration tests for CLI output, TUI rendering (TestBackend), API responses

### Medium Priority
- [ ] Performance benchmarks -- compare `fs find` vs `fd`, `fs grep` vs `rg`, `fs usage` vs `dust`
- [ ] Configuration file -- `~/.config/fs/config.toml` for defaults, excludes, theme, port
- [ ] Content search indexing -- extend SQLite index for trigram-based content search
- [ ] Web dashboard charts -- LayerChart or D3 visualizations (treemap, pie, timeline)
- [ ] File operations -- `fs mv`, `fs cp`, `fs rm` with preview and undo
- [ ] Crate publishing -- publish feature crates individually on crates.io

### Low Priority
- [ ] Plugin system -- custom commands via dynamic loading or WASM
- [ ] Remote scanning -- SSH/SFTP support
- [ ] Cloud storage -- S3/GCS bucket scanning
- [ ] Mobile companion -- app connecting to `fs serve`
- [ ] AI integration -- natural language queries

### Community / Open Source
- [ ] Issue templates -- bug report and feature request templates
- [ ] CI/CD pipeline -- GitHub Actions for build, test, clippy, release
- [ ] Package managers -- Homebrew formula, AUR package, Nix flake
- [ ] Localization -- i18n support
