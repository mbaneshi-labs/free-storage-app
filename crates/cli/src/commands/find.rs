use color_eyre::eyre::Result;
use std::path::PathBuf;

pub fn run(
    pattern: Option<String>,
    path: String,
    file_type: Option<String>,
    extension: Option<String>,
    max_depth: Option<usize>,
    hidden: bool,
    json: bool,
) -> Result<()> {
    let query = fs_finder::FindQuery {
        pattern,
        path: PathBuf::from(&path),
        file_type: file_type
            .as_deref()
            .map(fs_finder::FileType::from_str_code)
            .unwrap_or_default(),
        extension,
        max_depth,
        hidden,
        no_ignore: false,
    };
    let results = fs_finder::find(query)?;
    if json {
        let paths: Vec<&str> = results
            .iter()
            .filter_map(|r| r.path.to_str())
            .collect();
        println!("{}", serde_json::to_string_pretty(&paths)?);
    } else {
        for result in &results {
            println!("{}", result.path.display());
        }
    }
    Ok(())
}
