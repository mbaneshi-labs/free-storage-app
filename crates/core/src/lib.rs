//! fs-core: Shared foundation for the fs tool suite.
//!
//! Contains models, configuration, database access, output formatting,
//! theming, and common error types used across all feature crates.

pub mod analyzer;
pub mod config;
pub mod db;
pub mod error;
pub mod format;
pub mod indexer;
pub mod models;
pub mod output;
pub mod scanner;
pub mod searcher;
pub mod theme;

pub use models::*;
