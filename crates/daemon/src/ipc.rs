//! Inter-process communication for daemon control.
//!
//! Listens on a Unix domain socket for JSON-line commands and responds
//! with JSON status messages.

use crate::DaemonError;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::UnixListener;
use tokio::sync::watch;
use tracing::{debug, error, info, warn};

/// Default socket path for the daemon.
pub fn socket_path() -> PathBuf {
    let data_dir = dirs::data_dir().unwrap_or_else(|| PathBuf::from("."));
    data_dir.join("fs").join("daemon.sock")
}

/// An IPC request from a client.
#[derive(Debug, Clone, Deserialize)]
pub struct IpcRequest {
    pub method: String,
}

/// An IPC response to a client.
#[derive(Debug, Clone, Serialize)]
pub struct IpcResponse {
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub indexed: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub watching: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// Status information returned by the daemon.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DaemonStatus {
    pub status: String,
    pub indexed: u64,
    pub watching: String,
}

/// Run the IPC listener. Blocks until a stop command is received or the
/// shutdown signal fires.
pub async fn run_ipc_server(
    stop_tx: watch::Sender<bool>,
    mut stop_rx: watch::Receiver<bool>,
    watching_roots: Vec<PathBuf>,
    db_path: PathBuf,
) -> Result<(), DaemonError> {
    let sock_path = socket_path();

    // Ensure parent directory exists
    if let Some(parent) = sock_path.parent() {
        std::fs::create_dir_all(parent).map_err(DaemonError::Io)?;
    }

    // Remove stale socket
    let _ = std::fs::remove_file(&sock_path);

    let listener = UnixListener::bind(&sock_path).map_err(DaemonError::Io)?;
    info!(path = %sock_path.display(), "IPC server listening");

    loop {
        tokio::select! {
            accept_result = listener.accept() => {
                match accept_result {
                    Ok((stream, _addr)) => {
                        let db_path = db_path.clone();
                        let watching = watching_roots.clone();
                        let stop_tx = stop_tx.clone();
                        tokio::spawn(async move {
                            if let Err(e) = handle_client(stream, &db_path, &watching, &stop_tx).await {
                                warn!(error = %e, "IPC client handler error");
                            }
                        });
                    }
                    Err(e) => {
                        error!(error = %e, "IPC accept error");
                    }
                }
            }
            _ = stop_rx.changed() => {
                if *stop_rx.borrow() {
                    info!("IPC server shutting down");
                    break;
                }
            }
        }
    }

    // Clean up socket file
    let _ = std::fs::remove_file(&sock_path);
    Ok(())
}

/// Handle a single IPC client connection.
async fn handle_client(
    stream: tokio::net::UnixStream,
    db_path: &PathBuf,
    watching: &[PathBuf],
    stop_tx: &watch::Sender<bool>,
) -> Result<(), DaemonError> {
    let (reader, mut writer) = stream.into_split();
    let mut lines = BufReader::new(reader).lines();

    while let Some(line) = lines.next_line().await.map_err(DaemonError::Io)? {
        let line = line.trim().to_string();
        if line.is_empty() {
            continue;
        }

        debug!(request = %line, "IPC request");

        let request: IpcRequest = match serde_json::from_str(&line) {
            Ok(r) => r,
            Err(e) => {
                let resp = IpcResponse {
                    status: "error".into(),
                    indexed: None,
                    watching: None,
                    error: Some(format!("Invalid JSON: {e}")),
                };
                let mut json = serde_json::to_string(&resp).unwrap_or_default();
                json.push('\n');
                writer.write_all(json.as_bytes()).await.map_err(DaemonError::Io)?;
                continue;
            }
        };

        let response = match request.method.as_str() {
            "status" => {
                let indexed = get_indexed_count(db_path).unwrap_or(0);
                let watch_str = watching
                    .iter()
                    .map(|p| p.to_string_lossy().into_owned())
                    .collect::<Vec<_>>()
                    .join(",");

                IpcResponse {
                    status: "running".into(),
                    indexed: Some(indexed),
                    watching: Some(watch_str),
                    error: None,
                }
            }
            "stop" => {
                let _ = stop_tx.send(true);
                IpcResponse {
                    status: "stopping".into(),
                    indexed: None,
                    watching: None,
                    error: None,
                }
            }
            other => IpcResponse {
                status: "error".into(),
                indexed: None,
                watching: None,
                error: Some(format!("Unknown method: {other}")),
            },
        };

        let mut json = serde_json::to_string(&response).map_err(DaemonError::Json)?;
        json.push('\n');
        writer.write_all(json.as_bytes()).await.map_err(DaemonError::Io)?;

        if request.method == "stop" {
            break;
        }
    }

    Ok(())
}

/// Query the database for the current indexed file count.
fn get_indexed_count(db_path: &PathBuf) -> Result<u64, Box<dyn std::error::Error>> {
    let conn = rusqlite::Connection::open(db_path)?;
    let count: i64 = conn.query_row("SELECT COUNT(*) FROM files", [], |row| row.get(0))?;
    Ok(count as u64)
}

/// Send a command to the running daemon and return the response.
pub fn send_command(method: &str) -> Result<DaemonStatus, DaemonError> {
    use std::io::{BufRead, Write};
    use std::os::unix::net::UnixStream;

    let sock = socket_path();
    if !sock.exists() {
        return Err(DaemonError::NotRunning);
    }

    let mut stream = UnixStream::connect(&sock).map_err(|_| DaemonError::NotRunning)?;
    stream
        .set_read_timeout(Some(std::time::Duration::from_secs(5)))
        .map_err(DaemonError::Io)?;

    let request = format!("{{\"method\":\"{method}\"}}\n");
    stream.write_all(request.as_bytes()).map_err(DaemonError::Io)?;

    let mut reader = std::io::BufReader::new(&stream);
    let mut line = String::new();
    reader.read_line(&mut line).map_err(DaemonError::Io)?;

    let status: DaemonStatus = serde_json::from_str(line.trim()).map_err(DaemonError::Json)?;
    Ok(status)
}
