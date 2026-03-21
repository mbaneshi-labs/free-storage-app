//! Process filtering and sorting criteria.

use crate::process::ProcessInfo;
use serde::{Deserialize, Serialize};

/// Filter options for narrowing process results.
#[derive(Debug, Clone, Default)]
pub struct ProcessFilter {
    /// Filter processes whose name contains this substring (case-insensitive).
    pub name: Option<String>,
    /// Filter by user name/uid.
    pub user: Option<String>,
    /// Only include processes using at least this much CPU %.
    pub min_cpu: Option<f32>,
    /// Only include processes using at least this many bytes of memory.
    pub min_memory: Option<u64>,
}

/// Sort field for process listing.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SortField {
    /// Sort by CPU usage (descending).
    #[default]
    Cpu,
    /// Sort by memory usage (descending).
    Mem,
    /// Sort by PID (ascending).
    Pid,
    /// Sort by name (ascending, case-insensitive).
    Name,
}

impl SortField {
    /// Parse a sort field from a CLI string.
    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "cpu" => Self::Cpu,
            "mem" | "memory" => Self::Mem,
            "pid" => Self::Pid,
            "name" => Self::Name,
            _ => Self::Cpu,
        }
    }
}

/// Apply the filter to a list of processes.
pub fn apply(procs: &[ProcessInfo], filter: &ProcessFilter) -> Vec<ProcessInfo> {
    procs
        .iter()
        .filter(|p| {
            if let Some(ref name) = filter.name {
                if !p.name.to_lowercase().contains(&name.to_lowercase()) {
                    return false;
                }
            }
            if let Some(ref user) = filter.user {
                if !p.user.contains(user) {
                    return false;
                }
            }
            if let Some(min_cpu) = filter.min_cpu {
                if p.cpu_percent < min_cpu {
                    return false;
                }
            }
            if let Some(min_mem) = filter.min_memory {
                if p.memory_bytes < min_mem {
                    return false;
                }
            }
            true
        })
        .cloned()
        .collect()
}

/// Sort a list of processes by the given field.
pub fn sort(procs: &mut [ProcessInfo], field: SortField) {
    match field {
        SortField::Cpu => procs.sort_by(|a, b| b.cpu_percent.partial_cmp(&a.cpu_percent).unwrap_or(std::cmp::Ordering::Equal)),
        SortField::Mem => procs.sort_by(|a, b| b.memory_bytes.cmp(&a.memory_bytes)),
        SortField::Pid => procs.sort_by(|a, b| a.pid.cmp(&b.pid)),
        SortField::Name => procs.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase())),
    }
}
