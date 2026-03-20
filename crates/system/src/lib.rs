//! System monitoring: CPU, memory, disk, network (btop replacement).
//!
//! Uses `sysinfo` to gather a point-in-time system snapshot.

pub mod cpu;
pub mod history;
pub mod memory;
pub mod network;

use serde::Serialize;
use sysinfo::{Networks, System};
use thiserror::Error;

pub use cpu::CpuInfo;
pub use memory::MemoryInfo;
pub use network::NetworkInfo;

/// Errors that can occur during system monitoring.
#[derive(Debug, Error)]
pub enum SystemError {
    /// Failed to refresh system information.
    #[error("failed to refresh system info: {0}")]
    Refresh(String),
}

/// A process entry for the "top processes" list.
#[derive(Debug, Clone, Serialize)]
pub struct ProcessEntry {
    /// Process ID.
    pub pid: u32,
    /// Process name.
    pub name: String,
    /// CPU usage percentage.
    pub cpu_usage: f32,
    /// Memory usage in bytes.
    pub memory: u64,
}

/// Load average values (1, 5, 15 minutes).
#[derive(Debug, Clone, Serialize)]
pub struct LoadAverage {
    /// 1-minute load average.
    pub one: f64,
    /// 5-minute load average.
    pub five: f64,
    /// 15-minute load average.
    pub fifteen: f64,
}

/// A complete point-in-time system snapshot.
#[derive(Debug, Clone, Serialize)]
pub struct SystemSnapshot {
    /// Hostname of the machine.
    pub hostname: String,
    /// Operating system name and version.
    pub os: String,
    /// Kernel version.
    pub kernel: String,
    /// System uptime in seconds.
    pub uptime: u64,
    /// CPU information.
    pub cpu: CpuInfo,
    /// Memory information.
    pub memory: MemoryInfo,
    /// Network information.
    pub network: NetworkInfo,
    /// Load averages.
    pub load_average: LoadAverage,
    /// Top processes sorted by CPU usage (descending).
    pub top_processes: Vec<ProcessEntry>,
}

/// Take a one-shot system snapshot.
///
/// This refreshes CPU, memory, network, and process info and returns
/// an aggregate `SystemSnapshot`. A short sleep is used internally so
/// that CPU usage values are meaningful (sysinfo needs two refresh
/// cycles to compute deltas).
pub fn snapshot() -> Result<SystemSnapshot, SystemError> {
    let mut sys = System::new_all();

    // sysinfo needs a second refresh after a brief delay to compute CPU usage.
    std::thread::sleep(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL);
    sys.refresh_all();

    let hostname = System::host_name().unwrap_or_else(|| "unknown".into());
    let os = format!(
        "{} {}",
        System::name().unwrap_or_else(|| "unknown".into()),
        System::os_version().unwrap_or_else(|| "".into()),
    );
    let kernel = System::kernel_version().unwrap_or_else(|| "unknown".into());
    let uptime = System::uptime();

    let cpu_info = cpu::gather(&sys);
    let memory_info = memory::gather(&sys);

    let networks = Networks::new_with_refreshed_list();
    let network_info = network::gather(&networks);

    let load_avg = System::load_average();
    let load_average = LoadAverage {
        one: load_avg.one,
        five: load_avg.five,
        fifteen: load_avg.fifteen,
    };

    // Gather top processes by CPU usage.
    let mut processes: Vec<ProcessEntry> = sys
        .processes()
        .values()
        .map(|p| ProcessEntry {
            pid: p.pid().as_u32(),
            name: p.name().to_string_lossy().into_owned(),
            cpu_usage: p.cpu_usage(),
            memory: p.memory(),
        })
        .collect();

    processes.sort_by(|a, b| b.cpu_usage.partial_cmp(&a.cpu_usage).unwrap_or(std::cmp::Ordering::Equal));
    processes.truncate(10);

    Ok(SystemSnapshot {
        hostname,
        os,
        kernel,
        uptime,
        cpu: cpu_info,
        memory: memory_info,
        network: network_info,
        load_average,
        top_processes: processes,
    })
}

/// Format bytes into a human-readable string.
pub fn format_bytes(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = 1024 * KB;
    const GB: u64 = 1024 * MB;
    const TB: u64 = 1024 * GB;

    if bytes >= TB {
        format!("{:.1} TiB", bytes as f64 / TB as f64)
    } else if bytes >= GB {
        format!("{:.1} GiB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.1} MiB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.1} KiB", bytes as f64 / KB as f64)
    } else {
        format!("{} B", bytes)
    }
}

/// Render a simple bar chart for a percentage value.
pub fn bar(percent: f64, width: usize) -> String {
    let filled = ((percent / 100.0) * width as f64).round() as usize;
    let filled = filled.min(width);
    let empty = width - filled;
    format!("[{}{}] {:.1}%", "#".repeat(filled), "-".repeat(empty), percent)
}

/// Format seconds into a human-readable uptime string.
pub fn format_uptime(seconds: u64) -> String {
    let days = seconds / 86400;
    let hours = (seconds % 86400) / 3600;
    let mins = (seconds % 3600) / 60;
    if days > 0 {
        format!("{}d {}h {}m", days, hours, mins)
    } else if hours > 0 {
        format!("{}h {}m", hours, mins)
    } else {
        format!("{}m", mins)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_snapshot_basic() {
        let snap = snapshot().expect("snapshot should succeed");
        assert!(snap.cpu.core_count > 0, "should detect at least 1 CPU core");
        assert!(snap.memory.total > 0, "total memory should be > 0");
        assert!(!snap.hostname.is_empty(), "hostname should not be empty");
        assert!(snap.uptime > 0, "uptime should be > 0");
    }

    #[test]
    fn test_format_bytes() {
        assert_eq!(format_bytes(0), "0 B");
        assert_eq!(format_bytes(1023), "1023 B");
        assert_eq!(format_bytes(1024), "1.0 KiB");
        assert_eq!(format_bytes(1024 * 1024), "1.0 MiB");
        assert_eq!(format_bytes(1024 * 1024 * 1024), "1.0 GiB");
    }

    #[test]
    fn test_bar() {
        let b = bar(50.0, 20);
        assert!(b.contains("##########----------"));
        assert!(b.contains("50.0%"));
    }

    #[test]
    fn test_format_uptime() {
        assert_eq!(format_uptime(90061), "1d 1h 1m");
        assert_eq!(format_uptime(3660), "1h 1m");
        assert_eq!(format_uptime(120), "2m");
    }
}
