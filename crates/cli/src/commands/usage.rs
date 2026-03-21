use color_eyre::eyre::Result;
use std::path::PathBuf;

pub fn run(path: String, depth: usize) -> Result<()> {
    let target = PathBuf::from(&path);
    let opts = fs_usage::UsageOptions {
        max_depth: depth,
        include_hidden: false,
    };
    let tree = fs_usage::analyze(&target, opts)?;
    let output = fs_usage::display::format_tree(&tree);
    println!("{output}");
    Ok(())
}
