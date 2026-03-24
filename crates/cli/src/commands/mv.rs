use color_eyre::eyre::Result;
use std::path::PathBuf;

pub fn run(src: String, dst: String) -> Result<()> {
    let src = PathBuf::from(&src);
    let dst = PathBuf::from(&dst);

    let record = fs_cleanup::actions::move_path(&src, &dst)
        .map_err(|e| color_eyre::eyre::eyre!("{e}"))?;

    println!(
        "Moved {} -> {}",
        record.paths[0].display(),
        record.paths[1].display(),
    );
    Ok(())
}
