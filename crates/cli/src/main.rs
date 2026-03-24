//! fs — unified file, directory, and system operations tool.

mod commands;

use clap::{CommandFactory, Parser, Subcommand, ValueEnum};
use color_eyre::eyre::Result;

/// Sort field for `fs ls` command.
#[derive(Debug, Clone, Copy, ValueEnum)]
enum LsSortField {
    /// Sort by name (directories first, then alphabetical).
    Name,
    /// Sort by file size (largest first).
    Size,
    /// Sort by last-modified time (newest first).
    Modified,
}

impl From<LsSortField> for fs_listing::SortField {
    fn from(f: LsSortField) -> Self {
        match f {
            LsSortField::Name => fs_listing::SortField::Name,
            LsSortField::Size => fs_listing::SortField::Size,
            LsSortField::Modified => fs_listing::SortField::Modified,
        }
    }
}

/// Sort field for `fs ps` command.
#[derive(Debug, Clone, Copy, ValueEnum)]
enum PsSortField {
    /// Sort by CPU usage (descending).
    Cpu,
    /// Sort by memory usage (descending).
    Mem,
    /// Sort by PID (ascending).
    Pid,
    /// Sort by name (ascending, case-insensitive).
    Name,
}

impl From<PsSortField> for fs_procs::filter::SortField {
    fn from(f: PsSortField) -> Self {
        match f {
            PsSortField::Cpu => fs_procs::filter::SortField::Cpu,
            PsSortField::Mem => fs_procs::filter::SortField::Mem,
            PsSortField::Pid => fs_procs::filter::SortField::Pid,
            PsSortField::Name => fs_procs::filter::SortField::Name,
        }
    }
}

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
        #[arg(long, value_enum, default_value_t = LsSortField::Name)]
        sort: LsSortField,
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
        /// Max depth (defaults to config value, usually 3)
        #[arg(short = 'd', long)]
        depth: Option<usize>,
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

    /// Move or rename files and directories
    ///
    /// Examples:
    ///   fs mv old.txt new.txt             # rename
    ///   fs mv file.txt ~/Documents/       # move into directory
    #[cfg(feature = "cleanup")]
    Mv {
        /// Source path
        src: String,
        /// Destination path
        dst: String,
    },

    /// Copy files and directories
    ///
    /// Examples:
    ///   fs cp file.txt backup.txt         # copy file
    ///   fs cp -r src/ src_backup/         # copy directory
    #[cfg(feature = "cleanup")]
    Cp {
        /// Source path
        src: String,
        /// Destination path
        dst: String,
    },

    /// Remove files and directories (moves to trash by default)
    ///
    /// Examples:
    ///   fs rm old.log                     # move to trash
    ///   fs rm --permanent tmp/ junk.txt   # permanently delete
    #[cfg(feature = "cleanup")]
    Rm {
        /// Files/directories to remove
        paths: Vec<String>,
        /// Permanently delete instead of moving to trash
        #[arg(long)]
        permanent: bool,
    },

    /// Create directories (including parents)
    ///
    /// Examples:
    ///   fs mkdir new_project/src/lib      # creates full path
    #[cfg(feature = "cleanup")]
    Mkdir {
        /// Directory path to create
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
        #[arg(long, value_enum, default_value_t = PsSortField::Cpu)]
        sort: PsSortField,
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

    /// View or edit configuration
    Config {
        #[command(subcommand)]
        action: ConfigAction,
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
        /// Port to listen on (defaults to config value, usually 3141)
        #[arg(long)]
        port: Option<u16>,
        /// Open browser
        #[arg(long)]
        open: bool,
    },

    /// Background filesystem watcher daemon
    #[cfg(feature = "daemon")]
    Daemon {
        #[command(subcommand)]
        action: DaemonAction,
    },
}

#[cfg(feature = "daemon")]
#[derive(Subcommand)]
enum DaemonAction {
    /// Start the background watcher daemon
    Start,
    /// Stop a running daemon
    Stop,
    /// Show daemon status
    Status,
}

#[derive(Subcommand)]
enum ConfigAction {
    /// Print current configuration as TOML
    Show,
    /// Print the config file path
    Path,
    /// Create a default config file (if none exists)
    Init,
    /// Open the config file in $EDITOR
    Edit,
}

