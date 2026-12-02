# cadillion.com ⇄ coltondillion.com

100% **Rust + Dioxus 0.6 (WASM)** personal website workspace for **Colton Dillion (`cadillion`)** — zero custom JavaScript.

## Workspace Architecture
- `/` — Art Nouveau × Solarpunk × Atompunk main page ([src/home.rs](src/home.rs)) featuring a pure-Rust interactive Quantum-Solarpunk Astrolabe/Orrery ([src/orrery.rs](src/orrery.rs)), Sunlit Solarpunk ⇄ Nocturne Atompunk theme toggle, Three Pillars thesis, and Chronicle of Past Work.
- `/goose-creek-3d` — Interactive **Goose Creek** 3D property twin ([goose-creek-3d/](goose-creek-3d/)) built with pure-Rust WebGL2 (`glow` + `glam` + `zune-jpeg`), real Natrona County parcel & USGS 3DEP DEMs, automated BOM, Git Fork/Merge history, and `beads` (`bd`) task tracking.

## Local Development & Static Release Build
```bash
# Live dev server (serves both / and /goose-creek-3d)
cd ~/personal-website
dx serve --platform web

# Build unified release bundle into dist/
./build.sh
```

## Mirroring `cadillion.com` & `coltondillion.com`
Deploy `dist/` to Cloudflare Pages, Vercel, Netlify, S3/CloudFront, or Caddy/Nginx and attach **both** `cadillion.com` and `coltondillion.com` to the same static deployment. `build.sh` writes both `dist/goose-creek-3d/index.html` and `dist/404.html` so direct deep links to `/goose-creek-3d` work on every static host.
