use color_eyre::eyre::Result;
use std::path::PathBuf;

pub fn run(path: String) -> Result<()> {
    let target = PathBuf::from(&path);
    let recommendations = fs_cleanup::recommend(&target)
        .map_err(|e| color_eyre::eyre::eyre!("{e}"))?;

    if recommendations.is_empty() {
        println!("No cleanup recommendations found.");
    } else {
        let total_savings: u64 = recommendations.iter().map(|r| r.size).sum();

        let large: Vec<_> = recommendations.iter()
            .filter(|r| r.kind == fs_cleanup::RecommendationKind::LargeFile)
            .collect();
        let old: Vec<_> = recommendations.iter()
            .filter(|r| r.kind == fs_cleanup::RecommendationKind::OldFile)
            .collect();
        let cache: Vec<_> = recommendations.iter()
            .filter(|r| r.kind == fs_cleanup::RecommendationKind::CacheDir)
            .collect();

        if !cache.is_empty() {
            println!("Cache/build directories:");
            for r in &cache {
                println!("  {:>10}  {}", fs_cleanup::format_size(r.size), r.path.display());
            }
            println!();
        }

        if !large.is_empty() {
            println!("Large files (>100 MB):");
            for r in large.iter().take(20) {
                println!("  {:>10}  {}", fs_cleanup::format_size(r.size), r.path.display());
            }
            if large.len() > 20 {
                println!("  ... and {} more", large.len() - 20);
            }
            println!();
        }

        if !old.is_empty() {
            println!("Old files (not modified in 1+ year):");
            for r in old.iter().take(20) {
                println!("  {:>10}  {}", fs_cleanup::format_size(r.size), r.path.display());
            }
            if old.len() > 20 {
                println!("  ... and {} more", old.len() - 20);
            }
            println!();
        }

        println!("Total potential savings: {}", fs_cleanup::format_size(total_savings));
    }
    Ok(())
}
