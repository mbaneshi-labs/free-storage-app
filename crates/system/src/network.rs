//! Network interface statistics and throughput.

use serde::Serialize;
use sysinfo::Networks;

/// Statistics for a single network interface.
#[derive(Debug, Clone, Serialize)]
pub struct NetworkInterfaceInfo {
    /// Interface name (e.g. "en0", "eth0").
    pub name: String,
    /// Total bytes received.
    pub bytes_received: u64,
    /// Total bytes transmitted.
    pub bytes_transmitted: u64,
}

/// Aggregate network statistics.
#[derive(Debug, Clone, Serialize)]
pub struct NetworkInfo {
    /// Per-interface statistics.
    pub interfaces: Vec<NetworkInterfaceInfo>,
    /// Total bytes received across all interfaces.
    pub total_received: u64,
    /// Total bytes transmitted across all interfaces.
    pub total_transmitted: u64,
}

/// Gather network interface statistics.
pub fn gather(networks: &Networks) -> NetworkInfo {
    let mut interfaces = Vec::new();
    let mut total_received = 0u64;
    let mut total_transmitted = 0u64;

    for (name, data) in networks.iter() {
        let rx = data.total_received();
        let tx = data.total_transmitted();
        total_received += rx;
        total_transmitted += tx;
        interfaces.push(NetworkInterfaceInfo {
            name: name.clone(),
            bytes_received: rx,
            bytes_transmitted: tx,
        });
    }

    // Sort by total traffic descending.
    interfaces.sort_by(|a, b| {
        (b.bytes_received + b.bytes_transmitted)
            .cmp(&(a.bytes_received + a.bytes_transmitted))
    });

    NetworkInfo {
        interfaces,
        total_received,
        total_transmitted,
    }
}
