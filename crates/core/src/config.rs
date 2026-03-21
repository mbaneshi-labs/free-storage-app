//! Application configuration.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Top-level configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    #[serde(default = "default_scan")]
    pub scan: ScanConfig,
    #[serde(default)]
    pub database: DatabaseConfig,
    #[serde(default)]
    pub server: ServerConfig,
    #[serde(default)]
    pub watcher: WatcherConfig,
    #[serde(default)]
    pub tui: TuiConfig,
    #[serde(default)]
    pub usage: UsageConfig,
    #[serde(default)]
    pub daemon: DaemonConfig,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            scan: default_scan(),
            database: DatabaseConfig::default(),
            server: ServerConfig::default(),
            watcher: WatcherConfig::default(),
            tui: TuiConfig::default(),
            usage: UsageConfig::default(),
            daemon: DaemonConfig::default(),
        }
    }
}

fn default_scan() -> ScanConfig {
    ScanConfig {
        roots: vec![dirs::home_dir().unwrap_or_else(|| PathBuf::from("~"))],
        exclude: vec![
            ".git".into(),
            "node_modules".into(),
            "target".into(),
            ".Trash".into(),
            "Library/Caches".into(),
            ".build".into(),
            "DerivedData".into(),
            ".cargo/registry".into(),
            "Pods".into(),
        ],
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanConfig {
    pub roots: Vec<PathBuf>,
    pub exclude: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseConfig {
    #[serde(default = "crate::db::default_db_path")]
    pub path: PathBuf,
}

impl Default for DatabaseConfig {
    fn default() -> Self {
        Self {
            path: crate::db::default_db_path(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    #[serde(default = "default_host")]
    pub host: String,
    #[serde(default = "default_port")]
    pub port: u16,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            host: default_host(),
            port: default_port(),
        }
    }
}

fn default_host() -> String {
    "127.0.0.1".into()
}

fn default_port() -> u16 {
    3141
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WatcherConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default = "default_debounce")]
    pub debounce_ms: u64,
}

impl Default for WatcherConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            debounce_ms: 500,
        }
    }
}

fn default_true() -> bool {
    true
}

fn default_debounce() -> u64 {
    500
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TuiConfig {
    #[serde(default = "default_tick_rate")]
    pub tick_rate_ms: u64,
}

impl Default for TuiConfig {
    fn default() -> Self {
        Self {
            tick_rate_ms: default_tick_rate(),
        }
    }
}

fn default_tick_rate() -> u64 {
    250
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageConfig {
    #[serde(default = "default_depth")]
    pub default_depth: usize,
}

impl Default for UsageConfig {
    fn default() -> Self {
        Self {
            default_depth: default_depth(),
        }
    }
}

fn default_depth() -> usize {
    3
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DaemonConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default = "default_watch_debounce")]
    pub watch_debounce_ms: u64,
    #[serde(default = "default_reconcile_interval")]
    pub reconcile_interval_hours: u64,
}

impl Default for DaemonConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            watch_debounce_ms: default_watch_debounce(),
            reconcile_interval_hours: default_reconcile_interval(),
        }
    }
}

fn default_watch_debounce() -> u64 {
    500
}

fn default_reconcile_interval() -> u64 {
    1
}

/// Return the canonical config file path: `~/.config/fs/config.toml`.
pub fn config_path() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("fs")
        .join("config.toml")
}

/// Load configuration from the default config file path.
pub fn load() -> Config {
    load_from(&config_path())
}

/// Load configuration from a specific path.
pub fn load_from(path: &Path) -> Config {
    if path.exists() {
        let contents = std::fs::read_to_string(path).unwrap_or_default();
        toml::from_str(&contents).unwrap_or_default()
    } else {
        Config::default()
    }
}

/// Save a configuration to the given path as TOML.
pub fn save(config: &Config, path: &Path) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let content = toml::to_string_pretty(config)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
    std::fs::write(path, content)
}

/// The default config file contents with explanatory comments.
const DEFAULT_CONFIG_TOML: &str = r#"# fs configuration file
# Location: ~/.config/fs/config.toml

[scan]
# Root directories to scan when indexing.
roots = ["~"]
# Directory names to exclude from scanning.
exclude = [
    ".git",
    "node_modules",
    "target",
    ".Trash",
    "Library/Caches",
    ".build",
    "DerivedData",
]

[server]
# Port for the web dashboard (fs serve).
port = 3141
# Host address to bind to.
host = "127.0.0.1"

[tui]
# Terminal UI refresh interval in milliseconds.
tick_rate_ms = 250

[usage]
# Default depth for `fs usage` when -d is not specified.
default_depth = 3

[daemon]
# Whether the background daemon is enabled.
enabled = false
# Debounce interval for file-system watch events (ms).
watch_debounce_ms = 500
# How often to run a full reconciliation scan (hours).
reconcile_interval_hours = 1
"#;

/// Create a well-commented default config file if none exists.
/// Returns `Ok(true)` if the file was created, `Ok(false)` if it already existed.
pub fn create_default_config() -> std::io::Result<bool> {
    let path = config_path();
    if path.exists() {
        return Ok(false);
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&path, DEFAULT_CONFIG_TOML)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_has_sensible_values() {
        let config = Config::default();

        // scan
        assert!(!config.scan.roots.is_empty(), "should have at least one scan root");
        assert!(
            config.scan.exclude.contains(&".git".to_string()),
            "should exclude .git by default"
        );
        assert!(
            config.scan.exclude.contains(&"node_modules".to_string()),
            "should exclude node_modules by default"
        );

        // server
        assert_eq!(config.server.port, 3141);
        assert_eq!(config.server.host, "127.0.0.1");

        // tui
        assert_eq!(config.tui.tick_rate_ms, 250);

        // usage
        assert_eq!(config.usage.default_depth, 3);

        // daemon
        assert!(!config.daemon.enabled, "daemon should be disabled by default");
        assert_eq!(config.daemon.watch_debounce_ms, 500);
        assert_eq!(config.daemon.reconcile_interval_hours, 1);
    }

    #[test]
    fn round_trip_save_and_load() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");

        let original = Config::default();
        save(&original, &path).unwrap();

        let loaded = load_from(&path);
        assert_eq!(loaded.server.port, original.server.port);
        assert_eq!(loaded.server.host, original.server.host);
        assert_eq!(loaded.tui.tick_rate_ms, original.tui.tick_rate_ms);
        assert_eq!(loaded.usage.default_depth, original.usage.default_depth);
        assert_eq!(loaded.daemon.enabled, original.daemon.enabled);
        assert_eq!(loaded.scan.exclude.len(), original.scan.exclude.len());
    }

    #[test]
    fn load_missing_file_returns_defaults() {
        let config = load_from(Path::new("/nonexistent/path/config.toml"));
        assert_eq!(config.server.port, 3141);
        assert_eq!(config.usage.default_depth, 3);
    }

    #[test]
    fn config_path_ends_with_expected_segments() {
        let p = config_path();
        assert!(p.ends_with("fs/config.toml"), "path should end with fs/config.toml, got: {p:?}");
    }

    #[test]
    fn default_config_toml_parses() {
        let config: Config = toml::from_str(DEFAULT_CONFIG_TOML).unwrap();
        assert_eq!(config.server.port, 3141);
        assert_eq!(config.usage.default_depth, 3);
    }
}
