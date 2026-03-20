//! Memory and swap usage monitoring.

use serde::Serialize;
use sysinfo::System;

/// Memory usage statistics.
#[derive(Debug, Clone, Serialize)]
pub struct MemoryInfo {
    /// Total physical memory in bytes.
    pub total: u64,
    /// Used physical memory in bytes.
    pub used: u64,
    /// Available physical memory in bytes.
    pub available: u64,
    /// Usage percentage (0.0 - 100.0).
    pub usage_percent: f64,
    /// Total swap in bytes.
    pub swap_total: u64,
    /// Used swap in bytes.
    pub swap_used: u64,
}

/// Gather memory information from the system.
pub fn gather(sys: &System) -> MemoryInfo {
    let total = sys.total_memory();
    let used = sys.used_memory();
    let available = sys.available_memory();
    let swap_total = sys.total_swap();
    let swap_used = sys.used_swap();

    let usage_percent = if total > 0 {
        (used as f64 / total as f64) * 100.0
    } else {
        0.0
    };

    MemoryInfo {
        total,
        used,
        available,
        usage_percent,
        swap_total,
        swap_used,
    }
}
