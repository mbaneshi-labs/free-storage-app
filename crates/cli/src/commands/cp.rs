use color_eyre::eyre::Result;
use std::path::PathBuf;

pub fn run(src: String, dst: String) -> Result<()> {
    let src = PathBuf::from(&src);
    let dst = PathBuf::from(&dst);

    let record = fs_cleanup::actions::copy_path(&src, &dst)
        .map_err(|e| color_eyre::eyre::eyre!("{e}"))?;

    println!(
        "Copied {} -> {} ({})",
        record.paths[0].display(),
        record.paths[1].display(),
        fs_cleanup::format_size(record.bytes_affected),
    );
    Ok(())
}