fn default_home() -> String {
    dirs::home_dir()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|| ".".into())
}

fn main() -> Result<()> {
    let use_color = !std::env::args().any(|a| a == "--no-color")
        && std::env::var_os("NO_COLOR").is_none();
    if !use_color {
        color_eyre::config::HookBuilder::default()
            .display_env_section(false)
            .install()?;
    } else {
        color_eyre::install()?;
    }

    let cli = Cli::parse();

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

    let config = fs_core::config::load();

    match cli.command {
        Commands::Config { action } => {
            match action {
                ConfigAction::Show => commands::config::show()?,
                ConfigAction::Path => commands::config::path()?,
                ConfigAction::Init => commands::config::init()?,
                ConfigAction::Edit => commands::config::edit()?,
            }
        }
        Commands::Completions { shell } => {
            let mut cmd = Cli::command();
            clap_complete::generate(shell, &mut cmd, "fs", &mut std::io::stdout());
        }
        Commands::Index { path, fresh, exclude } => {
            commands::index::run(path, fresh, exclude)?;
        }
        Commands::Search { query, min_size, category } => {
            commands::search::run(query, min_size, category)?;
        }
        #[cfg(feature = "finder")]
        Commands::Find { pattern, path, file_type, extension, max_depth, hidden } => {
            commands::find::run(pattern, path, file_type, extension, max_depth, hidden, cli.json)?;
        }
        #[cfg(feature = "grep")]
        Commands::Grep { pattern, path, file_type, ignore_case, after, before } => {
            commands::grep::run(pattern, path, file_type, ignore_case, after, before, cli.json)?;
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
            commands::ls::run(path, long, all, tree, level, sort.into(), git, cli.json)?;
        }
        #[cfg(feature = "preview")]
        Commands::Cat { files, line_range } => {
            commands::cat::run(files, line_range)?;
        }
        #[cfg(feature = "usage")]
        Commands::Usage { path, depth } => {
            let depth = depth.unwrap_or(config.usage.default_depth);
            commands::usage::run(path, depth)?;
        }
        #[cfg(feature = "cleanup")]
        Commands::Clean { path } => {
            commands::clean::run(path)?;
        }
        #[cfg(feature = "cleanup")]
        Commands::Dupes { path } => {
            commands::dupes::run(path)?;
        }
        #[cfg(feature = "cleanup")]
        Commands::Mv { src, dst } => {
            commands::mv::run(src, dst)?;
        }
        #[cfg(feature = "cleanup")]
        Commands::Cp { src, dst } => {
            commands::cp::run(src, dst)?;
        }
        #[cfg(feature = "cleanup")]
        Commands::Rm { paths, permanent } => {
            commands::rm::run(paths, permanent)?;
        }
        #[cfg(feature = "cleanup")]
        Commands::Mkdir { path } => {
            commands::mkdir::run(path)?;
        }
        #[cfg(feature = "disks")]
        Commands::Disks => {
            commands::disks::run(cli.json)?;
        }
        #[cfg(feature = "system")]
        Commands::Top => {
            commands::top::run(cli.json)?;
        }
        #[cfg(feature = "procs")]
        Commands::Ps { sort, tree } => {
            commands::ps::run(sort.into(), tree, cli.json)?;
        }
        #[cfg(feature = "codestats")]
        Commands::Stats { path } => {
            commands::stats::run(path, cli.json)?;
        }
        #[cfg(feature = "tui")]
        Commands::Tui => {
            fs_tui::run()?;
        }
        #[cfg(feature = "serve")]
        Commands::Serve { port, open } => {
            let port = port.unwrap_or(config.server.port);
            let rt = tokio::runtime::Runtime::new()?;
            rt.block_on(async {
                if open {
                    let url = format!("http://localhost:{port}");
                    tokio::spawn(async move {
                        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
                        let _ = open::that(&url);
                    });
                }
                fs_server::run(port).await
            })?;
        }
        #[cfg(feature = "daemon")]
        Commands::Daemon { action } => {
            match action {
                DaemonAction::Start => commands::daemon::start()?,
                DaemonAction::Stop => commands::daemon::stop()?,
                DaemonAction::Status => commands::daemon::status()?,
            }
        }
    }

    Ok(())
}
