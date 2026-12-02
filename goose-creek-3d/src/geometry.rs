use crate::model::{EntityId, PropertyDesign};
use crate::terrain::TerrainData;
use glam::{Mat4, Quat, Vec3};
use std::f32::consts::PI;

/// Interleaved vertex for our pure-Rust WebGL2 renderer:
/// pos(3) + normal(3) + uv(2) + color(4) + mat_flag(1) = 13 floats (52 bytes)
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Vertex {
    pub pos: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
    pub color: [f32; 4],
    /// Material flag:
    /// 0.0 = opaque architecture/wood/metal/earth
    /// 1.0 = local DEM terrain (drapes aerial ortho + contours + cutaway fade)
    /// 2.0 = regional Casper Mountain horizon terrain
    /// 3.0 = translucent glazing / water / solar glass
    /// 4.0 = subterranean / interior element (always visible in cutaway mode)
    /// 5.0 = unlit overlay / parcel boundary / measurement / selection highlight
    pub mat_flag: f32,
}

#[derive(Clone, Debug)]
pub struct PickBox {
    pub entity: EntityId,
    pub min: Vec3,
    pub max: Vec3,
}

#[derive(Clone, Debug)]
pub struct SceneGeometry {
    pub opaque_verts: Vec<Vertex>,
    pub opaque_indices: Vec<u32>,
    pub transparent_verts: Vec<Vertex>,
    pub transparent_indices: Vec<u32>,
    pub pick_boxes: Vec<PickBox>,
}

impl SceneGeometry {
    pub fn new() -> Self {
        Self {
            opaque_verts: Vec::with_capacity(40_000),
            opaque_indices: Vec::with_capacity(120_000),
            transparent_verts: Vec::with_capacity(8_000),
            transparent_indices: Vec::with_capacity(24_000),
            pick_boxes: Vec::new(),
        }
    }

    pub fn push_tri(&mut self, a: Vertex, b: Vertex, c: Vertex, transparent: bool) {
        let (verts, idx) = if transparent {
            (&mut self.transparent_verts, &mut self.transparent_indices)
        } else {
            (&mut self.opaque_verts, &mut self.opaque_indices)
        };
        let base = verts.len() as u32;
        verts.push(a);
        verts.push(b);
        verts.push(c);
        idx.push(base);
        idx.push(base + 1);
        idx.push(base + 2);
    }

