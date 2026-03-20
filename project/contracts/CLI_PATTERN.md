# CLI Integration Pattern

Every feature crate is wired into the CLI in `crates/cli/src/main.rs`.

## How to wire a feature crate

1. The feature crate (e.g., `fs-disks`) exposes a public API in `src/lib.rs`
2. The CLI has a subcommand enum variant (e.g., `Commands::Disks`)
3. The CLI match arm calls the feature crate API and formats output

## Output formatting rules

- **Default (plain text):** Human-readable, one item per line where applicable
- **`--json` flag:** Serialize result via serde_json, print to stdout
- **Tables:** Use simple aligned columns (no external table crate needed for CLI)
- **Progress:** Use `indicatif` for spinners/progress bars on stderr

## Example pattern for a new command

```rust
// In crates/cli/src/main.rs, inside match cli.command { ... }

#[cfg(feature = "disks")]
Commands::Disks => {
    let mounts = fs_disks::mounts()?;
    if cli.json {
        println!("{}", serde_json::to_string_pretty(&mounts)?);
    } else {
        // Print formatted table
        println!("{:<20} {:>10} {:>10} {:>10} {:>5}",
            "FILESYSTEM", "SIZE", "USED", "AVAIL", "USE%");
        for m in &mounts {
            println!("{:<20} {:>10} {:>10} {:>10} {:>4}%",
                m.name, /* ... */);
        }
    }
}
```

## After implementing a feature crate:
1. Write result to `project/results/<crate-name>.md` with: what was built, public API, test results
2. Update the CLI match arm to call the real implementation (replace the "coming soon" stub)
3. Run `cargo clippy -p <crate-name> -- -D warnings` and fix all warnings
4. Run `cargo test -p <crate-name>` and ensure tests pass
