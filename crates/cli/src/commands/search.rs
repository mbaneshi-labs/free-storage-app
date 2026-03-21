use color_eyre::eyre::Result;

use super::util::{parse_category, parse_size};

pub fn run(query: String, min_size: Option<String>, category: Option<String>) -> Result<()> {
    let config = fs_core::config::load();
    let conn = fs_core::db::open(&config.database.path)?;
    let search_query = fs_core::SearchQuery {
        query,
        min_size: min_size.as_deref().and_then(parse_size),
        category: category.as_deref().map(parse_category),
        limit: Some(50),
        ..Default::default()
    };
    let results = fs_core::searcher::search(&conn, &search_query)?;
    for result in &results {
        println!("{:>10}  {}", bytesize::ByteSize(result.entry.size), result.entry.path.display());
    }
    println!("\n{} results found.", results.len());
    Ok(())
}
