use color_eyre::eyre::Result;
use std::path::PathBuf;

pub fn run(path: String, json: bool) -> Result<()> {
    let root = PathBuf::from(&path);
    let report = fs_codestats::count(&root)
        .map_err(|e| color_eyre::eyre::eyre!("{e}"))?;
    if json {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        print!("{}", fs_codestats::display::TableDisplay(&report));
    }
    Ok(())
}
