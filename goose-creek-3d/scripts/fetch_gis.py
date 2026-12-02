#!/usr/bin/env python3
"""
Fetch geospatial data for Goose Creek, Casper, WY (pass PARCEL_GEOCODE env var).
Uses:
  1. Official Natrona County Ownership FeatureServer (parcel polygon + metadata)
  2. USGS 3DEP 3DEPElevation ImageServer (float32 DEM for local 20-acre site + Casper Mountain context)
  3. Esri World Imagery MapServer (1024x1024 aerial orthoimagery aligned to exact DEM bbox)
  4. OpenStreetMap Overpass API (nearby roads & mapped buildings)
Outputs compact data/goose_creek_gis.json and assets/aerial_ortho.jpg.
"""
import json
import math
import os
import struct
import urllib.parse
import urllib.request
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DATA_DIR = ROOT / "data"
ASSETS_DIR = ROOT / "assets"
DATA_DIR.mkdir(parents=True, exist_ok=True)
ASSETS_DIR.mkdir(parents=True, exist_ok=True)

HEADERS = {"User-Agent": "GooseCreek3D/0.1 (cadillion.com property planner)"}
NATRONA_PARCELS_URL = (
    "https://services.arcgis.com/sF6mYFdZFl3Y1kjj/arcgis/rest/services/"
    "Natrona_County_Ownership_Data/FeatureServer/0/query"
)


def fetch_json(url: str, timeout: int = 25):
    req = urllib.request.Request(url, headers=HEADERS)
    with urllib.request.urlopen(req, timeout=timeout) as resp:
        return json.loads(resp.read().decode("utf-8"))


def fetch_bytes(url: str, timeout: int = 35) -> bytes:
    req = urllib.request.Request(url, headers=HEADERS)
    with urllib.request.urlopen(req, timeout=timeout) as resp:
        return resp.read()


def fetch_exact_parcel():
    geocode = os.environ.get("PARCEL_GEOCODE", "").strip()
    if not geocode:
        raise RuntimeError("Set PARCEL_GEOCODE environment variable before running fetch_gis.py")
    print("[1/4] Querying Natrona County Ownership FeatureServer...")
    where = f"GEOCODE='{geocode}'"
    params = urllib.parse.urlencode({
        "where": where,
        "outFields": "*",
        "outSR": "4326",
        "returnGeometry": "true",
        "f": "geojson",
    })
    gj = fetch_json(f"{NATRONA_PARCELS_URL}?{params}")
    feats = gj.get("features", [])
    if feats:
        return feats[0]
    raise RuntimeError("Could not find parcel in Natrona County FeatureServer!")


def parse_float32_tiff(data: bytes):
    """Pure-Python parser for strip OR tiled uncompressed/deflate float32 GeoTIFFs."""
    if len(data) < 8:
        return None
    endian = "<" if data[:2] == b"II" else ">" if data[:2] == b"MM" else None
    if not endian:
        return None
    magic, ifd_offset = struct.unpack(f"{endian}HI", data[2:8])
    if magic != 42:
        return None

    num_entries = struct.unpack(f"{endian}H", data[ifd_offset:ifd_offset + 2])[0]
    tags = {}
    type_sizes = {1: 1, 2: 1, 3: 2, 4: 4, 5: 8, 6: 1, 7: 1, 8: 2, 9: 4, 10: 8, 11: 4, 12: 8}
    type_fmts = {1: "B", 3: "H", 4: "I", 11: "f", 12: "d"}

    for i in range(num_entries):
        off = ifd_offset + 2 + i * 12
        tag, ftype, count, val_off = struct.unpack(f"{endian}HHII", data[off:off + 12])
        tsize = type_sizes.get(ftype, 1)
        total = tsize * count
        raw_val = data[off + 8:off + 8 + total] if total <= 4 else data[val_off:val_off + total]
        if ftype in type_fmts:
            vals = struct.unpack(f"{endian}{count}{type_fmts[ftype]}", raw_val)
            tags[tag] = vals if count > 1 else vals[0]

    width = tags[256]
    height = tags[257]
    compression = tags.get(259, 1)

    def decompress(chunk: bytes) -> bytes:
        if compression == 1:
            return chunk
        if compression in (8, 32946):
            return zlib.decompress(chunk)
        raise ValueError(f"Unsupported TIFF compression {compression}")

    if 273 in tags:  # Strip-based
        offsets = tags[273]
        counts = tags[279]
        if isinstance(offsets, int):
            offsets, counts = (offsets,), (counts,)
        buf = bytearray()
        for o, c in zip(offsets, counts):
            buf.extend(decompress(data[o:o + c]))
        return width, height, list(struct.unpack(f"{endian}{width*height}f", buf))

    if 324 in tags:  # Tile-based
        tw = tags[322]
        th = tags[323]
        offsets = tags[324]
        counts = tags[325]
        if isinstance(offsets, int):
            offsets, counts = (offsets,), (counts,)
        tiles_across = (width + tw - 1) // tw
        tiles_down = (height + th - 1) // th
        out = [0.0] * (width * height)
        for ty in range(tiles_down):
            for tx in range(tiles_across):
                idx = ty * tiles_across + tx
                tile_bytes = decompress(data[offsets[idx]:offsets[idx] + counts[idx]])
                tile_vals = struct.unpack(f"{endian}{tw*th}f", tile_bytes)
                for py in range(th):
                    gy = ty * th + py
                    if gy >= height:
                        break
                    for px in range(tw):
                        gx = tx * tw + px
                        if gx >= width:
                            break
                        out[gy * width + gx] = tile_vals[py * tw + px]
        return width, height, out

    return None


