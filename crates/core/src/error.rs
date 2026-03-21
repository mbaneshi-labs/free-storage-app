//! Common error types shared across all crates.

use std::fmt;

/// Unified error type for cross-crate operations in the `fs` tool suite.
///
/// Feature crates define their own specific error enums (e.g., `FinderError`,
/// `UsageError`). This enum wraps those for contexts where errors from multiple
/// crates must be handled uniformly (CLI, server, TUI).
#[derive(Debug)]
pub enum FsError {
    /// An I/O error from the standard library.
    Io(std::io::Error),
    /// A database error from the core SQLite layer.
    Database(String),
    /// An error from a feature crate, stored as a formatted string.
    Feature(String),
    /// A configuration or path error.
    Config(String),
}

impl fmt::Display for FsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FsError::Io(e) => write!(f, "I/O error: {e}"),
            FsError::Database(msg) => write!(f, "database error: {msg}"),
            FsError::Feature(msg) => write!(f, "{msg}"),
            FsError::Config(msg) => write!(f, "config error: {msg}"),
        }
    }
}

impl std::error::Error for FsError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            FsError::Io(e) => Some(e),
            _ => None,
        }
    }
}

impl From<std::io::Error> for FsError {
    fn from(err: std::io::Error) -> Self {
        FsError::Io(err)
    }
}

/// A convenience `Result` alias using [`FsError`].
pub type Result<T> = std::result::Result<T, FsError>;
