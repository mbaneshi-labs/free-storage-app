use color_eyre::eyre::Result;
use std::path::PathBuf;

pub fn run(
    pattern: String,
    path: String,
    file_type: Option<String>,
    ignore_case: bool,
    after: Option<usize>,
    before: Option<usize>,
    json: bool,
) -> Result<()> {
    let query = fs_grep::GrepQuery {
        pattern,
        path: PathBuf::from(&path),
        case_insensitive: ignore_case,
        file_type,
        context_before: before.unwrap_or(0),
        context_after: after.unwrap_or(0),
    };
    let matches = fs_grep::search(query)?;
    if json {
        let json_matches: Vec<serde_json::Value> = matches.iter().map(|m| {
            serde_json::json!({
                "path": m.path.to_string_lossy(),
                "line_number": m.line_number,
                "line_content": m.line_content,
                "match_ranges": m.match_ranges.iter()
                    .map(|r| serde_json::json!({"start": r.start, "end": r.end}))
                    .collect::<Vec<_>>(),
            })
        }).collect();
        println!("{}", serde_json::to_string_pretty(&json_matches)?);
    } else {
        let output = fs_grep::printer::format_matches(&matches);
        print!("{output}");
        eprintln!("\n{} matches found.", matches.len());
    }
    Ok(())
}
