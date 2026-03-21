# Web UI

## SvelteKit Configuration

- **Framework**: SvelteKit 2 with Svelte 5
- **Adapter**: `adapter-static` -- produces a fully static SPA embedded in the Rust binary
- **SSR**: disabled (`ssr = false` in root layout) -- pure SPA, API calls to Rust backend
- **Styling**: Tailwind CSS 4 (utility-first, no component library)
- **Dev proxy**: Vite proxies `/api` to `localhost:3141` during development

## Pages (4 implemented)

| Route | Page | Status | Description |
|---|---|---|---|
| `/` | Dashboard | Working | CPU/memory bars, disk table, auto-refresh |
| `/system` | System | Working | Process table with sorting, auto-refresh |
| `/usage` | Usage | Working | Disk usage tree view with drill-down |
| `/files` | Files | Working | File search + file list |

## Page Details

### Dashboard (`/`)
- CPU usage percentage bar
- Memory usage percentage bar
- Disk mount table (name, mount point, total, used, available, percentage)
- Auto-refresh on interval

### System (`/system`)
- Process table: PID, name, CPU%, memory
- Auto-refresh on interval
- Sortable columns

### Usage (`/usage`)
- Directory tree showing sizes
- Drill-down navigation (click to enter directory)
- Breadcrumb navigation back to parent

### Files (`/files`)
- Search input for finding files
- File list with name, size, modification date
- Click to view file details

## Components

### Layout
- Navigation bar with links to all 4 pages
- Responsive layout with Tailwind utility classes

### Shared
- API client (`$lib/api/`) with typed fetch wrappers
- Error handling with user-friendly error messages
- Loading states for async data

## API Client

`$lib/api/`:
- Thin `fetch` wrapper with base URL
- Typed request/response interfaces matching the REST API
- Error handling: catch errors, show inline error messages

## Theming

- Tailwind CSS 4 utility classes
- Dark theme by default
- Responsive design for various screen sizes

## Build & Embedding

The frontend is built to static files and embedded in the Rust binary:

```bash
cd frontend
npm install
npm run build    # outputs to frontend/build/
```

The `fs-server` crate uses `rust-embed` to include `frontend/build/` in the binary at compile time. When `fs serve` runs, it serves the embedded static files alongside the REST API.

If the frontend build does not exist at compile time, the server still works but returns "Not found" for frontend routes.
