use color_eyre::eyre::Result;
use std::path::PathBuf;

pub fn run(path: String) -> Result<()> {
    let path = PathBuf::from(&path);

    fs_cleanup::actions::mkdir(&path)
        .map_err(|e| color_eyre::eyre::eyre!("{e}"))?;

    println!("Created {}", path.display());
    Ok(())
}
