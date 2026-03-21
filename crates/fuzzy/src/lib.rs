//! Fuzzy matching and interactive picker (fzf replacement).
//!
//! Uses nucleo-matcher for scoring.

pub mod matcher;
pub mod picker;

// Convenience re-exports
pub use matcher::score;
pub use picker::pick;
