use color_eyre::eyre::Result;

pub fn run(json: bool) -> Result<()> {
    let snap = fs_system::snapshot()
        .map_err(|e| color_eyre::eyre::eyre!("{}", e))?;

    if json {
        let json = serde_json::json!({
            "hostname": snap.hostname,
            "os": snap.os,
            "kernel": snap.kernel,
            "uptime_secs": snap.uptime,
            "cpu_usage_percent": snap.cpu.total_usage,
            "cpu_cores": snap.cpu.core_count,
            "memory_total": snap.memory.total,
            "memory_used": snap.memory.used,
            "memory_available": snap.memory.available,
            "load_average": [snap.load_average.one, snap.load_average.five, snap.load_average.fifteen],
            "top_processes": snap.top_processes.iter().map(|p| {
                serde_json::json!({
                    "pid": p.pid,
                    "name": p.name,
                    "cpu": p.cpu_usage,
                    "memory": p.memory,
                })
            }).collect::<Vec<_>>(),
        });
        println!("{}", serde_json::to_string_pretty(&json)?);
    } else {
        println!("  {} — {} (kernel {})", snap.hostname, snap.os, snap.kernel);
        println!("  Uptime: {}", fs_system::format_uptime(snap.uptime));
        println!("  Load:   {:.2}  {:.2}  {:.2}", snap.load_average.one, snap.load_average.five, snap.load_average.fifteen);
        println!();

        println!("  CPU: {} ({} cores)", snap.cpu.brand, snap.cpu.core_count);
        println!("  Total: {}", fs_system::bar(snap.cpu.total_usage as f64, 40));
        for core in &snap.cpu.cores {
            println!("    {:<5} {}", core.name, fs_system::bar(core.usage as f64, 30));
        }
        println!();

        println!("  Memory: {} / {} (available: {})",
            fs_system::format_bytes(snap.memory.used),
            fs_system::format_bytes(snap.memory.total),
            fs_system::format_bytes(snap.memory.available),
        );
        println!("  {}", fs_system::bar(snap.memory.usage_percent, 40));
        if snap.memory.swap_total > 0 {
            let swap_pct = (snap.memory.swap_used as f64 / snap.memory.swap_total as f64) * 100.0;
            println!("  Swap:   {} / {} {}",
                fs_system::format_bytes(snap.memory.swap_used),
                fs_system::format_bytes(snap.memory.swap_total),
                fs_system::bar(swap_pct, 30),
            );
        }
        println!();

        if !snap.network.interfaces.is_empty() {
            println!("  Network:");
            for iface in snap.network.interfaces.iter().take(5) {
                println!("    {:<12} RX: {:>10}  TX: {:>10}",
                    iface.name,
                    fs_system::format_bytes(iface.bytes_received),
                    fs_system::format_bytes(iface.bytes_transmitted),
                );
            }
            println!();
        }

        if !snap.top_processes.is_empty() {
            println!("  Top processes by CPU:");
            println!("  {:>7}  {:>6}  {:>10}  {}", "PID", "CPU%", "MEM", "NAME");
            for p in &snap.top_processes {
                println!("  {:>7}  {:>5.1}%  {:>10}  {}",
                    p.pid,
                    p.cpu_usage,
                    fs_system::format_bytes(p.memory),
                    p.name,
                );
            }
        }
    }
    Ok(())
}
