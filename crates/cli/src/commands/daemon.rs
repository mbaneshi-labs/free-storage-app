//! CLI commands for the background daemon.

use color_eyre::eyre::Result;

/// Start the daemon.
pub fn start() -> Result<()> {
    let config = fs_core::config::load();

    let rt = tokio::runtime::Runtime::new()?;
    rt.block_on(async {
        fs_daemon::start(config)
            .await
            .map_err(|e| color_eyre::eyre::eyre!("{e}"))
    })?;

    Ok(())
}

/// Stop a running daemon.
pub fn stop() -> Result<()> {
    match fs_daemon::stop() {
        Ok(()) => {
            println!("Daemon stop command sent.");
            Ok(())
        }
        Err(fs_daemon::DaemonError::NotRunning) => {
            eprintln!("Daemon is not running.");
            std::process::exit(1);
        }
        Err(e) => Err(color_eyre::eyre::eyre!("{e}")),
    }
}

/// Query daemon status.
pub fn status() -> Result<()> {
    match fs_daemon::status() {
        Ok(s) => {
            println!("Status:   {}", s.status);
            println!("Indexed:  {}", s.indexed);
            println!("Watching: {}", s.watching);
            Ok(())
        }
        Err(fs_daemon::DaemonError::NotRunning) => {
            println!("Daemon is not running.");
            Ok(())
        }
        Err(e) => Err(color_eyre::eyre::eyre!("{e}")),
    }
}
