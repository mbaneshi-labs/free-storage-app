# fs-system Implementation

## Public API

```rust
// Main entry point
pub fn snapshot() -> Result<SystemSnapshot, SystemError>

// Display helpers
pub fn format_bytes(bytes: u64) -> String
pub fn bar(percent: f64, width: usize) -> String
pub fn format_uptime(seconds: u64) -> String

// Core types
pub struct SystemSnapshot {
    pub hostname: String,
    pub os: String,
    pub kernel: String,
    pub uptime: u64,
    pub cpu: CpuInfo,
    pub memory: MemoryInfo,
    pub network: NetworkInfo,
    pub load_average: LoadAverage,
    pub top_processes: Vec<ProcessEntry>,
}

pub struct CpuInfo { pub brand: String, pub core_count: usize, pub total_usage: f32, pub cores: Vec<CpuCoreInfo> }
pub struct CpuCoreInfo { pub name: String, pub usage: f32, pub frequency_mhz: u64 }
pub struct MemoryInfo { pub total: u64, pub used: u64, pub available: u64, pub usage_percent: f64, pub swap_total: u64, pub swap_used: u64 }
pub struct NetworkInfo { pub interfaces: Vec<NetworkInterfaceInfo>, pub total_received: u64, pub total_transmitted: u64 }
pub struct NetworkInterfaceInfo { pub name: String, pub bytes_received: u64, pub bytes_transmitted: u64 }
pub struct LoadAverage { pub one: f64, pub five: f64, pub fifteen: f64 }
pub struct ProcessEntry { pub pid: u32, pub name: String, pub cpu_usage: f32, pub memory: u64 }

// Submodule functions
pub fn cpu::gather(sys: &System) -> CpuInfo
pub fn memory::gather(sys: &System) -> MemoryInfo
pub fn network::gather(networks: &Networks) -> NetworkInfo
```

## CLI Command

```
$ fs top
  hostname — macOS 15.3.2 (kernel 24.3.0)
  Uptime: 5d 3h 22m
  Load:   2.15  1.87  1.65

  CPU: Apple M2 Pro (12 cores)
  Total: [################------------------------] 40.2%
    cpu0  [########----------------------] 27.5%
    ...

  Memory: 12.4 GiB / 32.0 GiB (available: 19.6 GiB)
  [################------------------------] 38.8%

  Network:
    en0          RX:    1.2 GiB  TX:  512.3 MiB

  Top processes by CPU:
      PID   CPU%         MEM  NAME
     1234   15.2%    1.2 GiB  some_process
    ...

$ fs top --json
  (JSON output with all fields)
```

## Tests

- `test_snapshot_basic` — verifies cpu core_count > 0, total memory > 0, hostname not empty, uptime > 0
- `test_format_bytes` — verifies human-readable byte formatting at each magnitude
- `test_bar` — verifies progress bar rendering
- `test_format_uptime` — verifies uptime formatting for days/hours/minutes

## Status
DONE
