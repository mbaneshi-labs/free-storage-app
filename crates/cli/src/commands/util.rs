/// Format a number with thousand separators.
#[allow(dead_code)]
pub fn format_count(n: u64) -> String {
    let s = n.to_string();
    let mut result = String::new();
    for (i, c) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            result.push(',');
        }
        result.push(c);
    }
    result.chars().rev().collect()
}

/// Parse a human-readable size string into bytes.
pub fn parse_size(s: &str) -> Option<u64> {
    let s = s.trim().to_uppercase();
    let (num_str, mult) = if s.ends_with("GB") {
        (&s[..s.len() - 2], 1_000_000_000u64)
    } else if s.ends_with("MB") {
        (&s[..s.len() - 2], 1_000_000u64)
    } else if s.ends_with("KB") {
        (&s[..s.len() - 2], 1_000u64)
    } else if s.ends_with('B') {
        (&s[..s.len() - 1], 1u64)
    } else {
        (s.as_str(), 1u64)
    };
    num_str.trim().parse::<f64>().ok().map(|n| (n * mult as f64) as u64)
}

pub fn parse_category(s: &str) -> fs_core::FileCategory {
    match s.to_lowercase().as_str() {
        "document" | "doc" | "docs" => fs_core::FileCategory::Document,
        "image" | "img" | "images" => fs_core::FileCategory::Image,
        "video" | "vid" | "videos" => fs_core::FileCategory::Video,
        "audio" | "music" => fs_core::FileCategory::Audio,
        "code" | "src" => fs_core::FileCategory::Code,
        "archive" | "zip" => fs_core::FileCategory::Archive,
        "cache" | "temp" | "tmp" => fs_core::FileCategory::Cache,
        _ => fs_core::FileCategory::Other,
    }
}
