# REST API

## Base URL

`http://localhost:3141` (configurable via `--port` flag or config.toml)

Server binds to `127.0.0.1` by default. Use `--host 0.0.0.0` to expose externally (with warning).

## Response Format

All responses are JSON. Paginated endpoints use an envelope:

```json
{
  "data": [...],
  "meta": { "total": 100, "offset": 0, "limit": 50 }
}
```

Error responses:
```json
{
  "error": { "code": "NOT_FOUND", "message": "File not found" }
}
```

HTTP status codes: 200 OK, 201 Created, 400 Bad Request, 404 Not Found, 409 Conflict, 500 Internal Error.

---

## Endpoints

### Scan Operations

#### `POST /api/scan` — Start a new scan

Request:
```json
{
  "root": "~",
  "excludes": [".git", "node_modules"]
}
```

Response (201):
```json
{ "data": { "scan_id": 1 } }
```

Error (409): scan already running.

#### `GET /api/scan/:id` — Get scan status

Response:
```json
{
  "data": {
    "id": 1,
    "root_path": "/Users/bm",
    "status": "running",
    "started_at": 1710864000,
    "total_files": 50000,
    "total_size": 1234567890
  }
}
```

#### `DELETE /api/scan/:id` — Cancel a running scan

Response (200): `{ "data": { "cancelled": true } }`

---

### File Browsing

#### `GET /api/files` — List files in directory

Query params:
| Param | Type | Description |
|---|---|---|
| `path` | string | Directory path (default: scan root) |
| `depth` | int | Max depth (default: 1) |
| `sort` | string | `name`, `size`, `modified` (default: `name`) |
| `order` | string | `asc`, `desc` (default: `asc`) |
| `offset` | int | Pagination offset |
| `limit` | int | Page size (default: 50, max: 500) |

#### `GET /api/files/:id` — Single file details

Response includes full metadata, category, hashes if available.

---

### Search

#### `GET /api/search` — Search files

Query params:
| Param | Type | Description |
|---|---|---|
| `q` | string | Search query (text or glob pattern) |
| `category` | string | Filter by category |
| `extension` | string | Filter by extension |
| `min_size` | int | Minimum file size (bytes) |
| `max_size` | int | Maximum file size (bytes) |
| `modified_after` | int | Unix timestamp |
| `modified_before` | int | Unix timestamp |
| `sort` | string | `relevance`, `size`, `modified`, `name` |
| `order` | string | `asc`, `desc` |
| `offset` | int | Pagination offset |
| `limit` | int | Page size (default: 50) |

---

### Duplicates

#### `GET /api/duplicates` — List duplicate groups

Query params: `min_size`, `sort` (`wasted_bytes` | `file_count`), `offset`, `limit`

Response:
```json
{
  "data": [
    {
      "id": 1,
      "blake3_hash": "abc123...",
      "file_size": 4194304,
      "file_count": 3,
      "wasted_bytes": 8388608
    }
  ],
  "meta": { "total": 42, "total_wasted": 2147483648 }
}
```

#### `GET /api/duplicates/:group_id` — Files in a duplicate group

#### `POST /api/duplicates/scan` — Trigger duplicate detection

Response (201): `{ "data": { "status": "started" } }`

---

### Analytics

#### `GET /api/stats` — Disk usage summary

Response:
```json
{
  "data": {
    "total_files": 234567,
    "total_size": 140737488355,
    "categories": [
      { "name": "video", "size": 53687091200, "count": 1234 },
      { "name": "document", "size": 32212254720, "count": 45678 }
    ],
    "largest_files": [...],
    "largest_dirs": [...],
    "last_scan": { "id": 1, "completed_at": 1710864300 }
  }
}
```

#### `GET /api/stats/treemap` — Treemap data

Query params: `path` (root), `depth` (max depth, default: 3)

Response: nested `{ name, size, children: [...] }` structure.

#### `GET /api/stats/timeline` — Storage over time

Response: array of `{ date, total_size, total_files }` points.

#### `GET /api/recommendations` — Cleanup recommendations

Response:
```json
{
  "data": {
    "duplicates": { "groups": 42, "wasted_bytes": 2147483648 },
    "large_files": [{ "path": "...", "size": 4294967296 }],
    "old_files": [{ "path": "...", "size": 1073741824, "modified_at": 1609459200 }],
    "cache_dirs": [{ "path": "~/Library/Caches", "size": 5368709120 }],
    "total_recoverable": 12884901888
  }
}
```

---

### System

#### `GET /api/health` — Health check

Response: `{ "status": "ok", "version": "0.1.0" }`

#### `GET /api/config` — Current configuration

---

## Server-Sent Events

### `GET /api/events` — SSE stream

Event types:

| Event | Data | When |
|---|---|---|
| `scan:progress` | `{ "scan_id": 1, "files_scanned": N, "bytes_scanned": N, "current_dir": "..." }` | During scan |
| `scan:complete` | `{ "scan_id": 1, "total_files": N, "total_size": N }` | Scan finished |
| `scan:error` | `{ "scan_id": 1, "error": "..." }` | Scan failed |
| `dedup:progress` | `{ "phase": "xxh3\|blake3", "processed": N, "total": N }` | During dedup |
| `dedup:complete` | `{ "groups": N, "wasted_bytes": N }` | Dedup finished |
| `fs:change` | `{ "event": "create\|modify\|delete", "path": "..." }` | File system change |
