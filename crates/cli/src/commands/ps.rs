use color_eyre::eyre::Result;

pub fn run(sort: fs_procs::filter::SortField, tree: bool, json: bool) -> Result<()> {
    let opts = fs_procs::ListOptions {
        sort,
        tree,
        ..Default::default()
    };
    let procs = fs_procs::list(&opts)
        .map_err(|e| color_eyre::eyre::eyre!("{e}"))?;

    if tree {
        let roots = fs_procs::build_tree(&procs);
        let lines = fs_procs::tree::format_tree(&roots);
        println!(
            "{:<8} {:<10} {:>6} {:>8} {}",
            "PID", "USER", "CPU%", "MEM", "NAME"
        );
        println!("{}", "-".repeat(60));
        for (prefix, p) in &lines {
            println!(
                "{:<8} {:<10} {:>5.1}% {:>8} {}{}",
                p.pid,
                &p.user.get(..10.min(p.user.len())).unwrap_or(&p.user),
                p.cpu_percent,
                fs_procs::format_memory(p.memory_bytes),
                prefix,
                p.name,
            );
        }
    } else {
        println!(
            "{:<8} {:<10} {:>6} {:>8} {:<20} {}",
            "PID", "USER", "CPU%", "MEM", "NAME", "COMMAND"
        );
        println!("{}", "-".repeat(90));
        for p in &procs {
            let name_display: String = p.name.chars().take(20).collect();
            let cmd_display: String = p.command.chars().take(60).collect();
            println!(
                "{:<8} {:<10} {:>5.1}% {:>8} {:<20} {}",
                p.pid,
                &p.user.get(..10.min(p.user.len())).unwrap_or(&p.user),
                p.cpu_percent,
                fs_procs::format_memory(p.memory_bytes),
                name_display,
                cmd_display,
            );
        }
    }
    println!("\n{} processes", procs.len());

    // JSON output not yet wired for ps but accept the parameter for consistency
    let _ = json;
    Ok(())
}
