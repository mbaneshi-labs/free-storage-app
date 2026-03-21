use color_eyre::eyre::Result;
use std::path::PathBuf;

pub fn run(path: String, fresh: bool, exclude: Vec<String>) -> Result<()> {
    let config = fs_core::config::load();
    let conn = fs_core::db::open(&config.database.path)?;
    let root = PathBuf::from(path);

    if fresh {
        eprintln!("Clearing existing index...");
        fs_core::indexer::clear(&conn)?;
    }

    let mut all_excludes = config.scan.exclude.clone();
    all_excludes.extend(exclude);

    let pb = indicatif::ProgressBar::new_spinner();
    pb.set_style(indicatif::ProgressStyle::with_template(
        "{spinner:.cyan} {msg} [{elapsed_precise}]",
    )?);
    pb.set_message("Indexing...");
    pb.enable_steady_tick(std::time::Duration::from_millis(100));

    let scan_id = fs_core::indexer::run_scan(&conn, &root, &all_excludes, |progress| {
        pb.set_message(format!(
            "{} files ({}) — {}",
            progress.files_scanned,
            bytesize::ByteSize(progress.bytes_scanned),
            progress.current_dir.as_deref().unwrap_or(""),
        ));
    })?;

    pb.finish_with_message(format!("Index complete (id: {scan_id})"));
    Ok(())
}
