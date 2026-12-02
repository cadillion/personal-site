use glam::Vec3;

/// Casper, WY solar coordinates for Goose Creek
pub const LAT_DEG: f32 = 42.796414;
#[allow(dead_code)]
pub const LON_DEG: f32 = -106.127043;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SunState {
    pub day_of_year: u32,
    pub local_hour: f32,
    pub elevation_deg: f32,
    pub azimuth_deg: f32, // 0 = North, 90 = East, 180 = South, 270 = West
    pub direction: Vec3,  // Unit vector pointing FROM scene TOWARD sun (+X East, -Z North, +Y Up)
    pub sun_color: Vec3,
    pub sky_color: Vec3,
    pub ambient_color: Vec3,
}

impl SunState {
    /// Compute solar position for Casper, WY given day of year (1..=365) and local solar hour (0..24).
    pub fn compute(day_of_year: u32, local_hour: f32) -> Self {
        let lat = LAT_DEG.to_radians();
        // Solar declination (Spencer / Cooper approximation)
        let decl = (23.45_f32
            * ((360.0 / 365.0) * (284.0 + day_of_year as f32))
                .to_radians()
                .sin())
        .to_radians();

        // Hour angle: 0 at solar noon (12.0), -15 deg/hr morning, +15 deg/hr afternoon
        let h_angle = ((local_hour - 12.0) * 15.0).to_radians();

        let sin_alt = lat.sin() * decl.sin() + lat.cos() * decl.cos() * h_angle.cos();
        let alt = sin_alt.clamp(-1.0, 1.0).asin();
        let elev_deg = alt.to_degrees();

        let cos_az = ((decl.sin() - alt.sin() * lat.sin()) / (alt.cos() * lat.cos()).max(1e-5))
            .clamp(-1.0, 1.0);
        let mut az = cos_az.acos().to_degrees();
        if h_angle > 0.0 {
            az = 360.0 - az;
        }

        // Convert compass azimuth (0=N, 90=E, 180=S, 270=W) into (+X East, -Z North, +Y Up)
        let az_rad = az.to_radians();
        let clamped_alt = alt.max(0.06); // keep slight light elevation near horizon for crisp shadows
        let dir = Vec3::new(
            clamped_alt.cos() * az_rad.sin(),
            clamped_alt.sin(),
            -clamped_alt.cos() * az_rad.cos(),
        )
        .normalize();

        // Sky & sun color temperature curve
        let t = ((elev_deg - 2.0) / 30.0).clamp(0.0, 1.0);
        let night = ((elev_deg + 8.0) / 10.0).clamp(0.0, 1.0);

        let sun_color = Vec3::new(1.0, 0.56, 0.28).lerp(Vec3::new(1.0, 0.96, 0.90), t) * night;
        let sky_color = Vec3::new(0.08, 0.11, 0.20)
            .lerp(Vec3::new(0.84, 0.54, 0.36), night * (1.0 - t))
            .lerp(Vec3::new(0.45, 0.68, 0.92), t * night);
        let ambient_color = Vec3::new(0.10, 0.13, 0.20).lerp(Vec3::new(0.36, 0.42, 0.50), night);

        Self {
            day_of_year,
            local_hour,
            elevation_deg: elev_deg,
            azimuth_deg: az,
            direction: dir,
            sun_color,
            sky_color,
            ambient_color,
        }
    }

    pub fn date_label(&self) -> String {
        const MONTHS: [(&str, u32); 12] = [
            ("Jan", 31),
            ("Feb", 28),
            ("Mar", 31),
            ("Apr", 30),
            ("May", 31),
            ("Jun", 30),
            ("Jul", 31),
            ("Aug", 31),
            ("Sep", 30),
            ("Oct", 31),
            ("Nov", 30),
            ("Dec", 31),
        ];
        let mut d = self.day_of_year.clamp(1, 365);
        for (name, days) in MONTHS {
            if d <= days {
                return format!("{} {}", name, d);
            }
            d -= days;
        }
        "Dec 31".to_string()
    }

    pub fn time_label(&self) -> String {
        let total_min = (self.local_hour * 60.0).round() as u32;
        let h24 = (total_min / 60) % 24;
        let m = total_min % 60;
        let (h12, ampm) = match h24 {
            0 => (12, "AM"),
            1..=11 => (h24, "AM"),
            12 => (12, "PM"),
            _ => (h24 - 12, "PM"),
        };
        format!("{}:{:02} {}", h12, m, ampm)
    }
}

/// Estimate Casper, WY annual solar generation (kWh/yr) for the agrisolar canopy.
/// Casper receives ~5.45 kWh/m^2/day average GHI (high-altitude 5,300 ft clear-sky advantage!).
pub fn estimate_agrisolar_kwh_yr(
    panel_count: u32,
    panel_wattage: u32,
    tilt_deg: f32,
) -> (f32, f32) {
    let kw_dc = (panel_count * panel_wattage) as f32 / 1000.0;
    // Optimal fixed tilt at 42.8°N is ~35°; slight penalty away from optimal, +8% bifacial albedo gain over water/stone
    let tilt_factor = (1.0 - ((tilt_deg - 35.0).abs() * 0.003)).clamp(0.82, 1.0);
    let bifacial_bonus = 1.08;
    let system_derate = 0.84;
    let peak_sun_hours_day = 5.45;
    let annual_kwh = kw_dc * peak_sun_hours_day * 365.0 * tilt_factor * bifacial_bonus * system_derate;
    (kw_dc, annual_kwh)
}
