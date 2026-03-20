# Web UI

## SvelteKit Configuration

- **Adapter**: `adapter-static` — produces a fully static SPA embedded in the Rust binary
- **SSR**: disabled (`ssr = false` in root layout) — pure SPA, API calls to Rust backend
- **Dev proxy**: Vite proxies `/api` to `localhost:3141` during development

## Pages

| Route | Page | Description |
|---|---|---|
| `/` | Dashboard | Overview: charts, stats, quick actions, recommendations |
| `/browse` | File Browser | Directory tree + file list + interactive treemap |
| `/browse/[...path]` | Nested Browse | Deep-link to specific directory |
| `/search` | Search | Full search with filters and results |
| `/duplicates` | Duplicates | Duplicate groups, selection, cleanup workflow |
| `/settings` | Settings | Scan roots, excludes, theme, server config |

## Components

### Layout
- `AppShell.svelte` — sidebar nav, header, content area
- `Sidebar.svelte` — navigation links with icons (lucide-svelte)
- `Header.svelte` — breadcrumb, scan status indicator, global actions

### Dashboard
- `QuickStats.svelte` — stat cards: total files, total size, duplicates, recoverable space
- `DiskUsageChart.svelte` — donut chart by category (LayerChart Arc)
- `CategoryBars.svelte` — horizontal bar chart of categories (LayerChart Bar)
- `LargestFiles.svelte` — table of top N largest files (shadcn Table)
- `StorageTimeline.svelte` — area chart of usage over time (LayerChart Area)
- `RecommendationCards.svelte` — actionable cleanup suggestion cards

### File Browser
- `DirectoryTree.svelte` — recursive collapsible tree
- `FileList.svelte` — sortable, filterable table (@tanstack/svelte-table)
- `Treemap.svelte` — interactive treemap with drill-down (LayerChart Treemap)
- `FileDetails.svelte` — selected file info panel
- `BreadcrumbNav.svelte` — clickable path breadcrumb

### Search
- `SearchBar.svelte` — input with 300ms debounce
- `SearchFilters.svelte` — category, size range, date range (shadcn Select, Slider)
- `SearchResults.svelte` — results table with match highlights

### Duplicates
- `DuplicateGroupList.svelte` — accordion list sorted by wasted space
- `DuplicateGroupDetail.svelte` — files within group with checkboxes
- `CleanupSummary.svelte` — "Free X GB" summary bar
- `ConfirmDeleteDialog.svelte` — shadcn AlertDialog with file list

### Shared
- `FileSize.svelte` — human-readable size ("4.2 GB")
- `FileIcon.svelte` — icon by file type (lucide-svelte)
- `ProgressOverlay.svelte` — scan/dedup progress with SSE connection
- `TimeAgo.svelte` — relative time display ("2 hours ago")
- `EmptyState.svelte` — placeholder for empty views

## State Management

Svelte 5 runes (`$state`, `$derived`, `$effect`) with global stores:

| Store | Purpose |
|---|---|
| `scan.svelte.ts` | SSE connection, scan status, progress, auto-reconnect |
| `files.svelte.ts` | Current directory listing, selected files, sort state |
| `search.svelte.ts` | Search query, filters, results, pagination |
| `duplicates.svelte.ts` | Duplicate groups, selected for deletion, cleanup state |

## API Client

`$lib/api/client.ts`:
- Thin `fetch` wrapper with base URL from environment
- Typed request/response interfaces matching API.md
- SSE helper: `createEventSource(url, handlers)` with auto-reconnect
- Error handling: catch errors, show toast via shadcn Sonner

## Theming

- Tailwind CSS with shadcn-svelte theming system
- CSS variables for dark/light mode
- Default: system preference with manual toggle
- Dark theme primary: cyan (`#00d4ff`), accent: purple (`#7c3aed`)
