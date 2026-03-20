# SvelteKit Frontend Scaffold

## Status: FILES CREATED — manual npm steps required

Shell commands were denied during scaffolding. All source files have been written manually.
The user must run the following commands to complete setup:

## Manual Steps Required

```bash
cd /Users/bm/free-storage-app/frontend
npm install
npm run build
```

The build should produce static output in `frontend/build/`.

## Files Created

```
frontend/
├── package.json              # SvelteKit + Tailwind v4 + adapter-static
├── svelte.config.js          # adapter-static with fallback: 'index.html'
├── vite.config.ts            # tailwindcss/vite plugin + /api proxy to :3141
├── tsconfig.json
├── .gitignore
├── static/
│   └── favicon.png           # placeholder
├── src/
│   ├── app.html              # HTML shell
│   ├── app.css               # @import "tailwindcss"
│   ├── app.d.ts              # SvelteKit type declarations
│   ├── lib/
│   │   ├── index.ts
│   │   └── api/
│   │       └── client.ts     # fetchApi<T>() wrapper + types
│   └── routes/
│       ├── +layout.ts        # ssr=false, prerender=true
│       ├── +layout.svelte    # Dark sidebar layout (Dashboard, Files, Search, Usage, System)
│       └── +page.svelte      # Dashboard: system info cards + disk usage
```

## Architecture Decisions

- **Tailwind v4** via `@tailwindcss/vite` plugin (no config file needed)
- **adapter-static** with `fallback: 'index.html'` for SPA mode
- **Vite proxy**: `/api` requests forwarded to `http://localhost:3141` during dev
- **SSR disabled**: `ssr = false` in layout — runs as pure client-side SPA
- **Svelte 5**: Uses `$state()` runes and `$props()` / `{@render children()}`
- **API client**: Generic `fetchApi<T>()` with typed error class `ApiError`

## Dashboard Page

Fetches `/api/system` and `/api/disks` on mount. Displays:
- Hostname / OS / kernel info
- CPU usage with progress bar
- Memory usage with progress bar
- Uptime
- Per-disk usage cards with color-coded bars (green < 70%, yellow < 90%, red >= 90%)

## Next Steps

- Add placeholder pages for `/files`, `/search`, `/usage`, `/system`
- Add shadcn-svelte component library
- Wire up remaining API endpoints
- Add active-link highlighting in sidebar
