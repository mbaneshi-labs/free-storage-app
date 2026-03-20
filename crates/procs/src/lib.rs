//! Process viewer (procs replacement).
//!
//! Sortable, filterable process listing.

pub mod filter;
pub mod process;
pub mod tree;

use filter::{ProcessFilter, SortField};
use process::ProcessInfo;
use sysinfo::System;

/// Errors that can occur during process listing.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// Failed to refresh system information.
    #[error("failed to refresh system info: {0}")]
    SystemRefresh(String),
}

/// Options for the process listing.
#[derive(Debug, Clone, Default)]
pub struct ListOptions {
    /// Filter criteria.
    pub filter: ProcessFilter,
    /// Sort field.
    pub sort: SortField,
    /// Whether to return as a tree.
    pub tree: bool,
}

/// List all running processes, filtered and sorted according to options.
///
/// This is the main public API for the `fs-procs` crate.
///
/// # Example
/// ```no_run
/// let procs = fs_procs::list(&fs_procs::ListOptions::default()).unwrap();
/// for p in &procs {
///     println!("{} {} {:.1}%", p.pid, p.name, p.cpu_percent);
/// }
/// ```
pub fn list(opts: &ListOptions) -> Result<Vec<ProcessInfo>, Error> {
    let mut sys = System::new();
    // Refresh CPU first, wait, then refresh again for accurate CPU readings
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    std::thread::sleep(std::time::Duration::from_millis(200));
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);

    let all = process::collect(&sys);
    tracing::debug!("collected {} processes", all.len());

    let mut filtered = filter::apply(&all, &opts.filter);
    filter::sort(&mut filtered, opts.sort);

    Ok(filtered)
}

/// Build a process tree from the given list of processes.
///
/// Returns tree nodes with parent-child relationships intact.
pub fn build_tree(procs: &[ProcessInfo]) -> Vec<tree::TreeNode> {
    tree::build(procs)
}

/// Format bytes into a human-readable string.
pub fn format_memory(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = 1024 * KB;
    const GB: u64 = 1024 * MB;

    if bytes >= GB {
        format!("{:.1}G", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.1}M", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.0}K", bytes as f64 / KB as f64)
    } else {
        format!("{bytes}B")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn current_process_appears_in_list() {
        let procs = list(&ListOptions::default()).unwrap();
        assert!(!procs.is_empty(), "process list should not be empty");

        let my_pid = std::process::id();
        let found = procs.iter().any(|p| p.pid == my_pid);
        assert!(
            found,
            "current process (pid={my_pid}) should appear in the list"
        );
    }

    #[test]
    fn filter_by_name() {
        let procs = list(&ListOptions::default()).unwrap();
        let filter = ProcessFilter {
            name: Some("NO_SUCH_PROCESS_NAME_12345".to_string()),
            ..Default::default()
        };
        let filtered = filter::apply(&procs, &filter);
        assert!(filtered.is_empty(), "no process should match a bogus name");
    }

    #[test]
    fn sort_by_pid() {
        let opts = ListOptions {
            sort: SortField::Pid,
            ..Default::default()
        };
        let procs = list(&opts).unwrap();
        if procs.len() > 1 {
            for w in procs.windows(2) {
                assert!(w[0].pid <= w[1].pid, "processes should be sorted by PID");
            }
        }
    }

    #[test]
    fn tree_builds_without_panic() {
        let procs = list(&ListOptions::default()).unwrap();
        let roots = build_tree(&procs);
        // There should be at least one root (init/launchd/etc)
        assert!(!roots.is_empty(), "tree should have at least one root");
    }

    #[test]
    fn format_memory_works() {
        assert_eq!(format_memory(500), "500B");
        assert_eq!(format_memory(1024), "1K");
        assert_eq!(format_memory(1024 * 1024), "1.0M");
        assert_eq!(format_memory(2 * 1024 * 1024 * 1024), "2.0G");
    }
}
