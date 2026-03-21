//! fs — unified file, directory, and system operations tool.

use clap::{CommandFactory, Parser, Subcommand};
use color_eyre::eyre::Result;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "fs", about = "Unified file, directory, and system operations tool")]
#[command(version, long_about = None)]
struct Cli {
    /// Output as JSON
    #[arg(long, global = true)]
    json: bool,

    /// Enable verbose logging (INFO level). Default is WARN.
    #[arg(long, short, global = true)]
    verbose: bool,

    /// Disable ANSI color output (sets NO_COLOR=1)
    #[arg(long, global = true)]
    no_color: bool,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Find files by name, type, size, date (fd replacement)
    ///
    /// Examples:
    ///   fs find "*.rs"                   # glob match in current dir
    ///   fs find "test" src/ -t f         # only files under src/
    ///   fs find -e json --hidden         # find hidden JSON files
    ///   fs find "lib" . -d 2             # limit depth to 2
    #[cfg(feature = "finder")]
    Find {
        /// Search pattern (glob or regex)
        pattern: Option<String>,
        /// Root directory to search
        #[arg(default_value = ".")]
        path: String,
        /// File type: f(ile), d(ir), l(ink)
        #[arg(short = 't', long = "type")]
        file_type: Option<String>,
        /// Filter by extension
        #[arg(short, long)]
        extension: Option<String>,
        /// Max depth
        #[arg(short = 'd', long)]
        max_depth: Option<usize>,
        /// Include hidden files
        #[arg(long)]
        hidden: bool,
    },

    /// Search file contents (ripgrep replacement)
    ///
    /// Examples:
    ///   fs grep "TODO" src/             # search for TODO in src/
    ///   fs grep "fn main" . -t rust     # only Rust files
    ///   fs grep -i "error" logs/ -A 3   # case-insensitive, 3 lines after
    ///   fs grep "panic" . -B 2 -A 2     # context before and after
    #[cfg(feature = "grep")]
    Grep {
        /// Search pattern (regex)
        pattern: String,
        /// Root directory to search
        #[arg(default_value = ".")]
        path: String,
        /// File type filter (e.g., rust, py, js)
        #[arg(short = 't', long = "type")]
        file_type: Option<String>,
        /// Case insensitive
        #[arg(short = 'i', long)]
        ignore_case: bool,
        /// Lines of context after match
        #[arg(short = 'A')]
        after: Option<usize>,
        /// Lines of context before match
        #[arg(short = 'B')]
        before: Option<usize>,
    },

    /// Fuzzy find files interactively (fzf replacement)
    #[cfg(feature = "fuzzy")]
    Fzf,

    /// List directory contents (eza replacement)
    ///
    /// Examples:
    ///   fs ls                            # current directory
    ///   fs ls -la /tmp                   # long format, show hidden
    ///   fs ls --tree --level 2 src/      # tree view, depth 2
    ///   fs ls --sort size --git          # sort by size, show git status
    #[cfg(feature = "listing")]
    Ls {
        /// Directory to list
        #[arg(default_value = ".")]
        path: String,
        /// Long format
        #[arg(short, long)]
        long: bool,
        /// Show hidden files
        #[arg(short, long)]
        all: bool,
        /// Tree view
        #[arg(long)]
        tree: bool,
        /// Tree depth
        #[arg(long, default_value = "3")]
        level: usize,
        /// Sort by: name, size, modified
        #[arg(long, default_value = "name")]
        sort: String,
        /// Show git status
        #[arg(long)]
        git: bool,
    },

    /// View file with syntax highlighting (bat replacement)
    ///
    /// Examples:
    ///   fs cat src/main.rs               # full file with highlighting
    ///   fs cat --line-range 10:30 lib.rs  # lines 10-30 only
    ///   fs cat file1.rs file2.rs          # multiple files
    #[cfg(feature = "preview")]
    Cat {
        /// Files to display
        files: Vec<String>,
        /// Line range (e.g., 10:20)
        #[arg(long)]
        line_range: Option<String>,
    },

    /// Analyze disk usage (dust replacement)
    ///
    /// Examples:
    ///   fs usage                          # current dir, depth 3
    ///   fs usage /home -d 1              # top-level dirs only
    ///   fs usage target/ -d 5            # deep scan of target/
    #[cfg(feature = "usage")]
    Usage {
        /// Directory to analyze
        #[arg(default_value = ".")]
        path: String,
        /// Max depth
        #[arg(short = 'd', long, default_value = "3")]
        depth: usize,
    },

