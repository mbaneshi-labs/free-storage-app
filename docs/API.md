# REST API

## Base URL

`http://localhost:3141` (configurable via `--port` flag)

Server binds to `127.0.0.1` by default. Use `--host 0.0.0.0` to expose externally.

Start the server: `fs serve` or `fs serve --port 8080`

## Response Format

All responses are JSON. Error responses:
```json
{
  "error": "description of what went wrong"
}
```

HTTP status codes: 200 OK, 400 Bad Request, 500 Internal Error.

---

## Endpoints (12 total)

### Health

#### `GET /api/health` -- Health check

Response:
```json
{ "status": "ok", "version": "0.1.0" }
```

---

### System Information

#### `GET /api/disks` -- Disk/mount overview

Returns mounted filesystem information (replaces `duf`).

Response:
```json
[
  {
    "name": "disk0s1",
    "mount_point": "/",
    "fs_type": "apfs",
    "total_bytes": 994662584320,
    "used_bytes": 906488029184,
    "available_bytes": 88174555136
  }
]
```

#### `GET /api/system` -- System resource snapshot

Returns CPU, memory, and disk usage (replaces `btop`).

Response:
```json
{
  "cpu_usage": 23.5,
  "memory_total": 17179869184,
  "memory_used": 12884901888,
  "load_avg": [2.1, 1.8, 1.5]
}
```

#### `GET /api/ps` -- Process list

Returns running processes (replaces `procs`).

Response:
```json
[
  {
    "pid": 1234,
    "name": "fs",
    "cpu_usage": 5.2,
    "memory_bytes": 15728640
  }
]
```

---

### Code Analysis

#### `GET /api/stats` -- Code statistics

Returns language statistics for a directory (replaces `tokei`).

Query params:
| Param | Type | Default | Description |
|---|---|---|---|
| `path` | string | `.` | Directory to analyze |

Response:
```json
{
  "languages": [
    {
      "name": "Rust",
      "files": 80,
      "lines": 6000,
      "code": 4500,
      "comments": 800,
      "blanks": 700
    }
  ],
  "total_files": 131,
  "total_lines": 8500
}
```

---

### File Operations

#### `GET /api/find` -- Find files by pattern

Searches for files matching a pattern (replaces `fd`).

Query params:
| Param | Type | Default | Description |
|---|---|---|---|
| `pattern` | string | required | Glob or regex pattern |
| `path` | string | `.` | Root directory to search |
| `type` | string | | Filter: `f` (file), `d` (directory) |
| `max_depth` | int | | Maximum directory depth |

Response:
```json
{
  "matches": [
    "/Users/bm/free-storage-app/crates/finder/src/lib.rs",
    "/Users/bm/free-storage-app/crates/grep/src/lib.rs"
  ]
}
```

#### `GET /api/grep` -- Search file contents

Searches inside files for a pattern (replaces `rg`).

Query params:
| Param | Type | Default | Description |
|---|---|---|---|
| `pattern` | string | required | Regex pattern to search for |
| `path` | string | `.` | Root directory to search |

Response:
```json
{
  "matches": [
    {
      "path": "/Users/bm/free-storage-app/src/main.rs",
      "line_number": 42,
      "line": "    println!(\"Hello, world!\");"
    }
  ]
}
```

#### `GET /api/ls` -- Directory listing

Lists files in a directory with metadata (replaces `eza`).

Query params:
| Param | Type | Default | Description |
|---|---|---|---|
| `path` | string | `.` | Directory to list |

Response:
```json
{
  "entries": [
    {
      "name": "src",
      "is_dir": true,
      "size": 4096,
      "modified": "2026-03-21T10:00:00Z"
    }
  ]
}
```

#### `GET /api/cat` -- File preview

Returns syntax-highlighted file content (replaces `bat`).

Query params:
| Param | Type | Default | Description |
|---|---|---|---|
| `path` | string | required | File path to preview |

Response:
```json
{
  "content": "fn main() {\n    println!(\"Hello\");\n}",
  "language": "Rust",
  "lines": 3
}
```

---

### Disk Usage

#### `GET /api/usage` -- Disk usage tree

Returns directory sizes (replaces `dust`).

Query params:
| Param | Type | Default | Description |
|---|---|---|---|
| `path` | string | `.` | Root directory to analyze |
| `depth` | int | 3 | Maximum depth |

Response:
```json
{
  "entries": [
    {
      "path": "/Users/bm/free-storage-app/target",
      "size": 2147483648,
      "children": []
    }
  ]
}
```

---

### Cleanup

#### `GET /api/cleanup/recommend` -- Cleanup recommendations

Returns suggestions for freeing disk space.

Response:
```json
{
  "recommendations": [
    {
      "category": "cache",
      "path": "~/Library/Caches",
      "size": 5368709120,
      "description": "Application caches"
    }
  ],
  "total_recoverable": 12884901888
}
```

#### `GET /api/cleanup/dupes` -- Find duplicate files

Returns duplicate file groups.

Query params:
| Param | Type | Default | Description |
|---|---|---|---|
| `path` | string | `.` | Root directory to scan |

Response:
```json
{
  "groups": [
    {
      "hash": "abc123...",
      "size": 4194304,
      "files": [
        "/path/to/file1.jpg",
        "/path/to/file2.jpg"
      ]
    }
  ],
  "total_wasted": 8388608
}
```

---

## Planned (Not Yet Implemented)

### Server-Sent Events
Real-time event streaming for scan progress, filesystem changes, and dedup progress is planned for a future release. See the `fs daemon` stub.

### Additional Endpoints
- `POST /api/scan` -- Trigger a full index scan
- `GET /api/search` -- Query the SQLite FTS5 index
- `GET /api/stats/treemap` -- Nested treemap data
- `GET /api/config` -- Current configuration