    pub fn push_quad(&mut self, a: Vertex, b: Vertex, c: Vertex, d: Vertex, transparent: bool) {
        let (verts, idx) = if transparent {
            (&mut self.transparent_verts, &mut self.transparent_indices)
        } else {
            (&mut self.opaque_verts, &mut self.opaque_indices)
        };
        let base = verts.len() as u32;
        verts.push(a);
        verts.push(b);
        verts.push(c);
        verts.push(d);
        idx.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    /// Push a transformed axis-aligned box centered at local `center` with extents `size`.
    pub fn push_box(
        &mut self,
        xform: Mat4,
        center: Vec3,
        size: Vec3,
        color: [f32; 4],
        mat_flag: f32,
        transparent: bool,
    ) {
        let hx = size.x * 0.5;
        let hy = size.y * 0.5;
        let hz = size.z * 0.5;
        let faces: [([Vec3; 4], Vec3); 6] = [
            // +Y top
            (
                [
                    Vec3::new(-hx, hy, hz),
                    Vec3::new(hx, hy, hz),
                    Vec3::new(hx, hy, -hz),
                    Vec3::new(-hx, hy, -hz),
                ],
                Vec3::Y,
            ),
            // -Y bottom
            (
                [
                    Vec3::new(-hx, -hy, -hz),
                    Vec3::new(hx, -hy, -hz),
                    Vec3::new(hx, -hy, hz),
                    Vec3::new(-hx, -hy, hz),
                ],
                Vec3::NEG_Y,
            ),
            // +X right
            (
                [
                    Vec3::new(hx, -hy, hz),
                    Vec3::new(hx, -hy, -hz),
                    Vec3::new(hx, hy, -hz),
                    Vec3::new(hx, hy, hz),
                ],
                Vec3::X,
            ),
            // -X left
            (
                [
                    Vec3::new(-hx, -hy, -hz),
                    Vec3::new(-hx, -hy, hz),
                    Vec3::new(-hx, hy, hz),
                    Vec3::new(-hx, hy, -hz),
                ],
                Vec3::NEG_X,
            ),
            // +Z front
            (
                [
                    Vec3::new(-hx, -hy, hz),
                    Vec3::new(hx, -hy, hz),
                    Vec3::new(hx, hy, hz),
                    Vec3::new(-hx, hy, hz),
                ],
                Vec3::Z,
            ),
            // -Z back
            (
                [
                    Vec3::new(hx, -hy, -hz),
                    Vec3::new(-hx, -hy, -hz),
                    Vec3::new(-hx, hy, -hz),
                    Vec3::new(hx, hy, -hz),
                ],
                Vec3::NEG_Z,
            ),
        ];

        for (corners, n) in faces {
            let wn = xform.transform_vector3(n).normalize_or_zero();
            let v = corners.map(|c| {
                let wp = xform.transform_point3(center + c);
                Vertex {
                    pos: wp.to_array(),
                    normal: wn.to_array(),
                    uv: [0.0, 0.0],
                    color,
                    mat_flag,
                }
            });
            self.push_quad(v[0], v[1], v[2], v[3], transparent);
        }
    }

    /// Push a gable roof aligned along local X (length) with span along local Z (width).
    pub fn push_gable_roof(
        &mut self,
        xform: Mat4,
        base_y: f32,
        length: f32,
        width: f32,
        rise: f32,
        overhang: f32,
        roof_color: [f32; 4],
        gable_color: [f32; 4],
    ) {
        let hx = length * 0.5 + overhang;
        let hz = width * 0.5 + overhang;
        let gx = length * 0.5;
        let gz = width * 0.5;

        // North slope (-Z)
        let n_north = Vec3::new(0.0, hz, -rise).normalize();
        let wn_north = xform.transform_vector3(n_north).normalize();
        let p = [
            Vec3::new(-hx, base_y, -hz),
            Vec3::new(hx, base_y, -hz),
            Vec3::new(hx, base_y + rise, 0.0),
            Vec3::new(-hx, base_y + rise, 0.0),
        ]
        .map(|pt| Vertex {
            pos: xform.transform_point3(pt).to_array(),
            normal: wn_north.to_array(),
            uv: [0.0, 0.0],
            color: roof_color,
            mat_flag: 0.0,
        });
        self.push_quad(p[0], p[1], p[2], p[3], false);

        // South slope (+Z)
        let n_south = Vec3::new(0.0, hz, rise).normalize();
        let wn_south = xform.transform_vector3(n_south).normalize();
        let ps = [
            Vec3::new(hx, base_y, hz),
            Vec3::new(-hx, base_y, hz),
            Vec3::new(-hx, base_y + rise, 0.0),
            Vec3::new(hx, base_y + rise, 0.0),
        ]
        .map(|pt| Vertex {
            pos: xform.transform_point3(pt).to_array(),
            normal: wn_south.to_array(),
            uv: [0.0, 0.0],
            color: roof_color,
            mat_flag: 0.0,
        });
        self.push_quad(ps[0], ps[1], ps[2], ps[3], false);

        // East & West gable triangles
        for sign in [-1.0_f32, 1.0_f32] {
            let wn = xform.transform_vector3(Vec3::new(sign, 0.0, 0.0)).normalize();
            let a = xform.transform_point3(Vec3::new(sign * gx, base_y, -gz));
            let b = xform.transform_point3(Vec3::new(sign * gx, base_y, gz));
            let c = xform.transform_point3(Vec3::new(sign * gx, base_y + rise, 0.0));
            let va = Vertex { pos: a.to_array(), normal: wn.to_array(), uv: [0.0, 0.0], color: gable_color, mat_flag: 0.0 };
            let vb = Vertex { pos: b.to_array(), normal: wn.to_array(), uv: [0.0, 0.0], color: gable_color, mat_flag: 0.0 };
            let vc = Vertex { pos: c.to_array(), normal: wn.to_array(), uv: [0.0, 0.0], color: gable_color, mat_flag: 0.0 };
            if sign > 0.0 {
                self.push_tri(vb, va, vc, false);
            } else {
                self.push_tri(va, vb, vc, false);
            }
        }
    }

    pub fn push_cylinder(
        &mut self,
        center_bottom: Vec3,
        radius: f32,
        height: f32,
        segments: usize,
        color: [f32; 4],
        mat_flag: f32,
        transparent: bool,
    ) {
        for i in 0..segments {
            let a0 = (i as f32 / segments as f32) * 2.0 * PI;
            let a1 = ((i + 1) as f32 / segments as f32) * 2.0 * PI;
            let (c0, s0) = (a0.cos(), a0.sin());
            let (c1, s1) = (a1.cos(), a1.sin());
            let p00 = center_bottom + Vec3::new(c0 * radius, 0.0, s0 * radius);
            let p10 = center_bottom + Vec3::new(c1 * radius, 0.0, s1 * radius);
            let p11 = p10 + Vec3::new(0.0, height, 0.0);
            let p01 = p00 + Vec3::new(0.0, height, 0.0);
            let n0 = [c0, 0.0, s0];
            let n1 = [c1, 0.0, s1];
            self.push_quad(
                Vertex { pos: p00.to_array(), normal: n0, uv: [0.0, 0.0], color, mat_flag },
                Vertex { pos: p10.to_array(), normal: n1, uv: [0.0, 0.0], color, mat_flag },
                Vertex { pos: p11.to_array(), normal: n1, uv: [0.0, 0.0], color, mat_flag },
                Vertex { pos: p01.to_array(), normal: n0, uv: [0.0, 0.0], color, mat_flag },
                transparent,
            );
            // Top cap
            let top_c = center_bottom + Vec3::new(0.0, height, 0.0);
            self.push_tri(
                Vertex { pos: top_c.to_array(), normal: [0.0, 1.0, 0.0], uv: [0.0, 0.0], color, mat_flag },
                Vertex { pos: p01.to_array(), normal: [0.0, 1.0, 0.0], uv: [0.0, 0.0], color, mat_flag },
                Vertex { pos: p11.to_array(), normal: [0.0, 1.0, 0.0], uv: [0.0, 0.0], color, mat_flag },
                transparent,
            );
        }
    }

    pub fn push_beam(&mut self, a: Vec3, b: Vec3, thickness: f32, color: [f32; 4], mat_flag: f32) {
        let delta = b - a;
        let len = delta.length();
        if len < 1e-4 {
            return;
        }
        let dir = delta / len;
        let up = if dir.y.abs() > 0.95 { Vec3::X } else { Vec3::Y };
        let right = dir.cross(up).normalize();
        let true_up = right.cross(dir).normalize();
        let mid = (a + b) * 0.5;
        let rot = Mat4::from_cols(
            right.extend(0.0),
            true_up.extend(0.0),
            dir.extend(0.0),
            mid.extend(1.0),
        );
        self.push_box(rot, Vec3::ZERO, Vec3::new(thickness, thickness, len), color, mat_flag, false);
    }

    pub fn add_pick_box(&mut self, entity: EntityId, center: Vec3, half_extents: Vec3) {
        self.pick_boxes.push(PickBox {
            entity,
            min: center - half_extents,
            max: center + half_extents,
        });
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SceneBuildOptions {
    pub cutaway_mode: bool,
    pub show_parcel_boundary: bool,
    pub show_regional_mountains: bool,
    pub selected: Option<EntityId>,
    pub measure_points: [Option<Vec3>; 2],
}

/// Build the complete 3D property scene from real USGS 3DEP terrain + declarative `PropertyDesign`.
pub fn build_scene(
    terrain: &TerrainData,
    design: &PropertyDesign,
    opts: SceneBuildOptions,
) -> SceneGeometry {
    let mut g = SceneGeometry::new();

    build_local_terrain(&mut g, terrain, design, opts.cutaway_mode);
    if opts.show_regional_mountains {
        build_regional_horizon(&mut g, terrain);
    }
    if opts.show_parcel_boundary {
        build_parcel_boundary(&mut g, terrain);
    }

    build_house_and_solarium(&mut g, terrain, design, opts.cutaway_mode, opts.selected);
    build_shop(&mut g, terrain, design, opts.cutaway_mode, opts.selected);

    if design.greenhouse.enabled {
        build_greenhouse(&mut g, terrain, design, opts.cutaway_mode, opts.selected);
    }
    if design.roundpen.enabled {
        build_roundpen(&mut g, terrain, design, opts.selected);
    }
    if design.rabbit_den.enabled {
        build_rabbit_den(&mut g, terrain, design, opts.cutaway_mode, opts.selected);
    }
    if design.agrisolar_pool.enabled {
        build_agrisolar_pool(&mut g, terrain, design, opts.selected);
    }
    if design.jungle_gym.enabled {
        build_jungle_gym(&mut g, terrain, design, opts.selected);
    }
    if design.prairie_bunds.enabled {
        build_prairie_bunds(&mut g, terrain, design, opts.selected);
    }

    build_measurement_overlay(&mut g, opts.measure_points);

    g
}

fn build_local_terrain(
    g: &mut SceneGeometry,
    terrain: &TerrainData,
    design: &PropertyDesign,
    cutaway_mode: bool,
) {
    let dem = &terrain.gis.dem_local;
    let n = dem.grid_n;
    let hs = dem.half_size_m;
    let step = (2.0 * hs) / (n - 1) as f32;

    // Precompute vertices with real elevation + bund re-greening moisture tint
    let base_idx = if cutaway_mode {
        g.transparent_verts.len() as u32
    } else {
        g.opaque_verts.len() as u32
    };

    for iz in 0..n {
        let z = -hs + iz as f32 * step;
        let v_uv = iz as f32 / (n - 1) as f32;
        for ix in 0..n {
            let x = -hs + ix as f32 * step;
            let u_uv = ix as f32 / (n - 1) as f32;
            let y = dem.heights_m[iz * n + ix] - terrain.datum_m;
            let normal = terrain.normal_at(x, z);

            // Compute re-greening moisture plume factor from active prairie bunds
            let mut greening = 0.0_f32;
            if design.prairie_bunds.enabled && design.prairie_bunds.show_moisture_plumes {
                for b in &design.prairie_bunds.bunds {
                    let dx = x - b.x;
                    let dz = z - b.z;
                    // Plume spreads inside basin and downhill (north, -z)
                    let dist = (dx * dx + (dz + b.radius_m * 0.65).powi(2)).sqrt();
                    let influence = (1.0 - dist / (b.radius_m * 2.1)).clamp(0.0, 1.0);
                    greening = greening.max(influence);
                }
            }

            let alpha = if cutaway_mode { 0.42 } else { 1.0 };
            // Encode greening strength in vertex color RGB tint (white = pure aerial, emerald boost = re-greened)
            let col = [
                1.0 - greening * 0.32,
                1.0 + greening * 0.25,
                1.0 - greening * 0.28,
                alpha,
            ];
            let vert = Vertex {
                pos: [x, y, z],
                normal: normal.to_array(),
                uv: [u_uv, v_uv],
                color: col,
                mat_flag: 1.0,
            };
            if cutaway_mode {
                g.transparent_verts.push(vert);
            } else {
                g.opaque_verts.push(vert);
            }
        }
    }

    let indices = if cutaway_mode {
        &mut g.transparent_indices
    } else {
        &mut g.opaque_indices
    };
    for iz in 0..(n - 1) {
        for ix in 0..(n - 1) {
            let i00 = base_idx + (iz * n + ix) as u32;
            let i10 = i00 + 1;
            let i01 = i00 + n as u32;
            let i11 = i01 + 1;
            indices.extend_from_slice(&[i00, i01, i10, i10, i01, i11]);
        }
    }
}

fn build_regional_horizon(g: &mut SceneGeometry, terrain: &TerrainData) {
    let dem = &terrain.gis.dem_regional;
    let local_hs = terrain.gis.dem_local.half_size_m - 12.0;
    let n = dem.grid_n;
    let hs = dem.half_size_m;
    let step = (2.0 * hs) / (n - 1) as f32;

    let base_idx = g.opaque_verts.len() as u32;
    for iz in 0..n {
        let z = -hs + iz as f32 * step;
        for ix in 0..n {
            let x = -hs + ix as f32 * step;
            let raw_h = dem.heights_m[iz * n + ix];
            // Slight drop inside local patch so local high-res mesh wins cleanly without z-fighting
            let mut y = raw_h - terrain.datum_m;
            if x.abs() < local_hs && z.abs() < local_hs {
                y -= 6.0;
            }
            // Approximate normal
            let h_l = dem.heights_m[iz * n + ix.saturating_sub(1)];
            let h_r = dem.heights_m[iz * n + (ix + 1).min(n - 1)];
            let h_u = dem.heights_m[iz.saturating_sub(1) * n + ix];
            let h_d = dem.heights_m[(iz + 1).min(n - 1) * n + ix];
            let normal = Vec3::new(-(h_r - h_l) / (2.0 * step), 1.0, -(h_d - h_u) / (2.0 * step)).normalize();

            // Wyoming steppe -> pine-clad Casper Mountain elevation coloring
            let elev_t = ((raw_h - 1580.0) / 800.0).clamp(0.0, 1.0);
            let col = if elev_t < 0.25 {
                [0.52, 0.49, 0.40, 1.0] // high sagebrush prairie
            } else if elev_t < 0.65 {
                [0.32, 0.39, 0.29, 1.0] // juniper & ponderosa pine foothills
            } else {
                [0.44, 0.47, 0.50, 1.0] // Casper Mountain timberline & limestone ridge
            };
            g.opaque_verts.push(Vertex {
                pos: [x, y, z],
                normal: normal.to_array(),
                uv: [0.0, 0.0],
                color: col,
                mat_flag: 2.0,
            });
        }
    }

    for iz in 0..(n - 1) {
        for ix in 0..(n - 1) {
            let cx = -hs + (ix as f32 + 0.5) * step;
            let cz = -hs + (iz as f32 + 0.5) * step;
            if cx.abs() < local_hs * 0.92 && cz.abs() < local_hs * 0.92 {
                continue;
            }
            let i00 = base_idx + (iz * n + ix) as u32;
            let i10 = i00 + 1;
            let i01 = i00 + n as u32;
            let i11 = i01 + 1;
            g.opaque_indices.extend_from_slice(&[i00, i01, i10, i10, i01, i11]);
        }
    }
}

fn build_parcel_boundary(g: &mut SceneGeometry, terrain: &TerrainData) {
    let poly = &terrain.gis.parcel_polygon_m;
    if poly.len() < 2 {
        return;
    }
    let col = [0.98, 0.80, 0.24, 1.0]; // warm surveyor gold
    let post_col = [0.42, 0.32, 0.22, 1.0];
    for w in poly.windows(2) {
        let a2 = glam::Vec2::new(w[0][0], w[0][1]);
        let b2 = glam::Vec2::new(w[1][0], w[1][1]);
        let dist = a2.distance(b2);
        let segs = ((dist / 10.0).ceil() as usize).max(1);
        for s in 0..segs {
            let t0 = s as f32 / segs as f32;
            let t1 = (s + 1) as f32 / segs as f32;
            let p0 = a2.lerp(b2, t0);
            let p1 = a2.lerp(b2, t1);
            let y0 = terrain.height_at(p0.x, p0.y) + 1.15;
            let y1 = terrain.height_at(p1.x, p1.y) + 1.15;
            g.push_beam(Vec3::new(p0.x, y0, p0.y), Vec3::new(p1.x, y1, p1.y), 0.35, col, 5.0);
        }
        // Corner fence post
        let y = terrain.height_at(a2.x, a2.y);
        g.push_cylinder(Vec3::new(a2.x, y, a2.y), 0.22, 1.6, 6, post_col, 0.0, false);
    }
}

fn build_house_and_solarium(
    g: &mut SceneGeometry,
    terrain: &TerrainData,
    design: &PropertyDesign,
    cutaway_mode: bool,
    selected: Option<EntityId>,
) {
    let h = &design.base.house;
    let sol = &design.solarium;
    let gy = terrain.height_at(h.x, h.z);
    // Walk-out basement sits embedded into south slope and exposed on north overlook
    let base_y = gy - 1.1;
    let xform = Mat4::from_translation(Vec3::new(h.x, base_y, h.z))
        * Mat4::from_rotation_y(-h.yaw_deg.to_radians());

    let house_hi = selected == Some(EntityId::House);
    let sol_hi = selected == Some(EntityId::Solarium);

    let stone_col = if house_hi { [0.68, 0.65, 0.56, 1.0] } else { [0.48, 0.45, 0.42, 1.0] };
    let log_col = if house_hi { [0.82, 0.58, 0.34, 1.0] } else { [0.64, 0.41, 0.21, 1.0] };
    let roof_col = [0.68, 0.24, 0.16, 1.0]; // real terracotta metal roof seen in satellite ortho!
    let deck_col = [0.54, 0.36, 0.22, 1.0];
    let interior_wall = [0.85, 0.80, 0.72, 1.0];
    let floor_col = [0.58, 0.43, 0.28, 1.0];

    // Walk-out lower level foundation (stone + concrete)
    g.push_box(
        xform,
        Vec3::new(0.0, h.basement_height_m * 0.5, 0.0),
        Vec3::new(h.length_m, h.basement_height_m, h.width_m),
        stone_col,
        0.0,
        false,
    );

    // Main floor slab
    let main_y = h.basement_height_m;
    g.push_box(
        xform,
        Vec3::new(0.0, main_y + 0.12, 0.0),
        Vec3::new(h.length_m + 0.3, 0.24, h.width_m + 0.3),
        floor_col,
        4.0,
        false,
    );

    if cutaway_mode {
        // Interior floor-plan mode! Low perimeter walls + interior rooms (Great Room, Master, Kitchen, Loft)
        let wall_h = 1.45;
        let t = 0.28;
        // Exterior perimeter low walls
        g.push_box(xform, Vec3::new(0.0, main_y + wall_h * 0.5, -h.width_m * 0.5), Vec3::new(h.length_m, wall_h, t), log_col, 4.0, false);
        g.push_box(xform, Vec3::new(0.0, main_y + wall_h * 0.5, h.width_m * 0.5), Vec3::new(h.length_m, wall_h, t), log_col, 4.0, false);
        g.push_box(xform, Vec3::new(-h.length_m * 0.5, main_y + wall_h * 0.5, 0.0), Vec3::new(t, wall_h, h.width_m), log_col, 4.0, false);
        g.push_box(xform, Vec3::new(h.length_m * 0.5, main_y + wall_h * 0.5, 0.0), Vec3::new(t, wall_h, h.width_m), log_col, 4.0, false);
        // Interior room partitions (Master suite east, open Great Room center, Kitchen/dining west)
        g.push_box(xform, Vec3::new(h.length_m * 0.18, main_y + wall_h * 0.5, 0.0), Vec3::new(0.18, wall_h, h.width_m * 0.92), interior_wall, 4.0, false);
        g.push_box(xform, Vec3::new(-h.length_m * 0.22, main_y + wall_h * 0.5, h.width_m * 0.15), Vec3::new(0.18, wall_h, h.width_m * 0.62), interior_wall, 4.0, false);
        // Rocked fireplace hearth at Great Room center
        g.push_box(xform, Vec3::new(-0.5, main_y + 1.2, -h.width_m * 0.35), Vec3::new(1.8, 2.4, 1.1), [0.55, 0.52, 0.48, 1.0], 4.0, false);
        // Kitchen island
        g.push_box(xform, Vec3::new(-h.length_m * 0.35, main_y + 0.5, -1.2), Vec3::new(2.6, 0.95, 1.1), [0.35, 0.38, 0.42, 1.0], 4.0, false);
    } else {
        // Full log cabin main body + terracotta gable roof + chimney + windows
        g.push_box(
            xform,
            Vec3::new(0.0, main_y + h.main_height_m * 0.5, 0.0),
            Vec3::new(h.length_m, h.main_height_m, h.width_m),
            log_col,
            0.0,
            false,
        );
        // Decorative horizontal log chinking courses
        for k in 0..6 {
            let cy = main_y + 0.45 + k as f32 * 0.48;
            g.push_box(
                xform,
                Vec3::new(0.0, cy, 0.0),
                Vec3::new(h.length_m + 0.14, 0.08, h.width_m + 0.14),
                [0.44, 0.27, 0.14, 1.0],
                0.0,
                false,
            );
        }
        // Gable roof (terracotta standing-seam metal)
        g.push_gable_roof(
            xform,
            main_y + h.main_height_m,
            h.length_m,
            h.width_m,
            h.loft_height_m,
            0.9,
            roof_col,
            log_col,
        );
        // Rocked fireplace chimney rising through roof
        g.push_box(
            xform,
            Vec3::new(-0.5, main_y + h.main_height_m + h.loft_height_m * 0.72, -1.4),
            Vec3::new(1.3, 3.6, 1.1),
            [0.54, 0.50, 0.46, 1.0],
            0.0,
            false,
        );
        // North overlook panoramic windows (great room)
        g.push_box(
            xform,
            Vec3::new(0.0, main_y + 1.55, -h.width_m * 0.5 - 0.08),
            Vec3::new(6.2, 2.1, 0.12),
            [0.42, 0.72, 0.88, 0.78],
            3.0,
            true,
        );
    }

    // Partial Wrap-Around Deck (North overlook + West return) + Covered Patio below
    let deck_y = main_y;
    let north_z = -(h.width_m * 0.5 + h.deck_width_m * 0.5);
    let west_x = -(h.length_m * 0.5 + h.deck_wrap_west_m * 0.5);
    let total_deck_w = h.length_m + h.deck_wrap_west_m;
    let north_deck_cx = -h.deck_wrap_west_m * 0.5;

    let deck_floor_col = if sol.enabled && sol.thermal_mass_tile {
        [0.24, 0.27, 0.30, 1.0] // dark honed slate thermal-mass tile!
    } else {
        deck_col
    };

    // North deck platform
    g.push_box(
        xform,
        Vec3::new(north_deck_cx, deck_y, north_z),
        Vec3::new(total_deck_w, 0.25, h.deck_width_m),
        deck_floor_col,
        0.0,
        false,
    );
    // West return deck platform
    g.push_box(
        xform,
        Vec3::new(west_x, deck_y, 0.0),
        Vec3::new(h.deck_wrap_west_m, 0.25, h.width_m),
        deck_floor_col,
        0.0,
        false,
    );
    // Support posts down to walk-out covered patio
    for i in 0..5 {
        let px = -h.length_m * 0.5 - h.deck_wrap_west_m + 0.3 + i as f32 * ((total_deck_w - 0.6) / 4.0);
        g.push_box(
            xform,
            Vec3::new(px, deck_y * 0.5, -(h.width_m * 0.5 + h.deck_width_m - 0.25)),
            Vec3::new(0.24, deck_y, 0.24),
            [0.42, 0.28, 0.16, 1.0],
            0.0,
            false,
        );
    }

    if sol.enabled {
        // === DECK-TO-SOLARIUM CONVERSION ===
        let mullion_col = if sol_hi { [0.95, 0.78, 0.28, 1.0] } else { [0.22, 0.24, 0.27, 1.0] };
        let glass_col = if sol.triple_pane_low_e {
            [0.58, 0.86, 0.96, 0.42]
        } else {
            [0.72, 0.90, 0.96, 0.36]
        };
        let gh = sol.glazing_height_m;
        let roof_drop = h.deck_width_m * sol.roof_slope_deg.to_radians().tan().clamp(0.15, 0.75);

        if sol.enclose_north_deck {
            // Front glazing wall (north)
            g.push_box(
                xform,
                Vec3::new(north_deck_cx, deck_y + gh * 0.5, -(h.width_m * 0.5 + h.deck_width_m - 0.1)),
                Vec3::new(total_deck_w - 0.2, gh, 0.08),
                glass_col,
                3.0,
                true,
            );
            // East end glazing
            g.push_box(
                xform,
                Vec3::new(h.length_m * 0.5 - 0.1, deck_y + gh * 0.5, north_z),
                Vec3::new(0.08, gh, h.deck_width_m),
                glass_col,
                3.0,
                true,
            );
            // Mullion posts & sloped skylight rafters
            let bays = 7;
            for i in 0..=bays {
                let mx = -h.length_m * 0.5 - h.deck_wrap_west_m + 0.15
                    + i as f32 * ((total_deck_w - 0.3) / bays as f32);
                let front_z = -(h.width_m * 0.5 + h.deck_width_m - 0.1);
                let back_z = -h.width_m * 0.5;
                g.push_box(
                    xform,
                    Vec3::new(mx, deck_y + gh * 0.5, front_z),
                    Vec3::new(0.14, gh, 0.14),
                    mullion_col,
                    0.0,
                    false,
                );
                let p_front = xform.transform_point3(Vec3::new(mx, deck_y + gh, front_z));
                let p_back = xform.transform_point3(Vec3::new(mx, deck_y + gh + roof_drop, back_z));
                g.push_beam(p_front, p_back, 0.13, mullion_col, 0.0);
            }
            // Sloped glass skylight roof quad
            let fz = -(h.width_m * 0.5 + h.deck_width_m - 0.1);
            let bz = -h.width_m * 0.5;
            let x0 = -h.length_m * 0.5 - h.deck_wrap_west_m + 0.15;
            let x1 = h.length_m * 0.5 - 0.1;
            let rn = xform
                .transform_vector3(Vec3::new(0.0, h.deck_width_m, -roof_drop).normalize())
                .normalize();
            let q = [
                Vec3::new(x0, deck_y + gh, fz),
                Vec3::new(x1, deck_y + gh, fz),
                Vec3::new(x1, deck_y + gh + roof_drop, bz),
                Vec3::new(x0, deck_y + gh + roof_drop, bz),
            ]
            .map(|p| Vertex {
                pos: xform.transform_point3(p).to_array(),
                normal: rn.to_array(),
                uv: [0.0, 0.0],
                color: glass_col,
                mat_flag: 3.0,
            });
            g.push_quad(q[0], q[1], q[2], q[3], true);

            // Integrated interior cedar planter benches + greenery
            if sol.integrated_planter_benches {
                g.push_box(
                    xform,
                    Vec3::new(north_deck_cx, deck_y + 0.45, fz + 0.48),
                    Vec3::new(total_deck_w - 1.2, 0.65, 0.65),
                    [0.58, 0.36, 0.20, 1.0],
                    4.0,
                    false,
                );
                g.push_box(
                    xform,
                    Vec3::new(north_deck_cx, deck_y + 0.85, fz + 0.48),
                    Vec3::new(total_deck_w - 1.6, 0.32, 0.48),
                    [0.24, 0.58, 0.26, 1.0],
                    4.0,
                    false,
                );
            }
        }

        if sol.enclose_west_return {
            let wx = -(h.length_m * 0.5 + h.deck_wrap_west_m - 0.1);
            g.push_box(
                xform,
                Vec3::new(wx, deck_y + gh * 0.5, 0.0),
                Vec3::new(0.08, gh, h.width_m),
                glass_col,
                3.0,
                true,
            );
            g.push_box(
                xform,
                Vec3::new(west_x, deck_y + gh + 0.35, 0.0),
                Vec3::new(h.deck_wrap_west_m, 0.10, h.width_m),
                glass_col,
                3.0,
                true,
            );
            for i in 0..=4 {
                let mz = -h.width_m * 0.5 + i as f32 * (h.width_m / 4.0);
                g.push_box(
                    xform,
                    Vec3::new(wx, deck_y + gh * 0.5, mz),
                    Vec3::new(0.14, gh, 0.14),
                    mullion_col,
                    0.0,
                    false,
                );
            }
        }

        let sol_world = xform.transform_point3(Vec3::new(north_deck_cx, deck_y + gh * 0.5, north_z));
        g.add_pick_box(
            EntityId::Solarium,
            sol_world,
            Vec3::new(total_deck_w * 0.5, gh * 0.7, h.deck_width_m * 0.65),
        );
    } else {
        // Open wooden railings on existing deck
        g.push_box(
            xform,
            Vec3::new(north_deck_cx, deck_y + 0.95, -(h.width_m * 0.5 + h.deck_width_m - 0.1)),
            Vec3::new(total_deck_w, 0.12, 0.12),
            [0.48, 0.32, 0.18, 1.0],
            0.0,
            false,
        );
    }

    g.add_pick_box(
        EntityId::House,
        Vec3::new(h.x, base_y + (h.basement_height_m + h.main_height_m) * 0.5, h.z),
        Vec3::new(h.length_m * 0.55, 4.5, h.width_m * 0.55),
    );
}

fn build_shop(
    g: &mut SceneGeometry,
    terrain: &TerrainData,
    design: &PropertyDesign,
    cutaway_mode: bool,
    selected: Option<EntityId>,
) {
    let s = &design.base.shop;
    let gy = terrain.height_at(s.x, s.z);
    let xform = Mat4::from_translation(Vec3::new(s.x, gy, s.z))
        * Mat4::from_rotation_y(-s.yaw_deg.to_radians());
    let hi = selected == Some(EntityId::Shop);
    let wall_col = if hi { [0.92, 0.88, 0.78, 1.0] } else { [0.76, 0.73, 0.68, 1.0] };
    let roof_col = [0.72, 0.25, 0.17, 1.0]; // terracotta steel roof matching satellite ortho!

    // Concrete slab
    g.push_box(xform, Vec3::new(0.0, 0.15, 0.0), Vec3::new(s.length_m + 0.4, 0.3, s.width_m + 0.4), [0.55, 0.55, 0.54, 1.0], 0.0, false);

    if cutaway_mode {
        // Interior bays: Main Workshop, Meat Processing Room, Walk-in Freezer, Chicken Coop wing
        let wh = 1.6;
        g.push_box(xform, Vec3::new(0.0, wh * 0.5, -s.width_m * 0.5), Vec3::new(s.length_m, wh, 0.22), wall_col, 4.0, false);
        g.push_box(xform, Vec3::new(0.0, wh * 0.5, s.width_m * 0.5), Vec3::new(s.length_m, wh, 0.22), wall_col, 4.0, false);
        g.push_box(xform, Vec3::new(-s.length_m * 0.5, wh * 0.5, 0.0), Vec3::new(0.22, wh, s.width_m), wall_col, 4.0, false);
        g.push_box(xform, Vec3::new(s.length_m * 0.5, wh * 0.5, 0.0), Vec3::new(0.22, wh, s.width_m), wall_col, 4.0, false);
        // Meat processing room + freezer bay (east third)
        g.push_box(xform, Vec3::new(s.length_m * 0.18, wh * 0.5, 0.0), Vec3::new(0.2, wh, s.width_m * 0.95), [0.85, 0.88, 0.90, 1.0], 4.0, false);
        g.push_box(xform, Vec3::new(s.length_m * 0.34, wh * 0.5, -s.width_m * 0.22), Vec3::new(3.2, wh, 3.0), [0.68, 0.78, 0.86, 1.0], 4.0, false);
        // Chicken coop bay (west corner)
        g.push_box(xform, Vec3::new(-s.length_m * 0.38, wh * 0.5, -s.width_m * 0.26), Vec3::new(3.6, wh, 4.2), [0.68, 0.50, 0.32, 1.0], 4.0, false);
    } else {
        g.push_box(
            xform,
            Vec3::new(0.0, s.wall_height_m * 0.5, 0.0),
            Vec3::new(s.length_m, s.wall_height_m, s.width_m),
            wall_col,
            0.0,
            false,
        );
        // Two 12x12 overhead shop doors on south face
        for dx in [-4.0_f32, 1.5_f32] {
            g.push_box(
                xform,
                Vec3::new(dx, 1.85, s.width_m * 0.5 + 0.06),
                Vec3::new(3.6, 3.5, 0.12),
                [0.88, 0.88, 0.86, 1.0],
                0.0,
                false,
            );
        }
        g.push_gable_roof(
            xform,
            s.wall_height_m,
            s.length_m,
            s.width_m,
            s.roof_rise_m,
            0.6,
            roof_col,
            wall_col,
        );
    }

    g.add_pick_box(
        EntityId::Shop,
        Vec3::new(s.x, gy + s.wall_height_m * 0.6, s.z),
        Vec3::new(s.length_m * 0.55, s.wall_height_m * 0.7, s.width_m * 0.55),
    );
}

fn build_greenhouse(
    g: &mut SceneGeometry,
    terrain: &TerrainData,
    design: &PropertyDesign,
    cutaway_mode: bool,
    selected: Option<EntityId>,
) {
    let gh = &design.greenhouse;
    let gy = terrain.height_at(gh.x, gh.z);
    let xform = Mat4::from_translation(Vec3::new(gh.x, gy - gh.berm_depth_m * 0.5, gh.z))
        * Mat4::from_rotation_y(-gh.yaw_deg.to_radians());
    let hi = selected == Some(EntityId::Greenhouse);

    let wall_col = if hi { [0.82, 0.72, 0.52, 1.0] } else { [0.56, 0.50, 0.42, 1.0] };
    let cedar = [0.62, 0.40, 0.22, 1.0];
    let poly_glass = [0.76, 0.92, 0.96, 0.44];

    // Sunken thermal floor + north insulated stem/wall
    g.push_box(xform, Vec3::new(0.0, 0.1, 0.0), Vec3::new(gh.length_m, 0.2, gh.width_m), [0.36, 0.34, 0.32, 1.0], 4.0, false);
    g.push_box(
        xform,
        Vec3::new(0.0, gh.ridge_height_m * 0.5, -gh.width_m * 0.5 + 0.18),
        Vec3::new(gh.length_m, gh.ridge_height_m, 0.36),
        wall_col,
        0.0,
        false,
    );
    // North earth berm backing
    g.push_box(
        xform,
        Vec3::new(0.0, gh.ridge_height_m * 0.30, -gh.width_m * 0.5 - 0.9),
        Vec3::new(gh.length_m + 1.2, gh.ridge_height_m * 0.55, 1.8),
        [0.42, 0.46, 0.32, 1.0],
        0.0,
        false,
    );

    // Matte-black 55-gal thermal water barrels along north wall
    let barrels = gh.thermal_water_barrels.clamp(2, 24) as usize;
    for i in 0..barrels {
        let bx = -gh.length_m * 0.44 + (i as f32 / (barrels - 1).max(1) as f32) * (gh.length_m * 0.88);
        let p = xform.transform_point3(Vec3::new(bx, 0.2, -gh.width_m * 0.5 + 0.72));
        g.push_cylinder(p, 0.29, 0.92, 8, [0.12, 0.14, 0.16, 1.0], 4.0, false);
    }

    // Raised beds with lush crops inside
    let rows = gh.raised_bed_rows.clamp(1, 5);
    for r in 0..rows {
        let rz = -gh.width_m * 0.16 + r as f32 * ((gh.width_m * 0.56) / rows.max(1) as f32);
        g.push_box(xform, Vec3::new(0.0, 0.45, rz), Vec3::new(gh.length_m * 0.86, 0.55, 0.85), cedar, 4.0, false);
        g.push_box(xform, Vec3::new(0.0, 0.82, rz), Vec3::new(gh.length_m * 0.82, 0.26, 0.72), [0.22, 0.62, 0.25, 1.0], 4.0, false);
    }

    // Timber rafters & south polycarbonate glazing (peel roof back in cutaway mode)
    if !cutaway_mode {
        let bays = 6;
        let south_eave_h = 1.35;
        for i in 0..=bays {
            let rx = -gh.length_m * 0.5 + i as f32 * (gh.length_m / bays as f32);
            let p_top = xform.transform_point3(Vec3::new(rx, gh.ridge_height_m, -gh.width_m * 0.5 + 0.2));
            let p_eave = xform.transform_point3(Vec3::new(rx, south_eave_h, gh.width_m * 0.5));
            let p_bot = xform.transform_point3(Vec3::new(rx, 0.2, gh.width_m * 0.5));
            g.push_beam(p_top, p_eave, 0.13, cedar, 0.0);
            g.push_beam(p_eave, p_bot, 0.13, cedar, 0.0);
        }
        // Sloped south polycarbonate roof
        let rn = xform
            .transform_vector3(Vec3::new(0.0, gh.width_m, gh.ridge_height_m - south_eave_h).normalize())
            .normalize();
        let q = [
            Vec3::new(gh.length_m * 0.5, south_eave_h, gh.width_m * 0.5),
            Vec3::new(-gh.length_m * 0.5, south_eave_h, gh.width_m * 0.5),
            Vec3::new(-gh.length_m * 0.5, gh.ridge_height_m, -gh.width_m * 0.5 + 0.2),
            Vec3::new(gh.length_m * 0.5, gh.ridge_height_m, -gh.width_m * 0.5 + 0.2),
        ]
        .map(|p| Vertex {
            pos: xform.transform_point3(p).to_array(),
            normal: rn.to_array(),
            uv: [0.0, 0.0],
            color: poly_glass,
            mat_flag: 3.0,
        });
        g.push_quad(q[0], q[1], q[2], q[3], true);
        // South knee glazing wall
        g.push_box(xform, Vec3::new(0.0, south_eave_h * 0.5, gh.width_m * 0.5), Vec3::new(gh.length_m, south_eave_h, 0.08), poly_glass, 3.0, true);
    }

    g.add_pick_box(
        EntityId::Greenhouse,
        Vec3::new(gh.x, gy + gh.ridge_height_m * 0.4, gh.z),
        Vec3::new(gh.length_m * 0.55, gh.ridge_height_m * 0.6, gh.width_m * 0.65),
    );
}

fn build_roundpen(
    g: &mut SceneGeometry,
    terrain: &TerrainData,
    design: &PropertyDesign,
    selected: Option<EntityId>,
) {
    let r = &design.roundpen;
    let gy = terrain.height_at(r.x, r.z);
    let rad = r.diameter_m * 0.5;
    let hi = selected == Some(EntityId::Roundpen);

    // Washed arena sand footing cylinder
    g.push_cylinder(
        Vec3::new(r.x, gy - 0.15, r.z),
        rad,
        0.35 + r.footing_depth_m,
        28,
        [0.78, 0.69, 0.52, 1.0],
        0.0,
        false,
    );

    let panels = r.panel_count.clamp(8, 32) as usize;
    let rail_col = if hi { [0.98, 0.78, 0.25, 1.0] } else { [0.36, 0.28, 0.22, 1.0] };
    let gate_idx = ((r.gate_azimuth_deg.rem_euclid(360.0) / 360.0) * panels as f32) as usize % panels;

    for i in 0..panels {
        let a0 = (i as f32 / panels as f32) * 2.0 * PI;
        let a1 = ((i + 1) as f32 / panels as f32) * 2.0 * PI;
        let p0 = Vec3::new(r.x + a0.cos() * rad, gy + 0.15, r.z + a0.sin() * rad);
        let p1 = Vec3::new(r.x + a1.cos() * rad, gy + 0.15, r.z + a1.sin() * rad);

        // Vertical post
        g.push_cylinder(p0, 0.07, r.fence_height_m, 6, rail_col, 0.0, false);

        if i == gate_idx {
            // Walk-through overhead bow gate!
            let bow_h = r.fence_height_m + 1.1;
            g.push_cylinder(p0, 0.08, bow_h, 6, [0.76, 0.30, 0.18, 1.0], 0.0, false);
            g.push_cylinder(p1, 0.08, bow_h, 6, [0.76, 0.30, 0.18, 1.0], 0.0, false);
            g.push_beam(
                p0 + Vec3::Y * bow_h,
                p1 + Vec3::Y * bow_h,
                0.12,
                [0.76, 0.30, 0.18, 1.0],
                0.0,
            );
        } else {
            // 4 horizontal corral rails
            for rh in [0.42, 0.85, 1.28, r.fence_height_m - 0.1] {
                g.push_beam(p0 + Vec3::Y * rh, p1 + Vec3::Y * rh, 0.075, rail_col, 0.0);
            }
        }
    }

    g.add_pick_box(
        EntityId::Roundpen,
        Vec3::new(r.x, gy + r.fence_height_m * 0.5, r.z),
        Vec3::new(rad, r.fence_height_m, rad),
    );
}

fn build_rabbit_den(
    g: &mut SceneGeometry,
    terrain: &TerrainData,
    design: &PropertyDesign,
    cutaway_mode: bool,
    selected: Option<EntityId>,
) {
    let d = &design.rabbit_den;
    let gy = terrain.height_at(d.x, d.z);
    // Floor sits buried beneath earth_cover_m + ceiling_height_m
    let floor_y = gy - d.earth_cover_m - d.ceiling_height_m;
    let xform = Mat4::from_translation(Vec3::new(d.x, floor_y, d.z))
        * Mat4::from_rotation_y(-d.yaw_deg.to_radians());
    let hi = selected == Some(EntityId::RabbitDen);

    let cmu_col = if hi { [0.95, 0.75, 0.35, 1.0] } else { [0.64, 0.62, 0.58, 1.0] };
    let bay_col = [0.76, 0.52, 0.28, 1.0];
    let sub_flag = 4.0; // Always crisp & glowing in Cutaway / Underground mode!

    // Subterranean floor slab & reinforced CMU walls
    g.push_box(xform, Vec3::new(0.0, 0.12, 0.0), Vec3::new(d.length_m, 0.24, d.width_m), [0.46, 0.45, 0.44, 1.0], sub_flag, false);
    g.push_box(xform, Vec3::new(0.0, d.ceiling_height_m * 0.5, -d.width_m * 0.5), Vec3::new(d.length_m, d.ceiling_height_m, 0.26), cmu_col, sub_flag, false);
    g.push_box(xform, Vec3::new(0.0, d.ceiling_height_m * 0.5, d.width_m * 0.5), Vec3::new(d.length_m, d.ceiling_height_m, 0.26), cmu_col, sub_flag, false);
    g.push_box(xform, Vec3::new(-d.length_m * 0.5, d.ceiling_height_m * 0.5, 0.0), Vec3::new(0.26, d.ceiling_height_m, d.width_m), cmu_col, sub_flag, false);

    // Concrete earth-load roof lid (hidden in cutaway so you see straight into the nesting bays!)
    if !cutaway_mode {
        g.push_box(
            xform,
            Vec3::new(0.0, d.ceiling_height_m + 0.12, 0.0),
            Vec3::new(d.length_m + 0.4, 0.26, d.width_m + 0.4),
            [0.52, 0.52, 0.50, 1.0],
            sub_flag,
            false,
        );
    }

    // Colony nesting bays lining both subterranean walls
    let per_side = (d.nesting_bays / 2).clamp(2, 10) as usize;
    for side in [-1.0_f32, 1.0_f32] {
        for i in 0..per_side {
            let bx = -d.length_m * 0.42 + (i as f32 / (per_side - 1).max(1) as f32) * (d.length_m * 0.84);
            g.push_box(
                xform,
                Vec3::new(bx, 0.65, side * (d.width_m * 0.5 - 0.65)),
                Vec3::new(0.95, 0.85, 0.78),
                bay_col,
                sub_flag,
                false,
            );
        }
    }

    // Sloped subterranean entry ramp + above-ground weatherproof timber bulkhead hatch
    let ramp_cx = d.length_m * 0.5 + d.ramp_length_m * 0.5;
    let ramp_top_y = d.ceiling_height_m + d.earth_cover_m + 0.35;
    let ramp_start = xform.transform_point3(Vec3::new(d.length_m * 0.5, 0.3, 0.0));
    let ramp_end = xform.transform_point3(Vec3::new(d.length_m * 0.5 + d.ramp_length_m, ramp_top_y, 0.0));
    g.push_beam(ramp_start, ramp_end, 1.4, [0.58, 0.54, 0.48, 1.0], sub_flag);
    // Above-ground cedar entry bulkhead (always visible above prairie turf!)
    g.push_box(
        xform,
        Vec3::new(ramp_cx + d.ramp_length_m * 0.35, ramp_top_y + 0.55, 0.0),
        Vec3::new(2.2, 1.25, 1.85),
        if hi { [0.95, 0.75, 0.30, 1.0] } else { [0.54, 0.36, 0.21, 1.0] },
        0.0,
        false,
    );

    // Passive geothermal earth-tube ventilation stacks protruding above the bermed turf
    let stacks = d.vent_stacks.clamp(1, 6) as usize;
    for i in 0..stacks {
        let sx = -d.length_m * 0.36 + (i as f32 / (stacks - 1).max(1) as f32) * (d.length_m * 0.72);
        let p_base = xform.transform_point3(Vec3::new(sx, d.ceiling_height_m, 0.0));
        let stack_h = d.earth_cover_m + 1.45;
        g.push_cylinder(p_base, 0.16, stack_h, 8, [0.32, 0.36, 0.40, 1.0], 0.0, false);
        // Rain cap mushroom
        g.push_cylinder(p_base + Vec3::Y * stack_h, 0.34, 0.14, 8, [0.76, 0.30, 0.18, 1.0], 0.0, false);
    }

    // Subtle vegetated earth mound cap above grade so you spot the den even without cutaway!
    g.push_box(
        xform,
        Vec3::new(0.0, d.ceiling_height_m + d.earth_cover_m + 0.22, 0.0),
        Vec3::new(d.length_m + 2.0, 0.45, d.width_m + 2.0),
        [0.36, 0.50, 0.28, 1.0],
        0.0,
        false,
    );

    g.add_pick_box(
        EntityId::RabbitDen,
        Vec3::new(d.x, gy, d.z),
        Vec3::new(d.length_m * 0.65, 3.0, d.width_m * 0.65),
    );
}

fn build_agrisolar_pool(
    g: &mut SceneGeometry,
    terrain: &TerrainData,
    design: &PropertyDesign,
    selected: Option<EntityId>,
) {
    let p = &design.agrisolar_pool;
    let gy = terrain.height_at(p.x, p.z);
    let xform = Mat4::from_translation(Vec3::new(p.x, gy, p.z))
        * Mat4::from_rotation_y(-p.yaw_deg.to_radians());
    let hi = selected == Some(EntityId::AgrisolarPool);

    let total_w = p.swim_width_m + p.regen_width_m;
    let coping_col = if hi { [0.95, 0.85, 0.55, 1.0] } else { [0.74, 0.70, 0.63, 1.0] };
    let steel_col = [0.22, 0.25, 0.29, 1.0];

    // Stone coping surround & cedar sun deck
    g.push_box(
        xform,
        Vec3::new(0.0, 0.15, 0.0),
        Vec3::new(p.swim_length_m + 2.4, 0.42, total_w + 2.4),
        coping_col,
        0.0,
        false,
    );
    // Deep swimming basin water (south side)
    let swim_z = p.regen_width_m * 0.5;
    g.push_box(
        xform,
        Vec3::new(0.0, 0.34, swim_z),
        Vec3::new(p.swim_length_m, 0.18, p.swim_width_m),
        [0.14, 0.68, 0.78, 0.76],
        3.0,
        true,
    );
    // Permaculture gravel & wetland bio-regeneration zone (north side)
    let regen_z = -p.swim_width_m * 0.5;
    g.push_box(
        xform,
        Vec3::new(0.0, 0.32, regen_z),
        Vec3::new(p.swim_length_m, 0.22, p.regen_width_m),
        [0.24, 0.44, 0.32, 0.88],
        0.0,
        false,
    );
    // Native aquatic reeds & wetland clumps in bio-regeneration zone
    let clumps = 9;
    for i in 0..clumps {
        let cx = -p.swim_length_m * 0.43 + (i as f32 / (clumps - 1) as f32) * (p.swim_length_m * 0.86);
        let cz = regen_z + if i % 2 == 0 { -0.7 } else { 0.6 };
        let wp = xform.transform_point3(Vec3::new(cx, 0.42, cz));
        g.push_cylinder(wp, 0.52, 0.95 + (i % 3) as f32 * 0.22, 7, [0.20, 0.58, 0.26, 1.0], 0.0, false);
    }

    // Elevated Structural Steel Agrisolar Shade Canopy over the pool
    let col_h = p.canopy_clearance_m;
    let canopy_l = p.swim_length_m + 1.4;
    let canopy_w = p.swim_width_m + 1.8;
    for ix in 0..=3 {
        let px = -canopy_l * 0.5 + ix as f32 * (canopy_l / 3.0);
        for sz in [-canopy_w * 0.5, canopy_w * 0.5] {
            g.push_box(
                xform,
                Vec3::new(px, col_h * 0.5 + 0.2, swim_z + sz),
                Vec3::new(0.24, col_h, 0.24),
                steel_col,
                0.0,
                false,
            );
        }
        // Cross girder
        g.push_box(
            xform,
            Vec3::new(px, col_h + 0.25, swim_z),
            Vec3::new(0.22, 0.26, canopy_w + 0.6),
            steel_col,
            0.0,
            false,
        );
    }

    // Bifacial Solar PV Rows tilted toward South (+Z) casting real shadows on the pool!
    let rows = p.panel_rows.clamp(1, 6) as usize;
    let cols = p.panels_per_row.clamp(2, 14) as usize;
    let panel_w = (canopy_l - 0.8) / cols as f32;
    let panel_d = (canopy_w / rows as f32) * 0.86;
    let tilt_rad = p.panel_tilt_deg.to_radians();

    for r in 0..rows {
        let rz = swim_z - canopy_w * 0.5 + (r as f32 + 0.5) * (canopy_w / rows as f32);
        // Longitudinal purlin
        g.push_box(xform, Vec3::new(0.0, col_h + 0.42, rz), Vec3::new(canopy_l, 0.12, 0.12), steel_col, 0.0, false);
        for c in 0..cols {
            let cx = -canopy_l * 0.5 + 0.4 + (c as f32 + 0.5) * panel_w;
            let panel_xform = xform
                * Mat4::from_translation(Vec3::new(cx, col_h + 0.65, rz))
                * Mat4::from_rotation_x(tilt_rad);
            // Aluminum frame + deep photovoltaic silicon cell face
            g.push_box(
                panel_xform,
                Vec3::ZERO,
                Vec3::new(panel_w - 0.08, 0.06, panel_d),
                [0.10, 0.16, 0.34, 1.0],
                0.0,
                false,
            );
            // Silver border trim
            g.push_box(
                panel_xform,
                Vec3::new(0.0, -0.02, 0.0),
                Vec3::new(panel_w - 0.02, 0.04, panel_d + 0.04),
                [0.72, 0.75, 0.78, 1.0],
                0.0,
                false,
            );
        }
    }

    g.add_pick_box(
        EntityId::AgrisolarPool,
        Vec3::new(p.x, gy + col_h * 0.6, p.z),
        Vec3::new(canopy_l * 0.55, col_h * 0.75, total_w * 0.6),
    );
}

fn build_jungle_gym(
    g: &mut SceneGeometry,
    terrain: &TerrainData,
    design: &PropertyDesign,
    selected: Option<EntityId>,
) {
    let j = &design.jungle_gym;
    let gy = terrain.height_at(j.x, j.z);
    let xform = Mat4::from_translation(Vec3::new(j.x, gy, j.z))
        * Mat4::from_rotation_y(-j.yaw_deg.to_radians());
    let hi = selected == Some(EntityId::JungleGym);

    let cedar = if hi { [0.95, 0.72, 0.30, 1.0] } else { [0.64, 0.38, 0.18, 1.0] };
    let steel = [0.22, 0.26, 0.30, 1.0];
    let accent = [0.88, 0.34, 0.16, 1.0];
    let slide_col = [0.94, 0.72, 0.14, 1.0];

    // Safety engineered wood fiber pad + cedar border curb
    g.push_box(
        xform,
        Vec3::new(0.0, 0.12, 0.0),
        Vec3::new(j.footprint_length_m, 0.26, j.footprint_width_m),
        [0.62, 0.47, 0.30, 1.0],
        0.0,
        false,
    );

    // === LEFT HALF: ADULT CALISTHENICS WORKOUT RIG ===
    let rig_x = -j.footprint_length_m * 0.24;
    let ch = j.calisthenics_height_m;
    for dx in [-1.8_f32, 0.0, 1.8] {
        for dz in [-1.2_f32, 1.2] {
            g.push_box(xform, Vec3::new(rig_x + dx, ch * 0.5 + 0.2, dz), Vec3::new(0.14, ch, 0.14), steel, 0.0, false);
        }
    }
    // High pull-up bars, monkey-bar ladder & salmon ladder rungs
    g.push_box(xform, Vec3::new(rig_x, ch + 0.1, -1.2), Vec3::new(3.8, 0.10, 0.10), accent, 0.0, false);
    g.push_box(xform, Vec3::new(rig_x, ch + 0.1, 1.2), Vec3::new(3.8, 0.10, 0.10), accent, 0.0, false);
    for k in 0..7 {
        let rx = rig_x - 1.6 + k as f32 * 0.53;
        g.push_box(xform, Vec3::new(rx, ch + 0.1, 0.0), Vec3::new(0.07, 0.07, 2.4), [0.82, 0.84, 0.86, 1.0], 0.0, false);
    }
    // Parallel dip bars
    for dz in [-0.32_f32, 0.32] {
        g.push_box(xform, Vec3::new(rig_x + 2.6, 1.35, dz), Vec3::new(1.5, 0.08, 0.08), accent, 0.0, false);
        g.push_box(xform, Vec3::new(rig_x + 1.9, 0.72, dz), Vec3::new(0.09, 1.3, 0.09), steel, 0.0, false);
        g.push_box(xform, Vec3::new(rig_x + 3.3, 0.72, dz), Vec3::new(0.09, 1.3, 0.09), steel, 0.0, false);
    }

    // === RIGHT HALF: CHILD PLAY TOWER, SLIDE & SWING BEAM ===
    let fort_x = j.footprint_length_m * 0.22;
    let ph = j.play_tower_height_m;
    let deck_h = ph * 0.48;
    // 4 cedar fort posts + platform + pitched canopy roof
    for dx in [-1.1_f32, 1.1] {
        for dz in [-1.1_f32, 1.1] {
            g.push_box(xform, Vec3::new(fort_x + dx, ph * 0.5 + 0.2, dz), Vec3::new(0.18, ph, 0.18), cedar, 0.0, false);
        }
    }
    g.push_box(xform, Vec3::new(fort_x, deck_h + 0.2, 0.0), Vec3::new(2.4, 0.18, 2.4), cedar, 0.0, false);
    g.push_gable_roof(
        xform * Mat4::from_translation(Vec3::new(fort_x, 0.0, 0.0)),
        ph,
        2.6,
        2.6,
        0.95,
        0.2,
        [0.24, 0.52, 0.32, 1.0],
        cedar,
    );
    // Wave slide descending from fort deck
    let s_top = xform.transform_point3(Vec3::new(fort_x, deck_h + 0.2, 1.2));
    let s_bot = xform.transform_point3(Vec3::new(fort_x, 0.3, 3.6));
    g.push_beam(s_top, s_bot, 0.65, slide_col, 0.0);

    // 3-Bay A-Frame Swing Beam extending from fort
    let sw_top_a = xform.transform_point3(Vec3::new(fort_x + 1.1, ph - 0.5, 0.0));
    let sw_top_b = xform.transform_point3(Vec3::new(fort_x + 4.4, ph - 0.5, 0.0));
    g.push_beam(sw_top_a, sw_top_b, 0.18, cedar, 0.0);
    let sw_foot1 = xform.transform_point3(Vec3::new(fort_x + 4.8, 0.2, -1.6));
    let sw_foot2 = xform.transform_point3(Vec3::new(fort_x + 4.8, 0.2, 1.6));
    g.push_beam(sw_top_b, sw_foot1, 0.16, cedar, 0.0);
    g.push_beam(sw_top_b, sw_foot2, 0.16, cedar, 0.0);

    g.add_pick_box(
        EntityId::JungleGym,
        Vec3::new(j.x, gy + ph * 0.5, j.z),
        Vec3::new(j.footprint_length_m * 0.55, ph * 0.65, j.footprint_width_m * 0.55),
    );
}

fn build_prairie_bunds(
    g: &mut SceneGeometry,
    terrain: &TerrainData,
    design: &PropertyDesign,
    selected: Option<EntityId>,
) {
    let pb = &design.prairie_bunds;
    let hi = selected == Some(EntityId::PrairieBunds);
    let berm_col = if hi { [0.85, 0.72, 0.35, 1.0] } else { [0.56, 0.45, 0.32, 1.0] };
    let basin_col = [0.22, 0.56, 0.26, 1.0];

    for bund in &pb.bunds {
        // Compute uphill direction so the half-moon horns open UPHILL (catching runoff!)
        let up = if pb.auto_align_contours {
            terrain.uphill_dir(bund.x, bund.z)
        } else {
            glam::Vec2::new(0.0, 1.0)
        };
        // Downhill direction is -up; berm sits along the downhill semi-circle arc!
        let down_angle = (-up.y).atan2(-up.x);
        let segs = 12;
        let r = bund.radius_m;
        let h = bund.berm_height_m;

        for i in 0..segs {
            let t0 = -0.5 + i as f32 / segs as f32;
            let t1 = -0.5 + (i + 1) as f32 / segs as f32;
            let a0 = down_angle + t0 * PI;
            let a1 = down_angle + t1 * PI;
            // Taper height near the two uphill horns
            let taper0 = (1.0 - (t0 * 2.0).abs().powi(2)).max(0.2);
            let taper1 = (1.0 - (t1 * 2.0).abs().powi(2)).max(0.2);

            let p0 = Vec3::new(bund.x + a0.cos() * r, 0.0, bund.z + a0.sin() * r);
            let p1 = Vec3::new(bund.x + a1.cos() * r, 0.0, bund.z + a1.sin() * r);
            let y0 = terrain.height_at(p0.x, p0.z);
            let y1 = terrain.height_at(p1.x, p1.z);

            let v0 = Vec3::new(p0.x, y0 + h * taper0, p0.z);
            let v1 = Vec3::new(p1.x, y1 + h * taper1, p1.z);
            g.push_beam(v0, v1, h * 1.45, berm_col, 0.0);
        }

        // Lush re-greening catchment disc sitting just inside the crescent
        let cy = terrain.height_at(bund.x, bund.z);
        g.push_cylinder(
            Vec3::new(bund.x - up.x * r * 0.25, cy + 0.04, bund.z - up.y * r * 0.25),
            r * 0.72,
            0.12,
            10,
            basin_col,
            0.0,
            false,
        );
    }

    if !pb.bunds.is_empty() {
        let cx = pb.bunds.iter().map(|b| b.x).sum::<f32>() / pb.bunds.len() as f32;
        let cz = pb.bunds.iter().map(|b| b.z).sum::<f32>() / pb.bunds.len() as f32;
        let cy = terrain.height_at(cx, cz);
        g.add_pick_box(EntityId::PrairieBunds, Vec3::new(cx, cy + 1.0, cz), Vec3::new(14.0, 2.5, 14.0));
    }
}

fn build_measurement_overlay(g: &mut SceneGeometry, pts: [Option<Vec3>; 2]) {
    let pin_col = [0.98, 0.34, 0.34, 1.0];
    for p in pts.into_iter().flatten() {
        g.push_cylinder(p, 0.65, 4.5, 8, pin_col, 5.0, false);
    }
    if let (Some(a), Some(b)) = (pts[0], pts[1]) {
        g.push_beam(a + Vec3::Y * 1.8, b + Vec3::Y * 1.8, 0.45, [0.98, 0.88, 0.24, 1.0], 5.0);
    }
}

/// Ray-AABB intersection helper for 3D structure picking.
pub fn ray_intersect_aabb(origin: Vec3, dir: Vec3, min: Vec3, max: Vec3) -> Option<f32> {
    let inv = Vec3::new(
        if dir.x.abs() < 1e-6 { 1e6 } else { 1.0 / dir.x },
        if dir.y.abs() < 1e-6 { 1e6 } else { 1.0 / dir.y },
        if dir.z.abs() < 1e-6 { 1e6 } else { 1.0 / dir.z },
    );
    let t1 = (min - origin) * inv;
    let t2 = (max - origin) * inv;
    let tmin = t1.min(t2).max_element();
    let tmax = t1.max(t2).min_element();
    if tmax >= tmin.max(0.0) {
        Some(tmin.max(0.0))
    } else {
        None
    }
}

/// Helper to build yaw quaternion.
#[allow(dead_code)]
pub fn yaw_quat(deg: f32) -> Quat {
    Quat::from_rotation_y(-deg.to_radians())
}