def fetch_elevation_grid(center_lat: float, center_lon: float, half_size_m: float, grid_n: int, label: str):
    print(f"[2/4] Fetching USGS 3DEP DEM ({label}: {grid_n}x{grid_n}, +/-{half_size_m}m)...")
    m_per_deg_lat = 111320.0
    m_per_deg_lon = 111320.0 * math.cos(math.radians(center_lat))
    dlat = half_size_m / m_per_deg_lat
    dlon = half_size_m / m_per_deg_lon
    xmin, xmax = center_lon - dlon, center_lon + dlon
    ymin, ymax = center_lat - dlat, center_lat + dlat

    url = (
        "https://elevation.nationalmap.gov/arcgis/rest/services/3DEPElevation/ImageServer/exportImage?"
        + urllib.parse.urlencode({
            "bbox": f"{xmin},{ymin},{xmax},{ymax}",
            "bboxSR": "4326",
            "size": f"{grid_n},{grid_n}",
            "imageSR": "4326",
            "format": "tiff",
            "pixelType": "F32",
            "interpolation": "RSP_BilinearInterpolation",
            "f": "image",
        })
    )
    raw = fetch_bytes(url, timeout=35)
    parsed = parse_float32_tiff(raw)
    if not parsed:
        raise RuntimeError(f"Failed to parse TIFF for {label}")
    w, h, elevs = parsed
    # Replace NaNs/NoData if any
    valid = [v for v in elevs if math.isfinite(v) and -500.0 < v < 9000.0]
    fallback = sum(valid) / len(valid)
    elevs = [v if (math.isfinite(v) and -500.0 < v < 9000.0) else fallback for v in elevs]
    mn, mx = min(elevs), max(elevs)
    print(f"  Parsed {w}x{h} real USGS 3DEP heights: min={mn:.2f}m ({mn*3.28084:.1f}ft), max={mx:.2f}m ({mx*3.28084:.1f}ft), relief={(mx-mn)*3.28084:.1f}ft")
    return {
        "grid_n": w,
        "half_size_m": half_size_m,
        "center_lat": center_lat,
        "center_lon": center_lon,
        "bbox": [xmin, ymin, xmax, ymax],
        "min_m": round(mn, 3),
        "max_m": round(mx, 3),
        "heights_m": [round(v, 2) for v in elevs],
    }


def fetch_aerial_imagery(center_lat: float, center_lon: float, half_size_m: float):
    print(f"[3/4] Fetching 1024x1024 Esri World Imagery (+/-{half_size_m}m)...")
    m_per_deg_lat = 111320.0
    m_per_deg_lon = 111320.0 * math.cos(math.radians(center_lat))
    dlat = half_size_m / m_per_deg_lat
    dlon = half_size_m / m_per_deg_lon
    xmin, xmax = center_lon - dlon, center_lon + dlon
    ymin, ymax = center_lat - dlat, center_lat + dlat

    url = (
        "https://server.arcgisonline.com/ArcGIS/rest/services/World_Imagery/MapServer/export?"
        + urllib.parse.urlencode({
            "bbox": f"{xmin},{ymin},{xmax},{ymax}",
            "bboxSR": "4326",
            "size": "1024,1024",
            "imageSR": "4326",
            "format": "jpg",
            "f": "image",
        })
    )
    img = fetch_bytes(url, timeout=35)
    out_path = ASSETS_DIR / "aerial_ortho.jpg"
    out_path.write_bytes(img)
    print(f"  Saved {len(img)} bytes -> {out_path}")
    return True


