//! Shared data types used across all modules.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// A single file or directory entry in the index.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileEntry {
    pub id: Option<i64>,
    pub path: PathBuf,
    pub name: String,
    pub extension: Option<String>,
    pub size: u64,
    pub modified_at: i64,
    pub created_at: Option<i64>,
    pub is_dir: bool,
    pub is_symlink: bool,
    pub depth: u32,
    pub parent_path: Option<String>,
    pub category: Option<FileCategory>,
}

/// File category based on extension.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FileCategory {
    Document,
    Image,
    Video,
    Audio,
    Code,
    Archive,
    Cache,
    Other,
}

impl FileCategory {
    /// Categorize a file based on its extension.
    pub fn from_extension(ext: &str) -> Self {
        match ext.to_lowercase().as_str() {
            // Documents
            "pdf" | "doc" | "docx" | "txt" | "rtf" | "odt" | "xls" | "xlsx" | "csv" | "ppt"
            | "pptx" | "md" | "tex" | "epub" => Self::Document,
            // Images
            "jpg" | "jpeg" | "png" | "gif" | "bmp" | "svg" | "webp" | "tiff" | "ico" | "raw"
            | "heic" | "heif" | "avif" => Self::Image,
            // Video
            "mp4" | "mkv" | "avi" | "mov" | "wmv" | "flv" | "webm" | "m4v" | "mpg" | "mpeg"
            | "3gp" => Self::Video,
            // Audio
            "mp3" | "wav" | "flac" | "aac" | "ogg" | "wma" | "m4a" | "opus" | "aiff" => {
                Self::Audio
            }
            // Code
            "rs" | "py" | "js" | "ts" | "jsx" | "tsx" | "go" | "java" | "c" | "cpp" | "h"
            | "hpp" | "rb" | "php" | "swift" | "kt" | "scala" | "zig" | "html" | "css"
            | "scss" | "json" | "yaml" | "yml" | "toml" | "xml" | "sql" | "sh" | "bash"
            | "zsh" | "svelte" | "vue" => Self::Code,
            // Archives
            "zip" | "tar" | "gz" | "bz2" | "xz" | "7z" | "rar" | "zst" | "lz4" | "iso"
            | "dmg" => Self::Archive,
            // Cache / temp
            "tmp" | "temp" | "cache" | "log" | "bak" | "swp" | "swo" => Self::Cache,
            // Other
            _ => Self::Other,
        }
    }

    /// Display name for this category.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Document => "document",
            Self::Image => "image",
            Self::Video => "video",
            Self::Audio => "audio",
            Self::Code => "code",
            Self::Archive => "archive",
            Self::Cache => "cache",
            Self::Other => "other",
        }
    }
}

impl std::fmt::Display for FileCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Progress update during a scan operation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanProgress {
    pub scan_id: i64,
    pub files_scanned: u64,
    pub bytes_scanned: u64,
    pub current_dir: Option<String>,
}

/// A search query with optional filters.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SearchQuery {
    pub query: String,
    pub category: Option<FileCategory>,
    pub extension: Option<String>,
    pub min_size: Option<u64>,
    pub max_size: Option<u64>,
    pub modified_after: Option<i64>,
    pub modified_before: Option<i64>,
    pub sort: Option<SortField>,
    pub order: Option<SortOrder>,
    pub offset: Option<u64>,
    pub limit: Option<u64>,
}

/// Sort field for queries.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SortField {
    Relevance,
    Size,
    Modified,
    Name,
}

/// Sort order.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SortOrder {
    Asc,
    Desc,
}

/// A search result with match context.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub entry: FileEntry,
    pub rank: Option<f64>,
}

/// A group of duplicate files.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DuplicateGroup {
    pub id: i64,
    pub blake3_hash: Vec<u8>,
    pub file_size: u64,
    pub file_count: u32,
    pub wasted_bytes: u64,
    pub members: Vec<FileEntry>,
}

/// Disk usage statistics.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiskStats {
    pub total_files: u64,
    pub total_dirs: u64,
    pub total_size: u64,
    pub categories: Vec<CategoryStats>,
    pub largest_files: Vec<FileEntry>,
    pub largest_dirs: Vec<DirStats>,
}

/// Stats for a single file category.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CategoryStats {
    pub category: FileCategory,
    pub total_size: u64,
    pub file_count: u64,
}

/// Stats for a directory.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DirStats {
    pub path: PathBuf,
    pub total_size: u64,
    pub file_count: u64,
}

/// Cleanup recommendations.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Recommendations {
    pub duplicates: DuplicateSummary,
    pub large_files: Vec<FileEntry>,
    pub old_files: Vec<FileEntry>,
    pub cache_dirs: Vec<DirStats>,
    pub total_recoverable: u64,
}

/// Summary of duplicate space.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DuplicateSummary {
    pub groups: u64,
    pub wasted_bytes: u64,
}

/// Treemap node for visualization.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TreemapNode {
    pub name: String,
    pub path: String,
    pub size: u64,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<TreemapNode>,
}
