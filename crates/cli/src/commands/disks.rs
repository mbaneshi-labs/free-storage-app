use color_eyre::eyre::Result;

pub fn run(json: bool) -> Result<()> {
    let mounts = fs_disks::mounts()?;
    if json {
        println!("{}", serde_json::to_string_pretty(&mounts)?);
    } else {
        print!("{}", fs_disks::display::format_table(&mounts));
    }
    Ok(())
}
