use crate::model::PropertyDesign;
use crate::terrain::TerrainData;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PlantingZoneId {
    WinterSnowPasture,
    RabbitbrushSeedballs,
    ShelterbeltSnowFence,
    CreeksideFoodForest,
    WalipiniBioPool,
    AutumnEarthworks,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlantingZoneFilter {
    None,
    Single(PlantingZoneId),
    All,
}

impl PlantingZoneFilter {
    pub fn includes(&self, id: PlantingZoneId) -> bool {
        match self {
            PlantingZoneFilter::None => false,
            PlantingZoneFilter::Single(z) => *z == id,
            PlantingZoneFilter::All => true,
        }
    }
}

#[derive(Clone, Debug)]
pub struct PlantingZoneSpec {
    pub id: PlantingZoneId,
    pub code: &'static str,
    pub title: &'static str,
    pub window: &'static str,
    pub months_active: [bool; 12], // Jan..Dec
    pub soil_target: &'static str,
    pub mix_summary: &'static str,
    pub seeding_rate: &'static str,
    pub fukuoka_method: &'static str,
    pub sourcing: &'static str,
    pub css_color: &'static str,
    pub fill_rgba: [f32; 4],
    pub border_rgba: [f32; 4],
    pub focus_x: f32,
    pub focus_z: f32,
    pub focus_dist: f32,
    pub polygons: Vec<Vec<[f32; 2]>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlantSpecies {
    PonderosaPine,
    RockyMtnJuniper,
    CaraganaShrub,
    BuffaloberrySaltbush,
    RubberRabbitbrush,
    FoodForestTree,
    BerryShrub,
}

#[derive(Clone, Copy, Debug)]
pub struct PlantInstance {
    pub x: f32,
    pub z: f32,
    pub height_m: f32,
    pub radius_m: f32,
    pub species: PlantSpecies,
    pub yaw_rad: f32,
}

/// Standard ray-casting point-in-polygon check in (x, z) ground coordinates.
pub fn point_in_polygon(x: f32, z: f32, poly: &[[f32; 2]]) -> bool {
    let n = poly.len();
    if n < 3 {
        return false;
    }
    let mut inside = false;
    let mut j = n - 1;
    for i in 0..n {
        let (xi, zi) = (poly[i][0], poly[i][1]);
        let (xj, zj) = (poly[j][0], poly[j][1]);
        let intersect = ((zi > z) != (zj > z))
            && (x < (xj - xi) * (z - zi) / ((zj - zi) + 1e-7) + xi);
        if intersect {
            inside = !inside;
        }
        j = i;
    }
    inside
}

/// Build a closed ribbon polygon of half-width `half_w` around an open polyline.
fn ribbon_polygon(pts: &[[f32; 2]], half_w: f32) -> Vec<[f32; 2]> {
    if pts.len() < 2 {
        return Vec::new();
    }
    let mut left = Vec::with_capacity(pts.len());
    let mut right = Vec::with_capacity(pts.len());
    for i in 0..pts.len() {
        let dir = if i == 0 {
            [pts[1][0] - pts[0][0], pts[1][1] - pts[0][1]]
        } else if i == pts.len() - 1 {
            [pts[i][0] - pts[i - 1][0], pts[i][1] - pts[i - 1][1]]
        } else {
            [pts[i + 1][0] - pts[i - 1][0], pts[i + 1][1] - pts[i - 1][1]]
        };
        let len = (dir[0] * dir[0] + dir[1] * dir[1]).sqrt().max(1e-4);
        let nx = -dir[1] / len;
        let nz = dir[0] / len;
        left.push([pts[i][0] + nx * half_w, pts[i][1] + nz * half_w]);
        right.push([pts[i][0] - nx * half_w, pts[i][1] - nz * half_w]);
    }
    right.reverse();
    left.extend(right);
    left
}

fn rect_polygon(cx: f32, cz: f32, hw: f32, hd: f32) -> Vec<[f32; 2]> {
    vec![
        [cx - hw, cz - hd],
        [cx + hw, cz - hd],
        [cx + hw, cz + hd],
        [cx - hw, cz + hd],
    ]
}

/// Return all 6 seasonal planting calendar phases & their 3D highlight zones.
pub fn planting_zones() -> Vec<PlantingZoneSpec> {
    // Synced strictly inside the tightened parcel boundary (east of west driveway, west of east hay field, north of South road, south of North creek easement)
    let primary_belt = [
        [-136.0, -34.0],
        [-134.0, -18.0],
        [-104.0, 42.0],
        [-86.0, 76.0],
        [-62.0, 122.0],
        [-48.0, 144.0],
        [-22.0, 137.0],
        [4.0, 133.0],
    ];
    let mid_strip_1 = [[-30.0, -72.0], [18.0, -92.0], [96.0, -108.0]];
    let mid_strip_2 = [[-102.0, 18.0], [-32.0, -26.0], [48.0, -68.0], [104.0, -86.0]];
    let mid_strip_3 = [[-64.0, 86.0], [-8.0, 42.0], [62.0, 4.0], [100.0, -18.0]];

    let rb_rim = [
        [-140.0, -38.0],
        [-139.0, -22.0],
        [-108.0, 40.0],
        [-91.0, 72.0],
        [-66.0, 120.0],
        [-51.0, 147.0],
        [-24.0, 141.0],
        [4.0, 136.0],
    ];

    vec![
        PlantingZoneSpec {
            id: PlantingZoneId::WinterSnowPasture,
            code: "MIX A",
            title: "Dormant Snow-Seeding Pasture Broadcast",
            window: "Nov – Feb (Winter Snowpack)",
            //         J     F     M      A      M      J      J      A      S      O      N     D
            months_active: [true, true, false, false, false, false, false, false, false, false, true, true],
            soil_target: "Central Cambria [141] & Silhouette [277] Paddocks (~9.5 ac)",
            mix_summary: "Sainfoin (non-bloating) · Cicer Milkvetch · Yellow Falcata Alfalfa · Russian Wildrye · Western & Bluebunch Wheatgrass · Indian Ricegrass · Daikon Radish",
            seeding_rate: "20 lb/ac broadcast (4+3+2+3+4+2+2 lb/ac)",
            fukuoka_method: "Hand-broadcast directly onto 2–6 in winter snowpack (zero tillage). Spring freeze-thaw pulls seed into clay micro-cracks & scarifies hard legume coats.",
            sourcing: "Wind River Seed (Manderson, WY · 307-568-3361) — Order Dec/Jan",
            css_color: "#22c55e",
            fill_rgba: [0.14, 0.80, 0.38, 0.36],
            border_rgba: [0.22, 0.96, 0.48, 1.0],
            focus_x: 12.0,
            focus_z: -12.0,
            focus_dist: 200.0,
            polygons: vec![vec![
                [-112.0, -48.0],
                [126.0, -114.0],
                [106.0, 72.0],
                [-72.0, 78.0],
                [-118.0, -10.0],
            ]],
        },
        PlantingZoneSpec {
            id: PlantingZoneId::RabbitbrushSeedballs,
            code: "MIX B",
            title: "Nendo Dango Clay Seedballs & Rabbitbrush Latex Belt",
            window: "Nov – Mar (Freeze-Thaw Window)",
            months_active: [true, true, true, false, false, false, false, false, false, false, true, true],
            soil_target: "Outer W/SW Rim & Shallow Theedle–Shingle [283] Breaks (~3.0 ac)",
            mix_summary: "Rubber Rabbitbrush (Ericameria nauseosa — latex + Sept–Oct bee nectar) · Fourwing Saltbush · Winterfat · Immigrant Forage Kochia · Blue Grama",
            seeding_rate: "10.5 lb/ac in 5:3:1 clay/compost/seed pellets (1.5 lb/ac Rabbitbrush)",
            fukuoka_method: "Roll into marble-sized Fukuoka nendo dango clay seedballs; scatter on rocky windward shoulders & inside bund crescents so 65 mph winds & birds cannot steal seed.",
            sourcing: "Wind River Seed — Wyoming high-plains native ecotypes",
            css_color: "#f59e0b",
            fill_rgba: [0.96, 0.66, 0.10, 0.42],
            border_rgba: [1.0, 0.80, 0.22, 1.0],
            focus_x: -74.0,
            focus_z: 74.0,
            focus_dist: 185.0,
            polygons: vec![
                ribbon_polygon(&rb_rim, 8.5),
                vec![
                    [-118.0, 12.0],
                    [-54.0, 56.0],
                    [-48.0, 136.0],
                    [-70.0, 156.0],
                    [-110.0, 68.0],
                ],
            ],
        },
        PlantingZoneSpec {
            id: PlantingZoneId::ShelterbeltSnowFence,
            code: "PHASE 2",
            title: "Bare-Root Living Snow Fence & Mid-Field Snow Strips",
            window: "Apr – May (NCCD Pickup Late Apr)",
            months_active: [false, false, false, true, true, false, false, false, false, false, false, false],
            soil_target: "4-Row W/SW Privacy Belt (North of Road) + 3 NW–SE Mid-Field Strips",
            mix_summary: "75 Caragana (N-fixer) · 50 Rocky Mtn Juniper · 50 Ponderosa Pine · 50 Silver Buffaloberry · 50 Fourwing Saltbush · 25 Honey Locust / Bur Oak (300 trees)",
            seeding_rate: "300 bare-root seedlings · 40–60% porosity (spreads snow 10–15×H)",
            fukuoka_method: "No-till slit-planting into keyline rip lines + 4 in woodchip ring + browse guards; cistern drip Years 1–2 only, then zero irrigation.",
            sourcing: "Natrona County Conservation District (307-261-5436 ext. 4) — Order NOW (Dec 1)",
            css_color: "#14b8a6",
            fill_rgba: [0.08, 0.74, 0.65, 0.40],
            border_rgba: [0.20, 0.94, 0.84, 1.0],
            focus_x: -24.0,
            focus_z: 20.0,
            focus_dist: 235.0,
            polygons: vec![
                ribbon_polygon(&primary_belt, 9.5),
                ribbon_polygon(&mid_strip_1, 6.0),
                ribbon_polygon(&mid_strip_2, 6.0),
                ribbon_polygon(&mid_strip_3, 6.0),
            ],
        },
        PlantingZoneSpec {
            id: PlantingZoneId::CreeksideFoodForest,
            code: "PHASE 3",
            title: "Creekside Wabi-Sabi Food Forest & Duck Terrace",
            window: "Apr – May (Yr 1 Shrubs · Yr 2–4 Overstory)",
            months_active: [false, false, false, true, true, false, false, false, false, true, false, false],
            soil_target: "North Goose Creek South Bank Haverdad [194] Loam (~2.4 ac, inside creek easement)",
            mix_summary: "Seabuckthorn (N-fixer) · Saskatoon Serviceberry · Golden Currant · Haskap · Aronia · Hardy Mulberry · Bur Oak · Groundcover: White Clover, Sunchoke, Mountain Orach",
            seeding_rate: "Wabi-sabi organic guilds (40 shrubs + 12 trees + 8 lb/ac clover/forb)",
            fukuoka_method: "Progressive shelter guilds tucked behind Caragana/Seabuckthorn nurse canopy along your south creek bank; Welsh Harlequin ducks control slugs/insects; zero mowing.",
            sourcing: "NCCD Conservation Trees + Oikos / Cold Stream Farm (Zone 4 hardy)",
            css_color: "#a855f7",
            fill_rgba: [0.70, 0.34, 0.94, 0.40],
            border_rgba: [0.84, 0.56, 1.0, 1.0],
            focus_x: 15.0,
            focus_z: -95.0,
            focus_dist: 175.0,
            polygons: vec![vec![
                [-146.0, -44.0],
                [-78.0, -52.0],
                [-38.0, -78.0],
                [-12.0, -114.0],
                [56.0, -116.0],
                [104.0, -142.0],
                [138.0, -137.0],
                [132.0, -104.0],
                [58.0, -88.0],
                [-18.0, -82.0],
                [-60.0, -38.0],
                [-142.0, -24.0],
            ]],
        },
        PlantingZoneSpec {
            id: PlantingZoneId::WalipiniBioPool,
            code: "PHASE 4",
            title: "Aquaponic Walipini & East-of-House Bio-Pool Flora",
            window: "May – Jun (Post-Frost) + Year-Round Walipini",
            months_active: [true, true, true, true, true, true, true, true, true, true, true, true],
            soil_target: "60-ft Shop South Geodesic Walipini + East-of-House Agrisolar Bio-Pool",
            mix_summary: "Bio-Pool: Hornwort, Elodea, Hardstem Bulrush, Sweet Flag, Blue Flag Iris, Hardy Lilies + Fathead Minnows · Walipini: 1,500g Yellow Perch/Trout + winter greens, herbs, berries",
            seeding_rate: "2–3 aquatic plants/sq yd in north regen gravel bed · 2 full 60-ft grow beds",
            fukuoka_method: "Self-cleaning biological nutrient loop: fish thermal tanks radiate heat into Walipini beds all winter; wetland gravel bed purifies bio-pool with zero chlorine.",
            sourcing: "Wildlife Nurseries / PondMegaStore (Zone 4) + WY Game & Fish permitted stock",
            css_color: "#38bdf8",
            fill_rgba: [0.14, 0.72, 0.96, 0.46],
            border_rgba: [0.42, 0.88, 1.0, 1.0],
            focus_x: 20.0,
            focus_z: 62.0,
            focus_dist: 175.0,
            polygons: vec![
                rect_polygon(-26.3, -1.75, 11.5, 4.5),
                rect_polygon(66.0, 124.0, 9.5, 8.5),
            ],
        },
        PlantingZoneSpec {
            id: PlantingZoneId::AutumnEarthworks,
            code: "PHASE 5",
            title: "Keyline Ripping, SW Half-Moon Bunds & Latex Coppice",
            window: "Sep – Nov (Earthworks) · Nov – Feb Yr 4+ (Coppice)",
            months_active: [true, true, false, false, false, false, false, false, true, true, true, true],
            soil_target: "22 Staggered SW-Facing Bunds & Keyline Benches [141]/[277]",
            mix_summary: "Winter Cereal Rye (25 lb/ac) + Crimson Clover (5 lb/ac) nurse cover on fresh SW bund berms · 1/3 dormant Rabbitbrush coppice (Yr 4+)",
            seeding_rate: "30 lb/ac nurse mulch broadcast immediately after shaping SW-facing berms",
            fukuoka_method: "Single-pass Yeomans non-inversion subsoiler (0.5–1% grade valley→ridge); never plow prairie topsoil. Winter coppice of mature Rabbitbrush stimulates 2–5% rubber latex regrowth.",
            sourcing: "Local Natrona County skid-steer/subsoiler + Wind River Seed cover mix",
            css_color: "#f97316",
            fill_rgba: [0.96, 0.44, 0.14, 0.36],
            border_rgba: [1.0, 0.62, 0.28, 1.0],
            focus_x: 4.0,
            focus_z: 8.0,
            focus_dist: 200.0,
            polygons: vec![vec![
                [-92.0, 42.0],
                [-56.0, 84.0],
                [90.0, 40.0],
                [96.0, -110.0],
                [-42.0, -76.0],
            ]],
        },
    ]
}

/// Deterministic lightweight PRNG (xorshift32) for organic wabi-sabi jitter without pulling `rand`.
struct Rng(u32);
impl Rng {
    fn next_f32(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        (x as f32) / (u32::MAX as f32)
    }
    fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.next_f32()
    }
}

fn too_close_to_structures(x: f32, z: f32, design: &PropertyDesign) -> bool {
    let checks: [(f32, f32, f32); 9] = [
        (design.base.house.x, design.base.house.z, 17.0),
        (design.base.shop.x, design.base.shop.z, 15.0),
        (design.greenhouse.x, design.greenhouse.z, 12.5),
        (design.roundpen.x, design.roundpen.z, design.roundpen.diameter_m * 0.5 + 4.5),
        (design.rabbit_den.x, design.rabbit_den.z, 9.5),
        (design.agrisolar_pool.x, design.agrisolar_pool.z, 12.5),
        (design.jungle_gym.x, design.jungle_gym.z, 9.0),
        (-52.0, 52.0, 9.0),  // 3-sided loafing barn
        (84.0, 48.0, 10.0),  // Buck pen
    ];
    for (sx, sz, r) in checks {
        let dx = x - sx;
        let dz = z - sz;
        if dx * dx + dz * dz < r * r {
            return true;
        }
    }
    false
}

/// Generate procedural 3D plant instances at all suggested masterplan locations,
/// clipped strictly inside the surveyed 20.0-acre Goose Creek parcel boundary.
pub fn generate_masterplan_plants(
    terrain: &TerrainData,
    design: &PropertyDesign,
) -> Vec<PlantInstance> {
    let parcel = &terrain.gis.parcel_polygon_m;
    let mut rng = Rng(0x6005_EC2E);
    let mut plants = Vec::with_capacity(240);

    let mut try_push = |x: f32, z: f32, species: PlantSpecies, rng: &mut Rng| {
        if !point_in_polygon(x, z, parcel) || too_close_to_structures(x, z, design) {
            return;
        }
        let (h, r) = match species {
            PlantSpecies::PonderosaPine => (rng.range(6.4, 8.6), rng.range(2.1, 2.8)),
            PlantSpecies::RockyMtnJuniper => (rng.range(4.2, 5.8), rng.range(1.6, 2.2)),
            PlantSpecies::CaraganaShrub => (rng.range(2.8, 3.9), rng.range(1.5, 2.1)),
            PlantSpecies::BuffaloberrySaltbush => (rng.range(2.0, 3.1), rng.range(1.4, 1.9)),
            PlantSpecies::RubberRabbitbrush => (rng.range(1.3, 2.0), rng.range(1.2, 1.7)),
            PlantSpecies::FoodForestTree => (rng.range(4.6, 6.8), rng.range(2.2, 3.1)),
            PlantSpecies::BerryShrub => (rng.range(1.8, 2.8), rng.range(1.2, 1.8)),
        };
        plants.push(PlantInstance {
            x,
            z,
            height_m: h,
            radius_m: r,
            species,
            yaw_rad: rng.range(0.0, std::f32::consts::TAU),
        });
    };

    // Helper: sample along a polyline with lateral offset and spacing
    let mut sample_polyline = |pts: &[[f32; 2]], spacing: f32, lat_offset: f32, jitter: f32, species_fn: &dyn Fn(usize) -> PlantSpecies| {
        let mut idx = 0usize;
        for w in pts.windows(2) {
            let dx = w[1][0] - w[0][0];
            let dz = w[1][1] - w[0][1];
            let len = (dx * dx + dz * dz).sqrt();
            if len < 1.0 {
                continue;
            }
            let steps = (len / spacing).floor() as usize;
            let nx = -dz / len;
            let nz = dx / len;
            for s in 0..=steps {
                let t = s as f32 / (steps.max(1) as f32);
                let x = w[0][0] + dx * t + nx * lat_offset + rng.range(-jitter, jitter);
                let z = w[0][1] + dz * t + nz * lat_offset + rng.range(-jitter, jitter);
                try_push(x, z, species_fn(idx), &mut rng);
                idx += 1;
            }
        }
    };

    // 1. Primary 4-Row W/SW Living Snow Fence & Privacy Shelterbelt (strictly inside tightened W/SW boundary)
    let primary_belt = [
        [-136.0, -34.0],
        [-134.0, -18.0],
        [-104.0, 42.0],
        [-86.0, 76.0],
        [-62.0, 122.0],
        [-48.0, 144.0],
        [-22.0, 137.0],
        [4.0, 133.0],
    ];
    // Row 1 (outer windward): Rubber Rabbitbrush + Fourwing Saltbush
    sample_polyline(&primary_belt, 13.0, 4.0, 1.3, &|i| {
        if i % 2 == 0 { PlantSpecies::RubberRabbitbrush } else { PlantSpecies::BuffaloberrySaltbush }
    });
    // Row 2: Caragana N-fixing shrub screen
    sample_polyline(&primary_belt, 13.5, 0.5, 1.2, &|_| PlantSpecies::CaraganaShrub);
    // Row 3: Rocky Mountain Juniper dense evergreen snow catch
    sample_polyline(&primary_belt, 15.0, -3.5, 1.3, &|_| PlantSpecies::RockyMtnJuniper);
    // Row 4 (inner leeward): Ponderosa Pine tall canopy + occasional Juniper
    sample_polyline(&primary_belt, 17.5, -7.8, 1.5, &|i| {
        if i % 3 == 0 { PlantSpecies::RockyMtnJuniper } else { PlantSpecies::PonderosaPine }
    });

    // 2. Three Mid-Field Porous Snow-Spread Strips (NW–SE, perpendicular to SW wind)
    let mid_strips: [&[[f32; 2]]; 3] = [
        &[[-30.0, -72.0], [18.0, -92.0], [96.0, -108.0]],
        &[[-102.0, 18.0], [-32.0, -26.0], [48.0, -68.0], [104.0, -86.0]],
        &[[-64.0, 86.0], [-8.0, 42.0], [62.0, 4.0], [100.0, -18.0]],
    ];
    for strip in mid_strips {
        sample_polyline(strip, 14.5, 0.0, 1.9, &|i| match i % 4 {
            0 => PlantSpecies::CaraganaShrub,
            1 => PlantSpecies::RockyMtnJuniper,
            2 => PlantSpecies::BuffaloberrySaltbush,
            _ => PlantSpecies::CaraganaShrub,
        });
    }

    // 3. Rubber Rabbitbrush (Ericameria nauseosa) Golden Latex Belt along dry [283] SW breaks
    let rb_breaks = [[-96.0, 34.0], [-72.0, 80.0], [-48.0, 126.0]];
    sample_polyline(&rb_breaks, 10.5, 0.0, 2.0, &|_| PlantSpecies::RubberRabbitbrush);
    sample_polyline(&rb_breaks, 13.5, -5.5, 2.0, &|_| PlantSpecies::RubberRabbitbrush);

    // 4. North Creekside Haverdad [194] Wabi-Sabi Food Forest Guilds (strictly south of creek easement)
    let guild_centers: [(f32, f32); 11] = [
        (-130.0, -34.0),
        (-102.0, -38.0),
        (-74.0, -46.0),
        (-48.0, -56.0),
        (-30.0, -78.0),
        (-10.0, -102.0),
        (20.0, -106.0),
        (52.0, -106.0),
        (80.0, -118.0),
        (106.0, -126.0),
        (122.0, -122.0),
    ];
    for (i, (gx, gz)) in guild_centers.iter().enumerate() {
        // Central overstory food-forest tree (Mulberry / Bur Oak / Honey Locust)
        try_push(*gx, *gz, PlantSpecies::FoodForestTree, &mut rng);
        // Wabi-sabi irregular cluster of 3–4 berry & N-fixing nurse shrubs around each tree
        let shrubs = 3 + (i % 2);
        for k in 0..shrubs {
            let ang = (k as f32 / shrubs as f32) * std::f32::consts::TAU + rng.range(-0.4, 0.4);
            let dist = rng.range(4.2, 8.2);
            let sp = if k == 0 {
                PlantSpecies::CaraganaShrub
            } else {
                PlantSpecies::BerryShrub
            };
            try_push(gx + ang.cos() * dist, gz + ang.sin() * dist, sp, &mut rng);
        }
    }

    plants
}

/// Export the full Goose Creek planting calendar & broadcast mixes as CSV.
pub fn planting_calendar_csv() -> String {
    let mut s = String::from(
        "Code,Phase,Window,SoilTarget,SpeciesAndBroadcastMix,SeedingRate,FukuokaMethod,Sourcing\n",
    );
    for z in planting_zones() {
        s.push_str(&format!(
            "\"{}\",\"{}\",\"{}\",\"{}\",\"{}\",\"{}\",\"{}\",\"{}\"\n",
            z.code,
            z.title,
            z.window,
            z.soil_target,
            z.mix_summary,
            z.seeding_rate,
            z.fukuoka_method,
            z.sourcing
        ));
    }
    s
}
