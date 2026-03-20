//! Process information collection and formatting.

use serde::Serialize;
use sysinfo::{Process, System, Uid};

/// Information about a single running process.
#[derive(Debug, Clone, Serialize)]
pub struct ProcessInfo {
    /// Process ID.
    pub pid: u32,
    /// Parent process ID (0 if unknown).
    pub ppid: u32,
    /// Process name.
    pub name: String,
    /// Full command line.
    pub command: String,
    /// CPU usage as a percentage (across all cores).
    pub cpu_percent: f32,
    /// Resident memory in bytes.
    pub memory_bytes: u64,
    /// Process status string.
    pub status: String,
    /// User who owns the process.
    pub user: String,
    /// Start time as a UNIX timestamp.
    pub start_time: u64,
}

/// Collect process information from a refreshed `System` snapshot.
pub fn collect(sys: &System) -> Vec<ProcessInfo> {
    sys.processes()
        .values()
        .map(|p| from_sysinfo(p))
        .collect()
}

/// Convert a sysinfo `Process` into our `ProcessInfo`.
fn from_sysinfo(p: &Process) -> ProcessInfo {
    let cmd = p.cmd();
    let command = if cmd.is_empty() {
        p.name().to_string_lossy().into_owned()
    } else {
        cmd.iter()
            .map(|s| s.to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join(" ")
    };

    let user = p
        .user_id()
        .map(|uid| format_uid(uid))
        .unwrap_or_default();

    ProcessInfo {
        pid: p.pid().as_u32(),
        ppid: p.parent().map(|pp| pp.as_u32()).unwrap_or(0),
        name: p.name().to_string_lossy().into_owned(),
        command,
        cpu_percent: p.cpu_usage(),
        memory_bytes: p.memory(),
        status: format!("{:?}", p.status()),
        user,
        start_time: p.start_time(),
    }
}

/// Format a UID into a string representation.
fn format_uid(uid: &Uid) -> String {
    uid.to_string()
}
