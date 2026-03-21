use color_eyre::eyre::Result;
use std::path::PathBuf;

pub fn run(files: Vec<String>, line_range: Option<String>) -> Result<()> {
    let parsed_range = line_range.as_deref().and_then(|r| {
        let parts: Vec<&str> = r.split(':').collect();
        if parts.len() == 2 {
            let start = parts[0].parse::<usize>().ok()?;
            let end = parts[1].parse::<usize>().ok()?;
            Some((start, end))
        } else {
            None
        }
    });

    for file in &files {
        let path = PathBuf::from(file);
        println!("{}", fs_preview::header::file_header(&path));

        let opts = fs_preview::PreviewOptions {
            line_range: parsed_range,
            ..Default::default()
        };

        match fs_preview::highlight(&path, opts) {
            Ok(lines) => {
                let width = lines
                    .last()
                    .map(|l| l.line_number.to_string().len())
                    .unwrap_or(1);
                for line in &lines {
                    println!(
                        "\x1b[90m{:>width$}\x1b[0m  {}",
                        line.line_number,
                        line.content,
                        width = width,
                    );
                }
            }
            Err(e) => {
                eprintln!("Error previewing {file}: {e}");
            }
        }
    }
    Ok(())
}