    /// Interactive cleanup (ncdu replacement)
    #[cfg(feature = "cleanup")]
    Clean {
        /// Directory to clean
        #[arg(default_value_t = default_home())]
        path: String,
    },

    /// Find duplicate files
    #[cfg(feature = "cleanup")]
    Dupes {
        /// Directory to check
        #[arg(default_value_t = default_home())]
        path: String,
    },

    /// Show disk and mount info (duf replacement)
    #[cfg(feature = "disks")]
    Disks,

    /// System monitor (btop replacement)
    #[cfg(feature = "system")]
    Top,

    /// Process viewer (procs replacement)
    #[cfg(feature = "procs")]
    Ps {
        /// Sort by: cpu, mem, pid, name
        #[arg(long, default_value = "cpu")]
        sort: String,
        /// Show process tree
        #[arg(long)]
        tree: bool,
    },

    /// Code statistics (tokei replacement)
    #[cfg(feature = "codestats")]
    Stats {
        /// Directory to analyze
        #[arg(default_value = ".")]
        path: String,
    },

    /// Generate shell completions
    Completions {
        /// Shell to generate completions for (bash, zsh, fish, elvish, powershell)
        shell: clap_complete::Shell,
    },

    /// Build or manage the search index
    Index {
        /// Directory to index
        #[arg(default_value_t = default_home())]
        path: String,
        /// Clear existing index first
        #[arg(long)]
        fresh: bool,
        /// Additional directories to exclude
        #[arg(long, value_delimiter = ',')]
        exclude: Vec<String>,
    },

    /// Search the index (FTS + filtered queries)
    Search {
        /// Search query (text or glob)
        query: String,
        /// Minimum file size (e.g., 10MB)
        #[arg(long)]
        min_size: Option<String>,
        /// Filter by category
        #[arg(long)]
        category: Option<String>,
    },

    /// Launch the unified terminal UI
    #[cfg(feature = "tui")]
    Tui,

    /// Start the web dashboard server
    #[cfg(feature = "serve")]
    Serve {
        /// Port to listen on
        #[arg(long, default_value = "3141")]
        port: u16,
        /// Open browser
        #[arg(long)]
        open: bool,
    },
}

fn default_home() -> String {
    dirs::home_dir()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|| ".".into())
}

/// Format a number with thousand separators.
#[allow(dead_code)]
fn format_count(n: u64) -> String {
    let s = n.to_string();
    let mut result = String::new();
    for (i, c) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            result.push(',');
        }
        result.push(c);
    }
    result.chars().rev().collect()
}

/// Parse a human-readable size string into bytes.
fn parse_size(s: &str) -> Option<u64> {
    let s = s.trim().to_uppercase();
    let (num_str, mult) = if s.ends_with("GB") {
        (&s[..s.len() - 2], 1_000_000_000u64)
    } else if s.ends_with("MB") {
        (&s[..s.len() - 2], 1_000_000u64)
    } else if s.ends_with("KB") {
        (&s[..s.len() - 2], 1_000u64)
    } else if s.ends_with('B') {
        (&s[..s.len() - 1], 1u64)
    } else {
        (s.as_str(), 1u64)
    };
    num_str.trim().parse::<f64>().ok().map(|n| (n * mult as f64) as u64)
}

fn parse_category(s: &str) -> fs_core::FileCategory {
    match s.to_lowercase().as_str() {
        "document" | "doc" | "docs" => fs_core::FileCategory::Document,
        "image" | "img" | "images" => fs_core::FileCategory::Image,
        "video" | "vid" | "videos" => fs_core::FileCategory::Video,
        "audio" | "music" => fs_core::FileCategory::Audio,
        "code" | "src" => fs_core::FileCategory::Code,
        "archive" | "zip" => fs_core::FileCategory::Archive,
        "cache" | "temp" | "tmp" => fs_core::FileCategory::Cache,
        _ => fs_core::FileCategory::Other,
    }
}

