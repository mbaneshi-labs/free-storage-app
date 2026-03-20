//! Content search across files using grep-searcher.
//!
//! Implements file walking with `ignore::WalkBuilder` and content matching
//! with `grep_searcher::Searcher` + `grep_regex::RegexMatcher`. A custom
//! `Sink` implementation collects matches into `GrepMatch` structs.

use std::path::Path;

use grep_matcher::Matcher;
use grep_regex::RegexMatcherBuilder;
use grep_searcher::sinks::UTF8;
use grep_searcher::SearcherBuilder;
use ignore::types::TypesBuilder;
use ignore::WalkBuilder;

use crate::{resolve_file_type, GrepError, GrepMatch, GrepQuery, MatchRange, Result};

/// Run a search with the given query and collect all matches.
pub fn run_search(query: &GrepQuery) -> Result<Vec<GrepMatch>> {
    let matcher = RegexMatcherBuilder::new()
        .case_insensitive(query.case_insensitive)
        .build(&query.pattern)
        .map_err(|e| GrepError::InvalidPattern(e.to_string()))?;

    let path = &query.path;

    // If path doesn't exist, return empty results
    if !path.exists() {
        tracing::debug!("search path does not exist: {}", path.display());
        return Ok(Vec::new());
    }

    // If the path is a single file, search just that file
    if path.is_file() {
        return search_file(path, &matcher, query);
    }

    // Build the directory walker
    let mut walk_builder = WalkBuilder::new(path);
    walk_builder
        .hidden(false) // search hidden files
        .parents(true)
        .git_ignore(true)
        .git_global(true)
        .git_exclude(true);

    // Apply file type filter if specified
    if let Some(ref ft) = query.file_type {
        if let Some(extensions) = resolve_file_type(ft) {
            let mut types_builder = TypesBuilder::new();
            for ext in extensions {
                types_builder
                    .add(ft, &format!("*.{ext}"))
                    .map_err(|e| GrepError::Search(e.to_string()))?;
            }
            types_builder.select(ft);
            let types = types_builder
                .build()
                .map_err(|e| GrepError::Search(e.to_string()))?;
            walk_builder.types(types);
        }
    }

    let mut all_matches: Vec<GrepMatch> = Vec::new();

    // Walk and search each file
    for entry in walk_builder.build() {
        let entry = match entry {
            Ok(e) => e,
            Err(err) => {
                tracing::debug!("walk error: {}", err);
                continue;
            }
        };

        // Skip directories
        if entry.file_type().is_none_or(|ft| !ft.is_file()) {
            continue;
        }

        let file_path = entry.path();
        match search_file(file_path, &matcher, query) {
            Ok(mut file_matches) => {
                all_matches.append(&mut file_matches);
            }
            Err(e) => {
                tracing::debug!("error searching {}: {}", file_path.display(), e);
            }
        }
    }

    // Sort by path then line number for deterministic output
    all_matches.sort_by(|a, b| a.path.cmp(&b.path).then(a.line_number.cmp(&b.line_number)));

    Ok(all_matches)
}

/// Search a single file for matches.
fn search_file(
    path: &Path,
    matcher: &grep_regex::RegexMatcher,
    query: &GrepQuery,
) -> Result<Vec<GrepMatch>> {
    let mut matches = Vec::new();
    let file_path = path.to_path_buf();

    let mut searcher = SearcherBuilder::new()
        .before_context(query.context_before)
        .after_context(query.context_after)
        .line_number(true)
        .build();

    // Use the UTF8 sink which provides a convenient callback API
    let result = searcher.search_path(
        matcher,
        path,
        UTF8(|line_num, line| {
            let line_content = line.trim_end_matches('\n').trim_end_matches('\r').to_string();

            // Find match ranges within this line
            let mut match_ranges = Vec::new();
            let _ = matcher.find_iter(line.as_bytes(), |m| {
                // Clamp ranges to line_content length (excluding stripped newline)
                let start = m.start().min(line_content.len());
                let end = m.end().min(line_content.len());
                if start < end {
                    match_ranges.push(MatchRange { start, end });
                }
                true
            });

            matches.push(GrepMatch {
                path: file_path.clone(),
                line_number: line_num,
                line_content,
                match_ranges,
            });

            Ok(true)
        }),
    );

    match result {
        Ok(()) => Ok(matches),
        Err(e) => {
            // Binary files or permission errors - skip gracefully
            let msg = e.to_string();
            if msg.contains("binary") || msg.contains("Permission denied") {
                tracing::debug!("skipping {}: {}", path.display(), msg);
                Ok(Vec::new())
            } else {
                Err(GrepError::Search(msg))
            }
        }
    }
}