def fetch_osm_features(center_lat: float, center_lon: float, half_size_m: float = 350.0):
    print("[4/4] Fetching OSM roads & buildings near Goose Creek...")
    m_per_deg_lat = 111320.0
    m_per_deg_lon = 111320.0 * math.cos(math.radians(center_lat))
    dlat = half_size_m / m_per_deg_lat
    dlon = half_size_m / m_per_deg_lon
    bbox = f"{center_lat - dlat},{center_lon - dlon},{center_lat + dlat},{center_lon + dlon}"
    query = f"[out:json][timeout:15];(way[highway]({bbox});way[building]({bbox}););out body;>;out skel qt;"
    try:
        req = urllib.request.Request(
            "https://overpass-api.de/api/interpreter",
            data=urllib.parse.urlencode({"data": query}).encode("utf-8"),
            headers=HEADERS,
        )
        with urllib.request.urlopen(req, timeout=20) as resp:
            osm = json.loads(resp.read().decode("utf-8"))
        nodes = {el["id"]: (el["lat"], el["lon"]) for el in osm.get("elements", []) if el["type"] == "node"}
        ways = []
        for el in osm.get("elements", []):
            if el["type"] == "way":
                pts = [nodes[nid] for nid in el.get("nodes", []) if nid in nodes]
                ways.append({"id": el["id"], "tags": el.get("tags", {}), "coords": pts})
        print(f"  Found {len(ways)} OSM ways")
        return ways
    except Exception as e:
        print(f"  OSM Overpass skipped ({e})")
        return []


def project_ring_to_local_m(ring, center_lat: float, center_lon: float):
    """Project WGS84 [lon, lat] ring into local meters (x=East, z=South so -z=North)."""
    m_per_deg_lat = 111320.0
    m_per_deg_lon = 111320.0 * math.cos(math.radians(center_lat))
    pts = []
    for lon, lat in ring:
        x = (lon - center_lon) * m_per_deg_lon
        z = -(lat - center_lat) * m_per_deg_lat  # +x East, -z North (standard WebGL right-handed Y-up)
        pts.append([round(x, 2), round(z, 2)])
    return pts


def main():
    parcel_feat = fetch_exact_parcel()
    geom = parcel_feat["geometry"]
    ring = geom["coordinates"][0] if geom["type"] == "Polygon" else geom["coordinates"][0][0]
    lons = [p[0] for p in ring]
    lats = [p[1] for p in ring]
    center_lat = (min(lats) + max(lats)) / 2.0
    center_lon = (min(lons) + max(lons)) / 2.0

    local_parcel = project_ring_to_local_m(ring, center_lat, center_lon)
    xs = [p[0] for p in local_parcel]
    zs = [p[1] for p in local_parcel]
    width_m = max(xs) - min(xs)
    depth_m = max(zs) - min(zs)
    print(f"  Parcel centroid: lat={center_lat:.6f}, lon={center_lon:.6f}")
    print(f"  Parcel local extent: {width_m:.1f}m E-W x {depth_m:.1f}m N-S ({width_m*3.28084:.0f}ft x {depth_m*3.28084:.0f}ft)")

    # Local DEM covers parcel + comfortable buffer
    half_local = max(width_m, depth_m) * 0.65
    half_local = max(half_local, 240.0)
    dem_local = fetch_elevation_grid(center_lat, center_lon, half_size_m=round(half_local, 1), grid_n=97, label="local")
    # Regional DEM covers +/- 12km to capture Casper Mountain ridge to the west/southwest!
    dem_regional = fetch_elevation_grid(center_lat, center_lon, half_size_m=12000.0, grid_n=65, label="regional")
    has_aerial = fetch_aerial_imagery(center_lat, center_lon, half_size_m=round(half_local, 1))
    osm_ways = fetch_osm_features(center_lat, center_lon, half_size_m=round(half_local, 1))

    # Project OSM roads to local meters
    m_per_deg_lat = 111320.0
    m_per_deg_lon = 111320.0 * math.cos(math.radians(center_lat))
    roads_local = []
    for w in osm_ways:
        if "highway" in w["tags"]:
            pts = [
                [round((lon - center_lon) * m_per_deg_lon, 2), round(-(lat - center_lat) * m_per_deg_lat, 2)]
                for lat, lon in w["coords"]
            ]
            roads_local.append({
                "name": w["tags"].get("name", w["tags"].get("highway", "road")),
                "highway": w["tags"].get("highway", ""),
                "points": pts,
            })

    # Clean non-PII parcel metadata
    bundle = {
        "address": "Goose Creek, Casper, WY",
        "apn": "goose-creek",
        "zoning": "RAM (Residential Agricultural-Mountain)",
        "center_lat": round(center_lat, 6),
        "center_lon": round(center_lon, 6),
        "parcel_width_m": round(width_m, 2),
        "parcel_depth_m": round(depth_m, 2),
        "parcel_polygon_m": local_parcel,
        "dem_local": dem_local,
        "dem_regional": dem_regional,
        "roads_local": roads_local,
        "has_aerial": has_aerial,
    }
    out_json = DATA_DIR / "goose_creek_gis.json"
    out_json.write_text(json.dumps(bundle))
    print(f"\nDone! Wrote compact real GIS bundle ({out_json.stat().st_size:,} bytes) -> {out_json}")


if __name__ == "__main__":
    main()
