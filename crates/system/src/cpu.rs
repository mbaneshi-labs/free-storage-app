//! CPU usage monitoring and per-core statistics.

use serde::Serialize;
use sysinfo::System;

/// Per-core CPU usage info.
#[derive(Debug, Clone, Serialize)]
pub struct CpuCoreInfo {
    /// Core name (e.g. "cpu0").
    pub name: String,
    /// Usage percentage (0.0 - 100.0).
    pub usage: f32,
    /// Frequency in MHz.
    pub frequency_mhz: u64,
}

/// Aggregate CPU information.
#[derive(Debug, Clone, Serialize)]
pub struct CpuInfo {
    /// Brand / model name of the CPU.
    pub brand: String,
    /// Number of physical cores.
    pub core_count: usize,
    /// Overall CPU usage percentage.
    pub total_usage: f32,
    /// Per-core usage.
    pub cores: Vec<CpuCoreInfo>,
}

/// Gather CPU information from the system.
pub fn gather(sys: &System) -> CpuInfo {
    let cpus = sys.cpus();

    let cores: Vec<CpuCoreInfo> = cpus
        .iter()
        .enumerate()
        .map(|(i, cpu)| CpuCoreInfo {
            name: format!("cpu{}", i),
            usage: cpu.cpu_usage(),
            frequency_mhz: cpu.frequency(),
        })
        .collect();

    let total_usage = if cores.is_empty() {
        0.0
    } else {
        cores.iter().map(|c| c.usage).sum::<f32>() / cores.len() as f32
    };

    let brand = cpus
        .first()
        .map(|c| c.brand().to_string())
        .unwrap_or_default();

    CpuInfo {
        brand,
        core_count: cores.len(),
        total_usage,
        cores,
    }
}
