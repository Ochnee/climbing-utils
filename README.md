# Climbing Utils

A Yew (Rust WASM) PWA for climbing utility tools.

## Quick start

```bash
# Install dependencies (one-time)
cargo install trunk

# Build + serve (first time)
./build.sh && ./serve-tunnel.sh
```

Open the printed `https://xxxx.trycloudflare.com` URL on your phone and install the PWA.

> **⚠️ Keep the tunnel running.** Cloudflare generates a new URL each time you restart `serve-tunnel.sh`. The installed PWA is tied to the original URL and won't see updates if the URL changes.

## Commands

| Command | What it does |
|---|---|
| `./build.sh` | Build for local dev (`dist/` served at `/`) |
| `./build.sh deploy` | Build for production (`dist/` served at `/climbing-utils/`) |
| `./serve-tunnel.sh` | Serves `dist/` via Cloudflare Tunnel (real HTTPS) |
| `trunk serve` | Dev server with hot-reload (local only, no HTTPS) |

## Updating the app (PWA)

The tunnel server reads files from `dist/` on each request, so you can rebuild while it's running.

```bash
# Keep serve-tunnel.sh running in one terminal, then in another:
./build.sh
```

Users see a **"Update available — Refresh"** banner when they next open the app. Tapping **Refresh** activates the new version.

The app works offline between updates (cached by the service worker).

## Restarting the tunnel

If you stop and restart `serve-tunnel.sh`, Cloudflare assigns a new URL. Users must reinstall the PWA from the new URL. To avoid this, keep the server running between builds.

## Deploying to production

The PWA is hosted at `https://andreaslb.site/climbing-utils/`.

```bash
# Build with subfolder paths
./build.sh deploy

# Upload dist/* to the server's public_html/climbing-utils/
# Via Simply.com file manager or FTP/SFTP
```

The existing SSL cert on `andreaslb.site` covers the subfolder automatically. Users who already have the PWA installed will see the update banner on next visit.

## Project structure

| Path | Purpose |
|---|---|
| `src/` | Rust source (Yew frontend) |
| `public/sw.js` | Service worker (offline caching, update handling) |
| `public/manifest.json` | PWA manifest |
| `dist/` | Built output (served by tunnel) |
| `src/bin/serve.rs` | Legacy HTTPS server (not needed with tunnel) |