fn main() -> Result<()> {
    color_eyre::install()?;

    let cli = Cli::parse();

    // Set NO_COLOR if requested (before any output)
    if cli.no_color {
        // SAFETY: set_var is called before any threads are spawned, at the
        // very start of main, so there are no concurrent reads of the env.
        unsafe { std::env::set_var("NO_COLOR", "1") };
    }

    // Default to warn unless --verbose or RUST_LOG is set
    let env_filter = if std::env::var("RUST_LOG").is_ok() {
        tracing_subscriber::EnvFilter::from_default_env()
    } else if cli.verbose {
        tracing_subscriber::EnvFilter::new("info")
    } else {
        tracing_subscriber::EnvFilter::new("warn")
    };

    tracing_subscriber::fmt()
        .with_env_filter(env_filter)
        .init();

    match cli.command {
        // --- Shell completions ---
        Commands::Completions { shell } => {
            let mut cmd = Cli::command();
            clap_complete::generate(shell, &mut cmd, "fs", &mut std::io::stdout());
        }

        // --- Index-based commands (use SQLite) ---
        Commands::Index { path, fresh, exclude } => {
            let config = fs_core::config::load();
            let conn = fs_core::db::open(&config.database.path)?;
            let root = PathBuf::from(path);

            if fresh {
                eprintln!("Clearing existing index...");
                fs_core::indexer::clear(&conn)?;
            }

            let mut all_excludes = config.scan.exclude.clone();
            all_excludes.extend(exclude);

            let pb = indicatif::ProgressBar::new_spinner();
            pb.set_style(indicatif::ProgressStyle::with_template(
                "{spinner:.cyan} {msg} [{elapsed_precise}]",
            )?);
            pb.set_message("Indexing...");
            pb.enable_steady_tick(std::time::Duration::from_millis(100));

            let scan_id = fs_core::indexer::run_scan(&conn, &root, &all_excludes, |progress| {
                pb.set_message(format!(
                    "{} files ({}) — {}",
                    progress.files_scanned,
                    bytesize::ByteSize(progress.bytes_scanned),
                    progress.current_dir.as_deref().unwrap_or(""),
                ));
            })?;

            pb.finish_with_message(format!("Index complete (id: {scan_id})"));
        }

        Commands::Search { query, min_size, category } => {
            let config = fs_core::config::load();
            let conn = fs_core::db::open(&config.database.path)?;
            let search_query = fs_core::SearchQuery {
                query,
                min_size: min_size.as_deref().and_then(parse_size),
                category: category.as_deref().map(parse_category),
                limit: Some(50),
                ..Default::default()
            };
            let results = fs_core::searcher::search(&conn, &search_query)?;
            for result in &results {
                println!("{:>10}  {}", bytesize::ByteSize(result.entry.size), result.entry.path.display());
            }
            println!("\n{} results found.", results.len());
        }

        // --- Live commands (no index needed) ---
        #[cfg(feature = "finder")]
        Commands::Find { pattern, path, file_type, extension, max_depth, hidden } => {
            let query = fs_finder::FindQuery {
                pattern,
                path: PathBuf::from(&path),
                file_type: file_type
                    .as_deref()
                    .map(fs_finder::FileType::from_str_code)
                    .unwrap_or_default(),
                extension,
                max_depth,
                hidden,
                no_ignore: false,
            };
            let results = fs_finder::find(query)?;
            if cli.json {
                let paths: Vec<&str> = results
                    .iter()
                    .filter_map(|r| r.path.to_str())
                    .collect();
                println!("{}", serde_json::to_string_pretty(&paths)?);
            } else {
                for result in &results {
                    println!("{}", result.path.display());
                }
            }
        }

        #[cfg(feature = "grep")]
        Commands::Grep { pattern, path, file_type, ignore_case, after, before } => {
            let query = fs_grep::GrepQuery {
                pattern,
                path: PathBuf::from(&path),
                case_insensitive: ignore_case,
                file_type,
                context_before: before.unwrap_or(0),
                context_after: after.unwrap_or(0),
            };
            let matches = fs_grep::search(query)?;
            if cli.json {
                let json_matches: Vec<serde_json::Value> = matches.iter().map(|m| {
                    serde_json::json!({
                        "path": m.path.to_string_lossy(),
                        "line_number": m.line_number,
                        "line_content": m.line_content,
                        "match_ranges": m.match_ranges.iter()
                            .map(|r| serde_json::json!({"start": r.start, "end": r.end}))
                            .collect::<Vec<_>>(),
                    })
                }).collect();
                println!("{}", serde_json::to_string_pretty(&json_matches)?);
            } else {
                let output = fs_grep::printer::format_matches(&matches);
                print!("{output}");
                eprintln!("\n{} matches found.", matches.len());
            }
        }

        #[cfg(feature = "fuzzy")]
        Commands::Fzf => {
            use std::io::BufRead;
            let stdin = std::io::stdin();
            let items: Vec<String> = stdin.lock().lines().filter_map(|l| l.ok()).collect();
            if items.is_empty() {
                eprintln!("fs fzf: no input (pipe lines via stdin)");
                std::process::exit(1);
            }
            match fs_fuzzy::pick(items)? {
                Some(selected) => println!("{selected}"),
                None => std::process::exit(130),
            }
        }

        #[cfg(feature = "listing")]
        Commands::Ls { path, long, all, tree, level, sort, git } => {
            let target = PathBuf::from(&path);
            let opts = fs_listing::ListOptions {
                long,
                all,
                tree,
                level,
                sort,
                git,
            };
            let entries = fs_listing::list(&target, &opts)
                .map_err(|e| color_eyre::eyre::eyre!("{e}"))?;

            if cli.json {
                let json_entries: Vec<serde_json::Value> = entries
                    .iter()
                    .map(|e| {
                        serde_json::json!({
                            "name": e.name,
                            "path": e.path,
                            "size": e.size,
                            "modified": e.modified,
                            "is_dir": e.is_dir,
                            "is_symlink": e.is_symlink,
                            "permissions": e.permissions,
                            "owner": e.owner,
                            "group": e.group,
                            "git_status": e.git_status.map(|s| s.as_char().to_string()),
                        })
                    })
                    .collect();
                println!("{}", serde_json::to_string_pretty(&json_entries)?);
            } else {
                let lines = fs_listing::format_entries(&entries, &opts);
                for line in &lines {
                    println!("{line}");
                }
            }
        }

        #[cfg(feature = "preview")]
        Commands::Cat { files, line_range } => {
            let parsed_range = line_range.as_deref().and_then(|r| {
                let parts: Vec<&str> = r.split(':').collect();
                if parts.len() == 2 {
                    let start = parts[0].parse::<usize>().ok()?;
                    let end = parts[1].parse::<usize>().ok()?;
                    Some((start, end))
                } else {
                    None
                }
            });

            for file in &files {
                let path = PathBuf::from(file);
                // Print header
                println!("{}", fs_preview::header::file_header(&path));

                let opts = fs_preview::PreviewOptions {
                    line_range: parsed_range,
                    ..Default::default()
                };

                match fs_preview::highlight(&path, opts) {
                    Ok(lines) => {
                        let width = lines
                            .last()
                            .map(|l| l.line_number.to_string().len())
                            .unwrap_or(1);
                        for line in &lines {
                            println!(
                                "\x1b[90m{:>width$}\x1b[0m  {}",
                                line.line_number,
                                line.content,
                                width = width,
                            );
                        }
                    }
                    Err(e) => {
                        eprintln!("Error previewing {file}: {e}");
                    }
                }
            }
        }

        #[cfg(feature = "usage")]
        Commands::Usage { path, depth } => {
            let target = PathBuf::from(&path);
            let opts = fs_usage::UsageOptions {
                max_depth: depth,
                include_hidden: false,
            };
            let tree = fs_usage::analyze(&target, opts)?;
            let output = fs_usage::display::format_tree(&tree);
            println!("{output}");
        }

        #[cfg(feature = "cleanup")]
        Commands::Clean { path } => {
            let target = PathBuf::from(&path);
            let recommendations = fs_cleanup::recommend(&target)
                .map_err(|e| color_eyre::eyre::eyre!("{e}"))?;

            if recommendations.is_empty() {
                println!("No cleanup recommendations found.");
            } else {
                let total_savings: u64 = recommendations.iter().map(|r| r.size).sum();

                // Group by kind
                let large: Vec<_> = recommendations.iter()
                    .filter(|r| r.kind == fs_cleanup::RecommendationKind::LargeFile)
                    .collect();
                let old: Vec<_> = recommendations.iter()
                    .filter(|r| r.kind == fs_cleanup::RecommendationKind::OldFile)
                    .collect();
                let cache: Vec<_> = recommendations.iter()
                    .filter(|r| r.kind == fs_cleanup::RecommendationKind::CacheDir)
                    .collect();

                if !cache.is_empty() {
                    println!("Cache/build directories:");
                    for r in &cache {
                        println!("  {:>10}  {}", fs_cleanup::format_size(r.size), r.path.display());
                    }
                    println!();
                }

                if !large.is_empty() {
                    println!("Large files (>100 MB):");
                    for r in large.iter().take(20) {
                        println!("  {:>10}  {}", fs_cleanup::format_size(r.size), r.path.display());
                    }
                    if large.len() > 20 {
                        println!("  ... and {} more", large.len() - 20);
                    }
                    println!();
                }

                if !old.is_empty() {
                    println!("Old files (not modified in 1+ year):");
                    for r in old.iter().take(20) {
                        println!("  {:>10}  {}", fs_cleanup::format_size(r.size), r.path.display());
                    }
                    if old.len() > 20 {
                        println!("  ... and {} more", old.len() - 20);
                    }
                    println!();
                }

                println!("Total potential savings: {}", fs_cleanup::format_size(total_savings));
            }
        }

        #[cfg(feature = "cleanup")]
        Commands::Dupes { path } => {
            let target = PathBuf::from(&path);
            let opts = fs_cleanup::DupeOptions::default();

            let pb = indicatif::ProgressBar::new_spinner();
            pb.set_style(indicatif::ProgressStyle::with_template(
                "{spinner:.cyan} {msg} [{elapsed_precise}]",
            )?);
            pb.enable_steady_tick(std::time::Duration::from_millis(100));

            let groups = fs_cleanup::find_duplicates(&target, opts, |prog| {
                pb.set_message(format!(
                    "[{}] {}/{}",
                    prog.phase, prog.processed, prog.total,
                ));
            }).map_err(|e| color_eyre::eyre::eyre!("{e}"))?;

            pb.finish_and_clear();

            if groups.is_empty() {
                println!("No duplicate files found.");
            } else {
                let total_wasted: u64 = groups.iter().map(|g| g.wasted_bytes).sum();

                for (i, group) in groups.iter().enumerate() {
                    println!(
                        "Group {} — {} each, {} wasted ({} files)",
                        i + 1,
                        fs_cleanup::format_size(group.file_size),
                        fs_cleanup::format_size(group.wasted_bytes),
                        group.paths.len(),
                    );
                    for p in &group.paths {
                        println!("  {}", p.display());
                    }
                    println!();
                }

                println!(
                    "{} duplicate groups, {} total wasted",
                    groups.len(),
                    fs_cleanup::format_size(total_wasted),
                );
            }
        }

        #[cfg(feature = "disks")]
        Commands::Disks => {
            let mounts = fs_disks::mounts()?;
            if cli.json {
                println!("{}", serde_json::to_string_pretty(&mounts)?);
            } else {
                print!("{}", fs_disks::display::format_table(&mounts));
            }
        }

        #[cfg(feature = "system")]
        Commands::Top => {
            let snap = fs_system::snapshot()
                .map_err(|e| color_eyre::eyre::eyre!("{}", e))?;

            if cli.json {
                let json = serde_json::json!({
                    "hostname": snap.hostname,
                    "os": snap.os,
                    "kernel": snap.kernel,
                    "uptime_secs": snap.uptime,
                    "cpu_usage_percent": snap.cpu.total_usage,
                    "cpu_cores": snap.cpu.core_count,
                    "memory_total": snap.memory.total,
                    "memory_used": snap.memory.used,
                    "memory_available": snap.memory.available,
                    "load_average": [snap.load_average.one, snap.load_average.five, snap.load_average.fifteen],
                    "top_processes": snap.top_processes.iter().map(|p| {
                        serde_json::json!({
                            "pid": p.pid,
                            "name": p.name,
                            "cpu": p.cpu_usage,
                            "memory": p.memory,
                        })
                    }).collect::<Vec<_>>(),
                });
                println!("{}", serde_json::to_string_pretty(&json)?);
            } else {
                println!("  {} — {} (kernel {})", snap.hostname, snap.os, snap.kernel);
                println!("  Uptime: {}", fs_system::format_uptime(snap.uptime));
                println!("  Load:   {:.2}  {:.2}  {:.2}", snap.load_average.one, snap.load_average.five, snap.load_average.fifteen);
                println!();

                println!("  CPU: {} ({} cores)", snap.cpu.brand, snap.cpu.core_count);
                println!("  Total: {}", fs_system::bar(snap.cpu.total_usage as f64, 40));
                for core in &snap.cpu.cores {
                    println!("    {:<5} {}", core.name, fs_system::bar(core.usage as f64, 30));
                }
                println!();

                println!("  Memory: {} / {} (available: {})",
                    fs_system::format_bytes(snap.memory.used),
                    fs_system::format_bytes(snap.memory.total),
                    fs_system::format_bytes(snap.memory.available),
                );
                println!("  {}", fs_system::bar(snap.memory.usage_percent, 40));
                if snap.memory.swap_total > 0 {
                    let swap_pct = (snap.memory.swap_used as f64 / snap.memory.swap_total as f64) * 100.0;
                    println!("  Swap:   {} / {} {}",
                        fs_system::format_bytes(snap.memory.swap_used),
                        fs_system::format_bytes(snap.memory.swap_total),
                        fs_system::bar(swap_pct, 30),
                    );
                }
                println!();

                if !snap.network.interfaces.is_empty() {
                    println!("  Network:");
                    for iface in snap.network.interfaces.iter().take(5) {
                        println!("    {:<12} RX: {:>10}  TX: {:>10}",
                            iface.name,
                            fs_system::format_bytes(iface.bytes_received),
                            fs_system::format_bytes(iface.bytes_transmitted),
                        );
                    }
                    println!();
                }

                if !snap.top_processes.is_empty() {
                    println!("  Top processes by CPU:");
                    println!("  {:>7}  {:>6}  {:>10}  {}", "PID", "CPU%", "MEM", "NAME");
                    for p in &snap.top_processes {
                        println!("  {:>7}  {:>5.1}%  {:>10}  {}",
                            p.pid,
                            p.cpu_usage,
                            fs_system::format_bytes(p.memory),
                            p.name,
                        );
                    }
                }
            }
        }

        #[cfg(feature = "procs")]
        Commands::Ps { sort, tree } => {
            let opts = fs_procs::ListOptions {
                sort: fs_procs::filter::SortField::from_str(&sort),
                tree,
                ..Default::default()
            };
            let procs = fs_procs::list(&opts)
                .map_err(|e| color_eyre::eyre::eyre!("{e}"))?;

            if tree {
                let roots = fs_procs::build_tree(&procs);
                let lines = fs_procs::tree::format_tree(&roots);
                println!(
                    "{:<8} {:<10} {:>6} {:>8} {}",
                    "PID", "USER", "CPU%", "MEM", "NAME"
                );
                println!("{}", "-".repeat(60));
                for (prefix, p) in &lines {
                    println!(
                        "{:<8} {:<10} {:>5.1}% {:>8} {}{}",
                        p.pid,
                        &p.user.get(..10.min(p.user.len())).unwrap_or(&p.user),
                        p.cpu_percent,
                        fs_procs::format_memory(p.memory_bytes),
                        prefix,
                        p.name,
                    );
                }
            } else {
                println!(
                    "{:<8} {:<10} {:>6} {:>8} {:<20} {}",
                    "PID", "USER", "CPU%", "MEM", "NAME", "COMMAND"
                );
                println!("{}", "-".repeat(90));
                for p in &procs {
                    let name_display: String = p.name.chars().take(20).collect();
                    let cmd_display: String = p.command.chars().take(60).collect();
                    println!(
                        "{:<8} {:<10} {:>5.1}% {:>8} {:<20} {}",
                        p.pid,
                        &p.user.get(..10.min(p.user.len())).unwrap_or(&p.user),
                        p.cpu_percent,
                        fs_procs::format_memory(p.memory_bytes),
                        name_display,
                        cmd_display,
                    );
                }
            }
            println!("\n{} processes", procs.len());
        }

        #[cfg(feature = "codestats")]
        Commands::Stats { path } => {
            let root = PathBuf::from(&path);
            let report = fs_codestats::count(&root)
                .map_err(|e| color_eyre::eyre::eyre!("{e}"))?;
            if cli.json {
                println!("{}", serde_json::to_string_pretty(&report)?);
            } else {
                print!("{}", fs_codestats::display::TableDisplay(&report));
            }
        }

        #[cfg(feature = "tui")]
        Commands::Tui => {
            fs_tui::run()?;
        }

        #[cfg(feature = "serve")]
        Commands::Serve { port, open } => {
            let rt = tokio::runtime::Runtime::new()?;
            rt.block_on(async {
                if open {
                    let url = format!("http://localhost:{port}");
                    // Delay opening browser to give server time to bind
                    tokio::spawn(async move {
                        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
                        let _ = open::that(&url);
                    });
                }
                fs_server::run(port).await
            })?;
        }
    }

    Ok(())
}
