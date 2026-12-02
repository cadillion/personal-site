# Goose Creek — Interactive 3D Property Planner

Interactive 3D digital twin, modification playground, automated Bill of Materials (BOM), and Git-backed design version control for **Goose Creek, Casper, WY** (20.0 acres, `RAM` zoning).

Built 100% in **Rust** with **Dioxus 0.6 (WASM)** and **pure-Rust WebGL2 (`glow` + `glam` + `zune-jpeg`)**, configured for subpath deployment at `cadillion.com/goose-creek-3d` (mirrored at `coltondillion.com/goose-creek-3d`).

## Real Geospatial Data Included
Regenerate or refine anytime with `python3 scripts/fetch_gis.py`:
- **Official Parcel Boundary:** Natrona County Ownership FeatureServer (20.0 acres, 963 ft × 1,384 ft following Goose Creek along the north edge).
- **Local & Regional Elevation (USGS 3DEP):** 97×97 local terrain mesh (5,243–5,339 ft, 96.1 ft natural relief) + 65×65 regional horizon mesh (±12 km capturing Casper Mountain's 3,248 ft rise for true sightlines).
- **Aerial Orthoimagery:** 1024×1024 Esri World Imagery aligned 1:1 with the local DEM and existing building centroids (`2008 Log Home` + `40×60 Workshop`).

## Planned Property Modifications
All modifications are defined as clean, merge-friendly TOML files under `design/`:
- `design/base_property.toml` — Existing 2008 custom log home (walk-out lower level, main level, loft, interior partitions, wrap-around deck) + 40×60 detached workshop.
- `design/mods/solarium.toml` — Wrap-around deck → passive-solar glazed solarium conversion.
- `design/mods/greenhouse.toml` — Passive-solar / walipini-hybrid earth-bermed greenhouse.
- `design/mods/roundpen.toml` — 60-ft equestrian/livestock roundpen with arena sand footing.
- `design/mods/rabbit_den.toml` — Subterranean earth-sheltered rabbit den (inspect via **Underground / Cutaway** X-ray mode).
- `design/mods/agrisolar_pool.toml` — Permaculture self-cleaning natural swimming pool + elevated bifacial agrisolar PV shade canopy (live Casper kWh/yr estimate).
- `design/mods/jungle_gym.toml` — Outdoor jungle gym (adult calisthenics workout rig + child cedar play fort & swing beam).
- `design/mods/prairie_bunds.toml` — High-prairie re-greening half-moon contour earthwork bunds auto-aligned to real USGS terrain contours + interactive click-to-place bund tool.

## Automated BOM & Git Fork/Merge Workflow
- **Automated BOM:** Live parametric material, earthwork, solar yield, and runoff capture calculations with CSV & JSON export (`BOM` button in top bar).
- **Git Design History:** Edit `design/*.toml` on real git branches (`git checkout -b ...` / `git merge`), or fork, commit, diff (with BOM deltas), and 3-way merge branches interactively inside the web playground (`Git Fork / Merge` drawer), then download the merged TOML bundle to commit back into the repo.

## Task Tracking (`beads`)
Feature goals and milestones are tracked via `bd` (beads):
```bash
bd list
bd ready
```

## Local Development & Subpath Deployment
```bash
# Run local dev server (served at http://localhost:8080/goose-creek-3d/)
dx serve --platform web

# Build static release bundle for cadillion.com/goose-creek-3d & coltondillion.com/goose-creek-3d
./scripts/build_subpath.sh
```
Mount the generated `target/dx/goose-creek-3d/release/web/public/` directory at `/goose-creek-3d/` on your static host (Cloudflare Pages, Nginx, Caddy, S3/CloudFront, etc.) with both `cadillion.com` and `coltondillion.com` pointing to the same static deployment.
