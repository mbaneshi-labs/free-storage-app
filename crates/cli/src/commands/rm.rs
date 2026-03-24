use color_eyre::eyre::Result;
use std::path::PathBuf;

pub fn run(paths: Vec<String>, permanent: bool) -> Result<()> {
    let paths: Vec<PathBuf> = paths.into_iter().map(PathBuf::from).collect();

    let record = if permanent {
        fs_cleanup::actions::delete_permanent(&paths)
    } else {
        fs_cleanup::actions::trash_paths(&paths)
    }
    .map_err(|e| color_eyre::eyre::eyre!("{e}"))?;

    let verb = if permanent { "Deleted" } else { "Trashed" };
    println!(
        "{} {} item(s), {} freed",
        verb,
        record.paths.len(),
        fs_cleanup::format_size(record.bytes_affected),
    );
    Ok(())
}
