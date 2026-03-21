//! Human-readable byte formatting.
//!
//! Provides a single canonical implementation of byte-size formatting
//! for use across all `fs` crates, replacing the 7+ independent
//! implementations that existed previously.

/// Format a byte count as a human-readable string.
///
/// Uses binary units (KiB, MiB, GiB, TiB) with 1 decimal place for consistency.
///
/// # Examples
///
/// ```
/// use fs_core::format::human_bytes;
///
/// assert_eq!(human_bytes(0), "0 B");
/// assert_eq!(human_bytes(1023), "1023 B");
/// assert_eq!(human_bytes(1024), "1.0 KiB");
/// assert_eq!(human_bytes(1_048_576), "1.0 MiB");
/// assert_eq!(human_bytes(1_073_741_824), "1.0 GiB");
/// assert_eq!(human_bytes(1_099_511_627_776), "1.0 TiB");
/// ```
pub fn human_bytes(bytes: u64) -> String {
    const KIB: u64 = 1024;
    const MIB: u64 = 1024 * KIB;
    const GIB: u64 = 1024 * MIB;
    const TIB: u64 = 1024 * GIB;

    if bytes >= TIB {
        format!("{:.1} TiB", bytes as f64 / TIB as f64)
    } else if bytes >= GIB {
        format!("{:.1} GiB", bytes as f64 / GIB as f64)
    } else if bytes >= MIB {
        format!("{:.1} MiB", bytes as f64 / MIB as f64)
    } else if bytes >= KIB {
        format!("{:.1} KiB", bytes as f64 / KIB as f64)
    } else {
        format!("{bytes} B")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_zero() {
        assert_eq!(human_bytes(0), "0 B");
    }

    #[test]
    fn test_bytes_below_kib() {
        assert_eq!(human_bytes(1), "1 B");
        assert_eq!(human_bytes(512), "512 B");
        assert_eq!(human_bytes(1023), "1023 B");
    }

    #[test]
    fn test_kib_boundary() {
        assert_eq!(human_bytes(1024), "1.0 KiB");
        assert_eq!(human_bytes(1536), "1.5 KiB");
    }

    #[test]
    fn test_mib() {
        assert_eq!(human_bytes(1_048_576), "1.0 MiB");
        assert_eq!(human_bytes(10 * 1_048_576), "10.0 MiB");
    }

    #[test]
    fn test_gib() {
        assert_eq!(human_bytes(1_073_741_824), "1.0 GiB");
        assert_eq!(human_bytes(2 * 1_073_741_824), "2.0 GiB");
    }

    #[test]
    fn test_tib() {
        assert_eq!(human_bytes(1_099_511_627_776), "1.0 TiB");
        assert_eq!(human_bytes(5 * 1_099_511_627_776), "5.0 TiB");
    }
}
