//! Column layout and formatting for file listings.

use chrono::{DateTime, Local, Utc};
use std::os::unix::fs::MetadataExt;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

/// Format Unix permission mode bits into a string like "drwxr-xr-x".
pub fn format_permissions(metadata: &std::fs::Metadata) -> String {
    let mode = metadata.permissions().mode();
    let file_type = if metadata.is_dir() {
        'd'
    } else if metadata.is_symlink() {
        'l'
    } else {
        '-'
    };

    let mut perms = String::with_capacity(10);
    perms.push(file_type);
    perms.push(if mode & 0o400 != 0 { 'r' } else { '-' });
    perms.push(if mode & 0o200 != 0 { 'w' } else { '-' });
    perms.push(if mode & 0o100 != 0 { 'x' } else { '-' });
    perms.push(if mode & 0o040 != 0 { 'r' } else { '-' });
    perms.push(if mode & 0o020 != 0 { 'w' } else { '-' });
    perms.push(if mode & 0o010 != 0 { 'x' } else { '-' });
    perms.push(if mode & 0o004 != 0 { 'r' } else { '-' });
    perms.push(if mode & 0o002 != 0 { 'w' } else { '-' });
    perms.push(if mode & 0o001 != 0 { 'x' } else { '-' });
    perms
}

/// Format a file size into a human-readable string.
pub fn format_size(bytes: u64) -> String {
    if bytes == 0 {
        return "   -".to_string();
    }
    const UNITS: &[&str] = &["B", "K", "M", "G", "T", "P"];
    let mut size = bytes as f64;
    let mut unit_idx = 0;
    while size >= 1024.0 && unit_idx < UNITS.len() - 1 {
        size /= 1024.0;
        unit_idx += 1;
    }
    if unit_idx == 0 {
        format!("{size:>4.0}{}", UNITS[unit_idx])
    } else {
        format!("{size:>4.1}{}", UNITS[unit_idx])
    }
}

/// Format a Unix timestamp into a relative or absolute date string.
pub fn format_date(timestamp: i64) -> String {
    let dt: DateTime<Utc> = DateTime::from_timestamp(timestamp, 0)
        .unwrap_or_else(|| Utc::now());
    let local: DateTime<Local> = dt.into();
    let now = Local::now();
    let duration = now.signed_duration_since(local);

    if duration.num_minutes() < 1 {
        "just now".to_string()
    } else if duration.num_minutes() < 60 {
        let m = duration.num_minutes();
        format!("{m} min ago")
    } else if duration.num_hours() < 24 {
        let h = duration.num_hours();
        format!("{h} hour{} ago", if h == 1 { "" } else { "s" })
    } else if duration.num_days() < 7 {
        let d = duration.num_days();
        format!("{d} day{} ago", if d == 1 { "" } else { "s" })
    } else {
        local.format("%b %e %Y").to_string()
    }
}

/// Get the owner name from a UID.
pub fn get_owner(metadata: &std::fs::Metadata) -> String {
    let uid = metadata.uid();
    uzers::get_user_by_uid(uid)
        .map(|u| u.name().to_string_lossy().into_owned())
        .unwrap_or_else(|| uid.to_string())
}

/// Get the group name from a GID.
pub fn get_group(metadata: &std::fs::Metadata) -> String {
    let gid = metadata.gid();
    uzers::get_group_by_gid(gid)
        .map(|g| g.name().to_string_lossy().into_owned())
        .unwrap_or_else(|| gid.to_string())
}

/// Check if a file is executable.
pub fn is_executable(path: &Path) -> bool {
    std::fs::metadata(path)
        .map(|m| m.permissions().mode() & 0o111 != 0)
        .unwrap_or(false)
}
