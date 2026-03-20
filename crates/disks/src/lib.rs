//! Disk and mount point overview (duf replacement).
//!
//! Uses `sysinfo::Disks` to enumerate all mounted filesystems and returns
//! structured [`MountInfo`] data for each one.

pub mod display;

use serde::{Deserialize, Serialize};
use sysinfo::Disks;

/// Errors that can occur when querying disk/mount information.
#[derive(Debug, thiserror::Error)]
pub enum DisksError {
    /// Failed to query system disk information.
    #[error("failed to query disk information: {0}")]
    Query(String),
}

/// Information about a single mounted filesystem.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MountInfo {
    /// Disk/device name (e.g. "/dev/disk1s1").
    pub name: String,
    /// Mount point path (e.g. "/").
    pub mount_point: String,
    /// Filesystem type (e.g. "apfs", "ext4").
    pub fs_type: String,
    /// Total capacity in bytes.
    pub total_bytes: u64,
    /// Used space in bytes.
    pub used_bytes: u64,
    /// Available space in bytes.
    pub available_bytes: u64,
    /// Usage percentage (0.0 – 100.0).
    pub use_percent: f64,
    /// Whether the disk is removable.
    pub is_removable: bool,
}

/// Enumerate all mounted filesystems and return their information.
///
/// # Errors
///
/// Returns [`DisksError`] if the system disk query fails.
///
/// # Example
///
/// ```no_run
/// let mounts = fs_disks::mounts().unwrap();
/// for m in &mounts {
///     println!("{}: {} / {}", m.mount_point, m.used_bytes, m.total_bytes);
/// }
/// ```
pub fn mounts() -> Result<Vec<MountInfo>, DisksError> {
    tracing::debug!("querying mounted filesystems");
    let disks = Disks::new_with_refreshed_list();

    let mut result: Vec<MountInfo> = disks
        .iter()
        .map(|d| {
            let total = d.total_space();
            let available = d.available_space();
            let used = total.saturating_sub(available);
            let use_pct = if total > 0 {
                (used as f64 / total as f64) * 100.0
            } else {
                0.0
            };

            MountInfo {
                name: d.name().to_string_lossy().into_owned(),
                mount_point: d.mount_point().to_string_lossy().into_owned(),
                fs_type: d.file_system().to_string_lossy().into_owned(),
                total_bytes: total,
                used_bytes: used,
                available_bytes: available,
                use_percent: (use_pct * 10.0).round() / 10.0,
                is_removable: d.is_removable(),
            }
        })
        .collect();

    // Sort: non-removable first, then by mount point
    result.sort_by(|a, b| {
        a.is_removable
            .cmp(&b.is_removable)
            .then_with(|| a.mount_point.cmp(&b.mount_point))
    });

    tracing::info!("found {} mounted filesystems", result.len());
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mounts_returns_at_least_one_with_positive_total() {
        let mounts = mounts().expect("mounts() should succeed");
        assert!(!mounts.is_empty(), "should find at least one mount");
        let has_positive = mounts.iter().any(|m| m.total_bytes > 0);
        assert!(has_positive, "at least one mount should have total_bytes > 0");
    }

    #[test]
    fn test_mount_info_fields_consistent() {
        let mounts = mounts().expect("mounts() should succeed");
        for m in &mounts {
            // used + available should equal total
            assert_eq!(
                m.used_bytes + m.available_bytes,
                m.total_bytes,
                "used + available should equal total for {}",
                m.mount_point
            );
            // percent should be in range
            assert!(
                (0.0..=100.0).contains(&m.use_percent),
                "use_percent should be 0-100 for {}",
                m.mount_point
            );
        }
    }
}
