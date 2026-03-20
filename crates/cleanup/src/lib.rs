//! Cleanup recommendations and duplicate detection.
//!
//! Three-phase hashing: size -> xxh3 -> blake3.

pub mod actions;
pub mod dedup;
pub mod recommendations;
