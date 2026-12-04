use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HouseSpec {
    pub label: String,
    pub x: f32,
    pub z: f32,
    pub yaw_deg: f32,
    pub length_m: f32,
    pub width_m: f32,
    pub basement_height_m: f32,
    pub main_height_m: f32,
    pub loft_height_m: f32,
    pub deck_width_m: f32,
    pub deck_wrap_west_m: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ShopSpec {
    pub label: String,
    pub x: f32,
    pub z: f32,
    pub yaw_deg: f32,
    pub length_m: f32,
    pub width_m: f32,
    pub wall_height_m: f32,
    pub roof_rise_m: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BaseProperty {
    pub address: String,
    pub apn: String,
    pub acres: f32,
    pub house: HouseSpec,
    pub shop: ShopSpec,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SolariumMod {
    pub enabled: bool,
    pub label: String,
    pub enclose_north_deck: bool,
    pub enclose_west_return: bool,
    pub glazing_height_m: f32,
    pub roof_slope_deg: f32,
    pub triple_pane_low_e: bool,
    pub thermal_mass_tile: bool,
    pub operable_roof_vents: u32,
    pub integrated_planter_benches: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GreenhouseMod {
    pub enabled: bool,
    pub label: String,
    pub x: f32,
    pub z: f32,
    pub yaw_deg: f32,
    pub length_m: f32,
    pub width_m: f32,
    pub ridge_height_m: f32,
    pub berm_depth_m: f32,
    pub thermal_water_barrels: u32,
    pub raised_bed_rows: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RoundpenMod {
    pub enabled: bool,
    pub label: String,
    pub x: f32,
    pub z: f32,
    pub diameter_m: f32,
    pub fence_height_m: f32,
    pub panel_count: u32,
    pub footing_depth_m: f32,
    pub gate_azimuth_deg: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RabbitDenMod {
    pub enabled: bool,
    pub label: String,
    pub x: f32,
    pub z: f32,
    pub yaw_deg: f32,
    pub length_m: f32,
    pub width_m: f32,
    pub ceiling_height_m: f32,
    pub earth_cover_m: f32,
    pub ramp_length_m: f32,
    pub vent_stacks: u32,
    pub nesting_bays: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AgrisolarPoolMod {
    pub enabled: bool,
    pub label: String,
    pub x: f32,
    pub z: f32,
    pub yaw_deg: f32,
    pub swim_length_m: f32,
    pub swim_width_m: f32,
    pub swim_depth_m: f32,
    pub regen_width_m: f32,
    pub canopy_clearance_m: f32,
    pub panel_rows: u32,
    pub panels_per_row: u32,
    pub panel_wattage: u32,
    pub panel_tilt_deg: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct JungleGymMod {
    pub enabled: bool,
    pub label: String,
    pub x: f32,
    pub z: f32,
    pub yaw_deg: f32,
    pub footprint_length_m: f32,
    pub footprint_width_m: f32,
    pub calisthenics_height_m: f32,
    pub play_tower_height_m: f32,
    pub safety_mulch_depth_m: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BundSpec {
    pub x: f32,
    pub z: f32,
    pub radius_m: f32,
    pub berm_height_m: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PrairieBundsMod {
    pub enabled: bool,
    pub label: String,
    pub auto_align_contours: bool,
    pub show_moisture_plumes: bool,
    pub native_seed_lbs_per_bund: f32,
    pub bunds: Vec<BundSpec>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PropertyDesign {
    pub base: BaseProperty,
    pub solarium: SolariumMod,
    pub greenhouse: GreenhouseMod,
    pub roundpen: RoundpenMod,
    pub rabbit_den: RabbitDenMod,
    pub agrisolar_pool: AgrisolarPoolMod,
    pub jungle_gym: JungleGymMod,
    pub prairie_bunds: PrairieBundsMod,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EntityId {
    House,
    Shop,
    Solarium,
    Greenhouse,
    Roundpen,
    RabbitDen,
    AgrisolarPool,
    JungleGym,
    PrairieBunds,
}

impl EntityId {
    pub fn label(&self) -> &'static str {
        match self {
            EntityId::House => "2008 Custom Log Home",
            EntityId::Shop => "40x60 Detached Workshop",
            EntityId::Solarium => "Deck → Solarium",
            EntityId::Greenhouse => "60-ft Geodesic Aquaponic Walipini",
            EntityId::Roundpen => "60-ft Roundpen",
            EntityId::RabbitDen => "Underground Rabbit Den",
            EntityId::AgrisolarPool => "Permaculture Pool + Agrisolar",
            EntityId::JungleGym => "Outdoor Jungle Gym",
            EntityId::PrairieBunds => "Prairie Re-Greening Bunds",
        }
    }
}

impl PropertyDesign {
    /// Load the declarative master plan directly from the git-tracked `design/*.toml` files.
    pub fn from_repo_design() -> Self {
        let base: BaseProperty = toml::from_str(include_str!("../design/base_property.toml"))
            .expect("valid design/base_property.toml");
        let solarium: SolariumMod = toml::from_str(include_str!("../design/mods/solarium.toml"))
            .expect("valid design/mods/solarium.toml");
        let greenhouse: GreenhouseMod =
            toml::from_str(include_str!("../design/mods/greenhouse.toml"))
                .expect("valid design/mods/greenhouse.toml");
        let roundpen: RoundpenMod = toml::from_str(include_str!("../design/mods/roundpen.toml"))
            .expect("valid design/mods/roundpen.toml");
        let rabbit_den: RabbitDenMod =
            toml::from_str(include_str!("../design/mods/rabbit_den.toml"))
                .expect("valid design/mods/rabbit_den.toml");
        let agrisolar_pool: AgrisolarPoolMod =
            toml::from_str(include_str!("../design/mods/agrisolar_pool.toml"))
                .expect("valid design/mods/agrisolar_pool.toml");
        let jungle_gym: JungleGymMod =
            toml::from_str(include_str!("../design/mods/jungle_gym.toml"))
                .expect("valid design/mods/jungle_gym.toml");
        let prairie_bunds: PrairieBundsMod =
            toml::from_str(include_str!("../design/mods/prairie_bunds.toml"))
                .expect("valid design/mods/prairie_bunds.toml");

        Self {
            base,
            solarium,
            greenhouse,
            roundpen,
            rabbit_den,
            agrisolar_pool,
            jungle_gym,
            prairie_bunds,
        }
    }

    /// Existing as-built property baseline (all new modifications disabled).
    pub fn existing_as_built() -> Self {
        let mut d = Self::from_repo_design();
        d.solarium.enabled = false;
        d.greenhouse.enabled = false;
        d.roundpen.enabled = false;
        d.rabbit_den.enabled = false;
        d.agrisolar_pool.enabled = false;
        d.jungle_gym.enabled = false;
        d.prairie_bunds.enabled = false;
        d
    }

    /// Export the entire design as a multi-file TOML bundle ready to commit to `design/*.toml`.
    pub fn export_toml_bundle(&self) -> String {
        let mut out = String::new();
        out.push_str("# === design/base_property.toml ===\n");
        out.push_str(&toml::to_string_pretty(&self.base).unwrap_or_default());
        out.push_str("\n# === design/mods/solarium.toml ===\n");
        out.push_str(&toml::to_string_pretty(&self.solarium).unwrap_or_default());
        out.push_str("\n# === design/mods/greenhouse.toml ===\n");
        out.push_str(&toml::to_string_pretty(&self.greenhouse).unwrap_or_default());
        out.push_str("\n# === design/mods/roundpen.toml ===\n");
        out.push_str(&toml::to_string_pretty(&self.roundpen).unwrap_or_default());
        out.push_str("\n# === design/mods/rabbit_den.toml ===\n");
        out.push_str(&toml::to_string_pretty(&self.rabbit_den).unwrap_or_default());
        out.push_str("\n# === design/mods/agrisolar_pool.toml ===\n");
        out.push_str(&toml::to_string_pretty(&self.agrisolar_pool).unwrap_or_default());
        out.push_str("\n# === design/mods/jungle_gym.toml ===\n");
        out.push_str(&toml::to_string_pretty(&self.jungle_gym).unwrap_or_default());
        out.push_str("\n# === design/mods/prairie_bunds.toml ===\n");
        out.push_str(&toml::to_string_pretty(&self.prairie_bunds).unwrap_or_default());
        out
    }

    /// Deterministic lightweight hash for commit IDs.
    pub fn short_fingerprint(&self) -> String {
        let s = serde_json::to_string(self).unwrap_or_default();
        let mut h: u64 = 0xcbf29ce484222325;
        for b in s.as_bytes() {
            h ^= *b as u64;
            h = h.wrapping_mul(0x100000001b3);
        }
        format!("{:07x}", h & 0x0fffffff)
    }
}
