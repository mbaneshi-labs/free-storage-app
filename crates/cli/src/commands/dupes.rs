use color_eyre::eyre::Result;
use std::path::PathBuf;

pub fn run(path: String) -> Result<()> {
    let target = PathBuf::from(&path);
    let opts = fs_cleanup::DupeOptions::default();

    let pb = indicatif::ProgressBar::new_spinner();
    pb.set_style(indicatif::ProgressStyle::with_template(
        "{spinner:.cyan} {msg} [{elapsed_precise}]",
    )?);
    pb.enable_steady_tick(std::time::Duration::from_millis(100));

    let groups = fs_cleanup::find_duplicates(&target, opts, |prog| {
        pb.set_message(format!(
            "[{}] {}/{}",
            prog.phase, prog.processed, prog.total,
        ));
    }).map_err(|e| color_eyre::eyre::eyre!("{e}"))?;

    pb.finish_and_clear();

    if groups.is_empty() {
        println!("No duplicate files found.");
    } else {
        let total_wasted: u64 = groups.iter().map(|g| g.wasted_bytes).sum();

        for (i, group) in groups.iter().enumerate() {
            println!(
                "Group {} — {} each, {} wasted ({} files)",
                i + 1,
                fs_cleanup::format_size(group.file_size),
                fs_cleanup::format_size(group.wasted_bytes),
                group.paths.len(),
            );
            for p in &group.paths {
                println!("  {}", p.display());
            }
            println!();
        }

        println!(
            "{} duplicate groups, {} total wasted",
            groups.len(),
            fs_cleanup::format_size(total_wasted),
        );
    }
    Ok(())
}
