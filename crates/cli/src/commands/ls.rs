use color_eyre::eyre::Result;
use std::path::PathBuf;

pub fn run(
    path: String,
    long: bool,
    all: bool,
    tree: bool,
    level: usize,
    sort: fs_listing::SortField,
    git: bool,
    json: bool,
) -> Result<()> {
    let target = PathBuf::from(&path);
    let opts = fs_listing::ListOptions {
        long,
        all,
        tree,
        level,
        sort,
        git,
    };
    let entries = fs_listing::list(&target, &opts)
        .map_err(|e| color_eyre::eyre::eyre!("{e}"))?;

    if json {
        let json_entries: Vec<serde_json::Value> = entries
            .iter()
            .map(|e| {
                serde_json::json!({
                    "name": e.name,
                    "path": e.path,
                    "size": e.size,
                    "modified": e.modified,
                    "is_dir": e.is_dir,
                    "is_symlink": e.is_symlink,
                    "permissions": e.permissions,
                    "owner": e.owner,
                    "group": e.group,
                    "git_status": e.git_status.map(|s| s.as_char().to_string()),
                })
            })
            .collect();
        println!("{}", serde_json::to_string_pretty(&json_entries)?);
    } else {
        let lines = fs_listing::format_entries(&entries, &opts);
        for line in &lines {
            println!("{line}");
        }
    }
    Ok(())
}
