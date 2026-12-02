use glam::{Vec2, Vec3};
use serde::Deserialize;

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct DemGrid {
    pub grid_n: usize,
    pub half_size_m: f32,
    pub center_lat: f64,
    pub center_lon: f64,
    pub min_m: f32,
    pub max_m: f32,
    pub heights_m: Vec<f32>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct GisBundle {
    pub address: String,
    pub apn: String,
    pub zoning: String,
    pub center_lat: f64,
    pub center_lon: f64,
    pub parcel_width_m: f32,
    pub parcel_depth_m: f32,
    pub parcel_polygon_m: Vec<[f32; 2]>,
    pub dem_local: DemGrid,
    pub dem_regional: DemGrid,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TerrainData {
    pub gis: GisBundle,
    /// Reference datum (meters ASL) subtracted from raw heights so local Y=0 sits at lowest point of parcel.
    pub datum_m: f32,
}

impl TerrainData {
    pub fn from_json_str(json: &str) -> Result<Self, String> {
        let gis: GisBundle =
            serde_json::from_str(json).map_err(|e| format!("Invalid GIS JSON: {e}"))?;
        let datum_m = gis.dem_local.min_m;
        Ok(Self { gis, datum_m })
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn load_embedded() -> Self {
        Self::from_json_str(include_str!("../data/goose_creek_gis.json"))
            .expect("valid data/goose_creek_gis.json")
    }

    /// Sample local-datum Y elevation (meters above parcel min_m) at local (x, z) meters.
    pub fn height_at(&self, x: f32, z: f32) -> f32 {
        self.raw_elevation_m(x, z) - self.datum_m
    }

    /// Raw elevation in meters above sea level (USGS 3DEP).
    pub fn raw_elevation_m(&self, x: f32, z: f32) -> f32 {
        let hs = self.gis.dem_local.half_size_m;
        if x.abs() <= hs && z.abs() <= hs {
            Self::sample_grid(&self.gis.dem_local, x, z)
        } else {
            Self::sample_grid(&self.gis.dem_regional, x, z)
        }
    }

    fn sample_grid(dem: &DemGrid, x: f32, z: f32) -> f32 {
        let n = dem.grid_n;
        let hs = dem.half_size_m;
        let u = ((x + hs) / (2.0 * hs) * (n - 1) as f32).clamp(0.0, (n - 1) as f32 - 0.001);
        let v = ((z + hs) / (2.0 * hs) * (n - 1) as f32).clamp(0.0, (n - 1) as f32 - 0.001);
        let ix = u as usize;
        let iz = v as usize;
        let fx = u - ix as f32;
        let fz = v - iz as f32;

        let h00 = dem.heights_m[iz * n + ix];
        let h10 = dem.heights_m[iz * n + ix + 1];
        let h01 = dem.heights_m[(iz + 1) * n + ix];
        let h11 = dem.heights_m[(iz + 1) * n + ix + 1];

        let top = h00 * (1.0 - fx) + h10 * fx;
        let bot = h01 * (1.0 - fx) + h11 * fx;
        top * (1.0 - fz) + bot * fz
    }

    /// Terrain surface normal at (x, z).
    pub fn normal_at(&self, x: f32, z: f32) -> Vec3 {
        let eps = 2.0;
        let hx = (self.height_at(x + eps, z) - self.height_at(x - eps, z)) / (2.0 * eps);
        let hz = (self.height_at(x, z + eps) - self.height_at(x, z - eps)) / (2.0 * eps);
        Vec3::new(-hx, 1.0, -hz).normalize()
    }

    /// Horizontal uphill gradient vector (dx, dz) pointing uphill in XZ plane.
    pub fn uphill_dir(&self, x: f32, z: f32) -> Vec2 {
        let eps = 3.0;
        let hx = (self.height_at(x + eps, z) - self.height_at(x - eps, z)) / (2.0 * eps);
        let hz = (self.height_at(x, z + eps) - self.height_at(x, z - eps)) / (2.0 * eps);
        let g = Vec2::new(hx, hz);
        if g.length_squared() < 1e-6 {
            Vec2::new(0.0, 1.0) // default south uphill
        } else {
            g.normalize()
        }
    }

    /// Slope angle in degrees at (x, z).
    #[allow(dead_code)]
    pub fn slope_deg(&self, x: f32, z: f32) -> f32 {
        let eps = 2.5;
        let hx = (self.height_at(x + eps, z) - self.height_at(x - eps, z)) / (2.0 * eps);
        let hz = (self.height_at(x, z + eps) - self.height_at(x, z - eps)) / (2.0 * eps);
        (hx * hx + hz * hz).sqrt().atan().to_degrees()
    }

    /// March a 3D ray against the local terrain heightfield and return hit point if any.
    pub fn raycast(&self, origin: Vec3, dir: Vec3) -> Option<Vec3> {
        let d = dir.normalize();
        let mut t = 1.0_f32;
        let max_t = 1400.0;
        let step = 2.5;
        let mut prev_diff = {
            let p = origin + d * t;
            p.y - self.height_at(p.x, p.z)
        };
        while t < max_t {
            t += step;
            let p = origin + d * t;
            let diff = p.y - self.height_at(p.x, p.z);
            if diff <= 0.0 && prev_diff > 0.0 {
                // Binary refine
                let mut lo = t - step;
                let mut hi = t;
                for _ in 0..8 {
                    let mid = 0.5 * (lo + hi);
                    let pm = origin + d * mid;
                    if pm.y - self.height_at(pm.x, pm.z) > 0.0 {
                        lo = mid;
                    } else {
                        hi = mid;
                    }
                }
                let hit = origin + d * (0.5 * (lo + hi));
                let hs = self.gis.dem_local.half_size_m;
                if hit.x.abs() <= hs && hit.z.abs() <= hs {
                    return Some(Vec3::new(hit.x, self.height_at(hit.x, hit.z), hit.z));
                }
                return None;
            }
            prev_diff = diff;
        }
        None
    }

    /// Check if point (x, z) lies inside the official Natrona County parcel polygon.
    #[allow(dead_code)]
    pub fn is_inside_parcel(&self, x: f32, z: f32) -> bool {
        let poly = &self.gis.parcel_polygon_m;
        if poly.len() < 3 {
            return true;
        }
        let mut inside = false;
        let mut j = poly.len() - 1;
        for i in 0..poly.len() {
            let (xi, zi) = (poly[i][0], poly[i][1]);
            let (xj, zj) = (poly[j][0], poly[j][1]);
            let intersect = ((zi > z) != (zj > z))
                && (x < (xj - xi) * (z - zi) / ((zj - zi).abs().max(1e-6) * (zj - zi).signum()) + xi);
            if intersect {
                inside = !inside;
            }
            j = i;
        }
        inside
    }
}
