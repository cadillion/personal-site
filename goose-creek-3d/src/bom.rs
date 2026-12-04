use crate::model::PropertyDesign;
use crate::solar::estimate_agrisolar_kwh_yr;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BomItem {
    pub category: String,
    pub item: String,
    pub spec: String,
    pub quantity: f32,
    pub unit: String,
    pub unit_cost_usd: f32,
}

impl BomItem {
    pub fn total_usd(&self) -> f32 {
        self.quantity * self.unit_cost_usd
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BomCategorySummary {
    pub category: String,
    pub enabled: bool,
    pub subtotal_usd: f32,
    pub items: Vec<BomItem>,
    pub highlight_metric: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BomReport {
    pub categories: Vec<BomCategorySummary>,
    pub grand_total_usd: f32,
    pub total_excavation_cy: f32,
    pub agrisolar_kw_dc: f32,
    pub agrisolar_kwh_yr: f32,
    pub bund_capture_gallons_storm: f32,
    pub bund_regreened_sqft: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BomDiffLine {
    pub category: String,
    pub item: String,
    pub unit: String,
    pub qty_before: f32,
    pub qty_after: f32,
    pub cost_delta_usd: f32,
}

const M_TO_FT: f32 = 3.28084;
const M2_TO_SQFT: f32 = 10.7639;
const M3_TO_CY: f32 = 1.30795;

impl BomReport {
    pub fn compute(design: &PropertyDesign) -> Self {
        let mut categories = Vec::new();
        let mut total_excavation_cy = 0.0_f32;
        let mut agrisolar_kw_dc = 0.0_f32;
        let mut agrisolar_kwh_yr = 0.0_f32;
        let mut bund_capture_gallons_storm = 0.0_f32;
        let mut bund_regreened_sqft = 0.0_f32;

        // 1. Deck -> Solarium Conversion
        {
            let s = &design.solarium;
            let h = &design.base.house;
            let mut items = Vec::new();
            let mut floor_sqft = 0.0_f32;
            if s.enabled {
                let mut perim_m = 0.0_f32;
                let mut roof_m2 = 0.0_f32;
                if s.enclose_north_deck {
                    let area = h.length_m * h.deck_width_m;
                    floor_sqft += area * M2_TO_SQFT;
                    roof_m2 += area / s.roof_slope_deg.to_radians().cos().max(0.5);
                    perim_m += h.length_m + 2.0 * h.deck_width_m;
                }
                if s.enclose_west_return {
                    let area = h.width_m * h.deck_wrap_west_m;
                    floor_sqft += area * M2_TO_SQFT;
                    roof_m2 += area / s.roof_slope_deg.to_radians().cos().max(0.5);
                    perim_m += h.width_m + h.deck_wrap_west_m;
                }
                let wall_glazing_sqft = (perim_m * s.glazing_height_m) * M2_TO_SQFT;
                let roof_glazing_sqft = roof_m2 * M2_TO_SQFT;
                let glass_rate = if s.triple_pane_low_e { 64.0 } else { 44.0 };
                let glass_spec = if s.triple_pane_low_e {
                    "Triple-pane Low-E argon tempered (Casper snow-load rated)"
                } else {
                    "Double-pane Low-E tempered"
                };

                items.push(BomItem {
                    category: "Deck → Solarium".into(),
                    item: "Insulated Structural Glazing".into(),
                    spec: glass_spec.into(),
                    quantity: (wall_glazing_sqft + roof_glazing_sqft).round(),
                    unit: "sq ft".into(),
                    unit_cost_usd: glass_rate,
                });
                items.push(BomItem {
                    category: "Deck → Solarium".into(),
                    item: "Glulam / Douglas Fir Timber Framing".into(),
                    spec: "6x6 posts + thermal-break aluminum mullion caps".into(),
                    quantity: (perim_m * M_TO_FT * 2.4).round(),
                    unit: "lin ft".into(),
                    unit_cost_usd: 26.0,
                });
                items.push(BomItem {
                    category: "Deck → Solarium".into(),
                    item: "Deck Joist Reinforcement & Footings".into(),
                    spec: "Helical piers & sistered LVL rim beams for snow load".into(),
                    quantity: (floor_sqft / 40.0).ceil(),
                    unit: "piers".into(),
                    unit_cost_usd: 420.0,
                });
                if s.thermal_mass_tile {
                    items.push(BomItem {
                        category: "Deck → Solarium".into(),
                        item: "Dark Slate Thermal-Mass Flooring".into(),
                        spec: "1.5 in mortar bed + dark honed slate over radiant mat".into(),
                        quantity: floor_sqft.round(),
                        unit: "sq ft".into(),
                        unit_cost_usd: 19.5,
                    });
                }
                if s.operable_roof_vents > 0 {
                    items.push(BomItem {
                        category: "Deck → Solarium".into(),
                        item: "Wax-Piston Auto-Operable Skylight Vents".into(),
                        spec: "Passive thermal-actuated ridge exhaust vents".into(),
                        quantity: s.operable_roof_vents as f32,
                        unit: "ea".into(),
                        unit_cost_usd: 680.0,
                    });
                }
                if s.integrated_planter_benches {
                    items.push(BomItem {
                        category: "Deck → Solarium".into(),
                        item: "Cedar Planter & Thermal-Mass Benches".into(),
                        spec: "Waterproofed cedar beds along perimeter knee wall".into(),
                        quantity: (perim_m * M_TO_FT * 0.65).round(),
                        unit: "lin ft".into(),
                        unit_cost_usd: 65.0,
                    });
                }
            }
            let subtotal = items.iter().map(|i| i.total_usd()).sum();
            categories.push(BomCategorySummary {
                category: "Deck → Solarium".into(),
                enabled: s.enabled,
                subtotal_usd: subtotal,
                items,
                highlight_metric: format!("{:.0} sq ft enclosed passive-solar living space", floor_sqft),
            });
        }

        // 2. Passive-Solar Walipini Greenhouse
        {
            let g = &design.greenhouse;
            let mut items = Vec::new();
            let floor_sqft = g.length_m * g.width_m * M2_TO_SQFT;
            if g.enabled {
                let exc_cy = (g.length_m * g.width_m * g.berm_depth_m * 1.15) * M3_TO_CY;
                total_excavation_cy += exc_cy;
                let south_glazing_sqft = (g.length_m * (g.width_m * 0.72 + g.ridge_height_m * 0.85)) * M2_TO_SQFT;
                let north_wall_sqft = (g.length_m * (g.ridge_height_m + g.berm_depth_m)) * M2_TO_SQFT;

                items.push(BomItem {
                    category: "Passive-Solar Greenhouse".into(),
                    item: "Walipini Pit Excavation & Insulated Stem Wall".into(),
                    spec: "3-ft sunken trench along Shop South wall + French drain + R-20 rigid foam".into(),
                    quantity: (exc_cy * 10.0).round() / 10.0,
                    unit: "cu yd".into(),
                    unit_cost_usd: 28.0,
                });
                items.push(BomItem {
                    category: "Passive-Solar Greenhouse".into(),
                    item: "16mm Twin-Wall Polycarbonate Geodesic Glazing".into(),
                    spec: "UV-stabilized hail-resistant curved sheets meeting Shop 14-ft eave".into(),
                    quantity: south_glazing_sqft.round(),
                    unit: "sq ft".into(),
                    unit_cost_usd: 8.75,
                });
                items.push(BomItem {
                    category: "Passive-Solar Greenhouse".into(),
                    item: "Shop-Wall Ledger Interface & Thermal Flashing".into(),
                    spec: "Waterproof shop-wall tie-in, EPDM flashing & thermal insulation".into(),
                    quantity: north_wall_sqft.round(),
                    unit: "sq ft".into(),
                    unit_cost_usd: 16.0,
                });
                items.push(BomItem {
                    category: "Passive-Solar Greenhouse".into(),
                    item: "Galvanized Steel Geodesic Half-Tunnel Strut Frame".into(),
                    spec: "Triangulated 10-bay geodesic arch ribs (115 mph WY wind / 45 psf snow)".into(),
                    quantity: (floor_sqft * 1.4).round(),
                    unit: "lbs".into(),
                    unit_cost_usd: 3.8,
                });
                items.push(BomItem {
                    category: "Passive-Solar Greenhouse".into(),
                    item: "Aquaponic Fish Heatsink Tanks & Hydronic Bed Radiators".into(),
                    spec: "Matte-black 500-gal fish tanks (~1,500 gal) + PEX radiator loops + biofilter".into(),
                    quantity: g.thermal_water_barrels as f32,
                    unit: "100-gal eq".into(),
                    unit_cost_usd: 145.0,
                });
                items.push(BomItem {
                    category: "Passive-Solar Greenhouse".into(),
                    item: "Aquaponic Gravel Grow Beds & Plumbing".into(),
                    spec: format!("{} full-length 60-ft flood-and-drain grow beds + bell siphons", g.raised_bed_rows),
                    quantity: (g.raised_bed_rows as f32 * g.length_m * 0.88 * M_TO_FT).round(),
                    unit: "lin ft".into(),
                    unit_cost_usd: 26.0,
                });
            }
            let subtotal = items.iter().map(|i| i.total_usd()).sum();
            categories.push(BomCategorySummary {
                category: "Passive-Solar Greenhouse".into(),
                enabled: g.enabled,
                subtotal_usd: subtotal,
                items,
                highlight_metric: format!("{:.0} sq ft growing floor · {} thermal barrels", floor_sqft, g.thermal_water_barrels),
            });
        }

        // 3. Roundpen
        {
            let r = &design.roundpen;
            let mut items = Vec::new();
            let diam_ft = r.diameter_m * M_TO_FT;
            if r.enabled {
                let area_m2 = std::f32::consts::PI * (r.diameter_m * 0.5).powi(2);
                let footing_cy = area_m2 * r.footing_depth_m * M3_TO_CY;
                let base_cy = area_m2 * 0.12 * M3_TO_CY;
                total_excavation_cy += base_cy * 0.5;

                items.push(BomItem {
                    category: "Roundpen".into(),
                    item: "Heavy-Duty 6-Rail Steel Corral Panels".into(),
                    spec: format!("{:.1} ft tall 14-ga powder-coated pipe panels", r.fence_height_m * M_TO_FT),
                    quantity: r.panel_count as f32,
                    unit: "panels".into(),
                    unit_cost_usd: 235.0,
                });
                items.push(BomItem {
                    category: "Roundpen".into(),
                    item: "Walk-Through Bow Gate (6 ft)".into(),
                    spec: "Heavy steel overhead bow gate with slam latch".into(),
                    quantity: 1.0,
                    unit: "ea".into(),
                    unit_cost_usd: 540.0,
                });
                items.push(BomItem {
                    category: "Roundpen".into(),
                    item: "Compacted Road-Base Subgrade".into(),
                    spec: "4 in crowned crushed limestone drainage base".into(),
                    quantity: base_cy.round(),
                    unit: "cu yd".into(),
                    unit_cost_usd: 42.0,
                });
                items.push(BomItem {
                    category: "Roundpen".into(),
                    item: "Washed Arena Sand Footing".into(),
                    spec: format!("{:.0} in depth equine footing", r.footing_depth_m * 39.37),
                    quantity: footing_cy.round(),
                    unit: "cu yd".into(),
                    unit_cost_usd: 48.0,
                });
            }
            let subtotal = items.iter().map(|i| i.total_usd()).sum();
            categories.push(BomCategorySummary {
                category: "Roundpen".into(),
                enabled: r.enabled,
                subtotal_usd: subtotal,
                items,
                highlight_metric: format!("{:.0} ft diameter · {} panels", diam_ft, r.panel_count),
            });
        }

        // 4. Underground Rabbit Den
        {
            let d = &design.rabbit_den;
            let mut items = Vec::new();
            let area_sqft = d.length_m * d.width_m * M2_TO_SQFT;
            if d.enabled {
                let total_depth = d.ceiling_height_m + d.earth_cover_m + 0.3;
                let exc_cy = (d.length_m * d.width_m * total_depth
                    + d.ramp_length_m * 2.0 * (total_depth * 0.5))
                    * M3_TO_CY;
                total_excavation_cy += exc_cy;
                let wall_sqft = (2.0 * (d.length_m + d.width_m) * d.ceiling_height_m) * M2_TO_SQFT;
                let roof_slab_cy = (d.length_m * d.width_m * 0.22) * M3_TO_CY;

                items.push(BomItem {
                    category: "Underground Rabbit Den".into(),
                    item: "Subterranean Excavation & Backfill".into(),
                    spec: format!("{:.1} ft earth overburden + sloped entry trench", d.earth_cover_m * M_TO_FT),
                    quantity: exc_cy.round(),
                    unit: "cu yd".into(),
                    unit_cost_usd: 32.0,
                });
                items.push(BomItem {
                    category: "Underground Rabbit Den".into(),
                    item: "Reinforced CMU Retaining Walls & Floor Slab".into(),
                    spec: "Grouted 8 in CMU + #5 rebar + predator-proof slab".into(),
                    quantity: wall_sqft.round(),
                    unit: "sq ft".into(),
                    unit_cost_usd: 26.0,
                });
                items.push(BomItem {
                    category: "Underground Rabbit Den".into(),
                    item: "Earth-Load Concrete Roof Deck + EPDM Membrane".into(),
                    spec: "Structural concrete lid waterproofed for 4 ft soil cover".into(),
                    quantity: (roof_slab_cy * 10.0).round() / 10.0,
                    unit: "cu yd".into(),
                    unit_cost_usd: 340.0,
                });
                items.push(BomItem {
                    category: "Underground Rabbit Den".into(),
                    item: "Passive Geothermal Earth-Tube Vent Stacks".into(),
                    spec: "8 in HDPE buried intake + turbine exhaust stacks w/ mesh".into(),
                    quantity: d.vent_stacks as f32,
                    unit: "stacks".into(),
                    unit_cost_usd: 310.0,
                });
                items.push(BomItem {
                    category: "Underground Rabbit Den".into(),
                    item: "Modular Nesting Alcoves & Colony Runs".into(),
                    spec: "Removable cedar/wire hutch bays with cleanout trays".into(),
                    quantity: d.nesting_bays as f32,
                    unit: "bays".into(),
                    unit_cost_usd: 145.0,
                });
            }
            let subtotal = items.iter().map(|i| i.total_usd()).sum();
            categories.push(BomCategorySummary {
                category: "Underground Rabbit Den".into(),
                enabled: d.enabled,
                subtotal_usd: subtotal,
                items,
                highlight_metric: format!("{:.0} sq ft buried warren · {:.1} ft earth cover", area_sqft, d.earth_cover_m * M_TO_FT),
            });
        }

        // 5. Permaculture Self-Cleaning Swimming Pool + Agrisolar Shade Canopy
        {
            let p = &design.agrisolar_pool;
            let mut items = Vec::new();
            let panel_count = p.panel_rows * p.panels_per_row;
            if p.enabled {
                let (kw, kwh) = estimate_agrisolar_kwh_yr(panel_count, p.panel_wattage, p.panel_tilt_deg);
                agrisolar_kw_dc = kw;
                agrisolar_kwh_yr = kwh;

                let swim_vol_m3 = p.swim_length_m * p.swim_width_m * p.swim_depth_m;
                let regen_area_m2 = p.swim_length_m * p.regen_width_m;
                let regen_vol_m3 = regen_area_m2 * 0.75;
                let exc_cy = (swim_vol_m3 + regen_vol_m3) * 1.15 * M3_TO_CY;
                total_excavation_cy += exc_cy;

                let liner_sqft = ((p.swim_length_m + 3.0) * (p.swim_width_m + p.regen_width_m + 4.5)) * M2_TO_SQFT;
                let gravel_cy = (regen_area_m2 * 0.55) * M3_TO_CY;
                let steel_posts = (p.panel_rows + 1) * 3;

                items.push(BomItem {
                    category: "Permaculture Pool + Agrisolar".into(),
                    item: "Pool & Bio-Regeneration Basin Excavation".into(),
                    spec: "Deep swim basin + terraced wetland regeneration zone".into(),
                    quantity: exc_cy.round(),
                    unit: "cu yd".into(),
                    unit_cost_usd: 34.0,
                });
                items.push(BomItem {
                    category: "Permaculture Pool + Agrisolar".into(),
                    item: "60-mil Fish-Safe EPDM Liner + Geotextile Underlay".into(),
                    spec: "NSF-certified chemical-free natural pool membrane".into(),
                    quantity: liner_sqft.round(),
                    unit: "sq ft".into(),
                    unit_cost_usd: 4.25,
                });
                items.push(BomItem {
                    category: "Permaculture Pool + Agrisolar".into(),
                    item: "Washed Zeolite & Lava-Rock Biofilter Gravel".into(),
                    spec: "High-surface-area nitrifying wetland filter media".into(),
                    quantity: gravel_cy.round(),
                    unit: "cu yd".into(),
                    unit_cost_usd: 92.0,
                });
                items.push(BomItem {
                    category: "Permaculture Pool + Agrisolar".into(),
                    item: "Native Wyoming Aquatic Bio-Filter Plants + Pump".into(),
                    spec: "Sedges, rushes, irises, skimmer, low-watt variable DC pump".into(),
                    quantity: 1.0,
                    unit: "kit".into(),
                    unit_cost_usd: 3850.0,
                });
                items.push(BomItem {
                    category: "Permaculture Pool + Agrisolar".into(),
                    item: format!("{}W Bifacial Agrisolar PV Modules", p.panel_wattage),
                    spec: format!("{} rows x {} panels ({:.2} kW DC, shaded pool canopy)", p.panel_rows, p.panels_per_row, kw),
                    quantity: panel_count as f32,
                    unit: "panels".into(),
                    unit_cost_usd: 245.0,
                });
                items.push(BomItem {
                    category: "Permaculture Pool + Agrisolar".into(),
                    item: "Elevated Structural Steel Agrisolar Pergola".into(),
                    spec: format!("{:.1} ft clearance · 115 mph WY wind-rated columns & purlins", p.canopy_clearance_m * M_TO_FT),
                    quantity: steel_posts as f32,
                    unit: "bents/posts".into(),
                    unit_cost_usd: 890.0,
                });
                items.push(BomItem {
                    category: "Permaculture Pool + Agrisolar".into(),
                    item: "Hybrid Inverter, Racking, Conduit & Tie-In".into(),
                    spec: "12 kW split-phase hybrid inverter + rapid shutdown + wiring".into(),
                    quantity: 1.0,
                    unit: "system".into(),
                    unit_cost_usd: 5400.0,
                });
            }
            let subtotal = items.iter().map(|i| i.total_usd()).sum();
            categories.push(BomCategorySummary {
                category: "Permaculture Pool + Agrisolar".into(),
                enabled: p.enabled,
                subtotal_usd: subtotal,
                items,
                highlight_metric: format!(
                    "{:.1} kW DC · ~{:.0} MWh/yr Casper yield",
                    agrisolar_kw_dc,
                    agrisolar_kwh_yr / 1000.0
                ),
            });
        }

        // 6. Outdoor Jungle Gym (Adult Calisthenics + Child Play)
        {
            let j = &design.jungle_gym;
            let mut items = Vec::new();
            let pad_sqft = j.footprint_length_m * j.footprint_width_m * M2_TO_SQFT;
            if j.enabled {
                let mulch_cy = (j.footprint_length_m * j.footprint_width_m * j.safety_mulch_depth_m) * M3_TO_CY;
                let border_lf = 2.0 * (j.footprint_length_m + j.footprint_width_m) * M_TO_FT;

                items.push(BomItem {
                    category: "Outdoor Jungle Gym".into(),
                    item: "Adult Calisthenics Rig (Galvanized Schedule-40 Steel)".into(),
                    spec: "Pull-up bars, salmon ladder, parallel dip bars, gymnastic rings".into(),
                    quantity: 1.0,
                    unit: "rig".into(),
                    unit_cost_usd: 3400.0,
                });
                items.push(BomItem {
                    category: "Outdoor Jungle Gym".into(),
                    item: "Cedar Play Fort, Climbing Wall & 3-Bay Swing Beam".into(),
                    spec: "6x6 Western Red Cedar timbers, wave slide, cargo net, climbing holds".into(),
                    quantity: 1.0,
                    unit: "structure".into(),
                    unit_cost_usd: 4200.0,
                });
                items.push(BomItem {
                    category: "Outdoor Jungle Gym".into(),
                    item: "Concrete Pier Footings (Frost-Depth 42 in)".into(),
                    spec: "14 sonotube piers for wind & dynamic load stability".into(),
                    quantity: 14.0,
                    unit: "piers".into(),
                    unit_cost_usd: 95.0,
                });
                items.push(BomItem {
                    category: "Outdoor Jungle Gym".into(),
                    item: "Engineered Wood Fiber Safety Surfacing".into(),
                    spec: format!("{:.0} in ASTM F1292 fall-rated wood fiber + geotextile", j.safety_mulch_depth_m * 39.37),
                    quantity: mulch_cy.round(),
                    unit: "cu yd".into(),
                    unit_cost_usd: 54.0,
                });
                items.push(BomItem {
                    category: "Outdoor Jungle Gym".into(),
                    item: "6x6 Timber Perimeter Curbing".into(),
                    spec: "Pinned cedar edging retaining wood fiber pad".into(),
                    quantity: border_lf.round(),
                    unit: "lin ft".into(),
                    unit_cost_usd: 11.5,
                });
            }
            let subtotal = items.iter().map(|i| i.total_usd()).sum();
            categories.push(BomCategorySummary {
                category: "Outdoor Jungle Gym".into(),
                enabled: j.enabled,
                subtotal_usd: subtotal,
                items,
                highlight_metric: format!("{:.0} sq ft dual adult/kid activity zone", pad_sqft),
            });
        }

        // 7. High-Prairie Re-Greening Contour Bunds
        {
            let b = &design.prairie_bunds;
            let mut items = Vec::new();
            let count = b.bunds.len();
            if b.enabled && count > 0 {
                // Half-moon earthwork volume: semi-circular berm cross-section ~0.75 * h * base_w * pi * r
                let mut bund_cy = 0.0_f32;
                let mut capture_m3 = 0.0_f32;
                let mut regreen_m2 = 0.0_f32;
                for bund in &b.bunds {
                    let arc_len = std::f32::consts::PI * bund.radius_m;
                    let berm_section = 0.65 * bund.berm_height_m * (bund.berm_height_m * 2.4);
                    bund_cy += (arc_len * berm_section) * M3_TO_CY;
                    // Catchment semicircle stores ~0.35 * area * berm_height during storm event
                    let basin_area = 0.5 * std::f32::consts::PI * bund.radius_m * bund.radius_m;
                    capture_m3 += basin_area * bund.berm_height_m * 0.35;
                    // Downhill infiltration plume re-greens ~2.6x basin footprint
                    regreen_m2 += basin_area * 2.6;
                }
                total_excavation_cy += bund_cy;
                bund_capture_gallons_storm = capture_m3 * 264.172;
                bund_regreened_sqft = regreen_m2 * M2_TO_SQFT;

                let machine_hours = (count as f32 * 0.75).ceil();
                let seed_lbs = count as f32 * b.native_seed_lbs_per_bund;

                items.push(BomItem {
                    category: "Prairie Re-Greening Bunds".into(),
                    item: "Skid-Steer / Mini-Excavator Earthwork Shaping".into(),
                    spec: format!("{} half-moon contour bunds ({:.0} cu yd shaped earth)", count, bund_cy),
                    quantity: machine_hours,
                    unit: "hrs".into(),
                    unit_cost_usd: 145.0,
                });
                items.push(BomItem {
                    category: "Prairie Re-Greening Bunds".into(),
                    item: "Native Wyoming High-Prairie Grass & Forb Seed Mix".into(),
                    spec: "Western wheatgrass, bluebunch, buffalo grass, yarrow, sage".into(),
                    quantity: (seed_lbs * 10.0).round() / 10.0,
                    unit: "lbs".into(),
                    unit_cost_usd: 26.0,
                });
                items.push(BomItem {
                    category: "Prairie Re-Greening Bunds".into(),
                    item: "Weed-Free Straw Mulch & Tackifier".into(),
                    spec: "Wind-stabilizing mulch to prevent Casper wind desiccation".into(),
                    quantity: (count as f32 * 2.5).ceil(),
                    unit: "bales".into(),
                    unit_cost_usd: 14.0,
                });
                items.push(BomItem {
                    category: "Prairie Re-Greening Bunds".into(),
                    item: "Laser-Level Contour Staking & Biochar Inoculant".into(),
                    spec: "Grade stakes + compost/biochar top-dressing per basin".into(),
                    quantity: count as f32,
                    unit: "bunds".into(),
                    unit_cost_usd: 38.0,
                });
            }
            let subtotal = items.iter().map(|i| i.total_usd()).sum();
            categories.push(BomCategorySummary {
                category: "Prairie Re-Greening Bunds".into(),
                enabled: b.enabled,
                subtotal_usd: subtotal,
                items,
                highlight_metric: format!(
                    "{} SW-facing bunds · {:.0} gal/storm capture · {:.2} ac re-greening",
                    count,
                    bund_capture_gallons_storm,
                    bund_regreened_sqft / 43560.0
                ),
            });
        }

        let grand_total_usd = categories.iter().map(|c| c.subtotal_usd).sum();
        Self {
            categories,
            grand_total_usd,
            total_excavation_cy,
            agrisolar_kw_dc,
            agrisolar_kwh_yr,
            bund_capture_gallons_storm,
            bund_regreened_sqft,
        }
    }

    pub fn diff(before: &BomReport, after: &BomReport) -> Vec<BomDiffLine> {
        let mut map_before: BTreeMap<(String, String), (f32, f32, String)> = BTreeMap::new();
        let mut map_after: BTreeMap<(String, String), (f32, f32, String)> = BTreeMap::new();

        for c in &before.categories {
            for it in &c.items {
                map_before.insert(
                    (it.category.clone(), it.item.clone()),
                    (it.quantity, it.total_usd(), it.unit.clone()),
                );
            }
        }
        for c in &after.categories {
            for it in &c.items {
                map_after.insert(
                    (it.category.clone(), it.item.clone()),
                    (it.quantity, it.total_usd(), it.unit.clone()),
                );
            }
        }

        let mut keys = BTreeMap::<(String, String), ()>::new();
        for k in map_before.keys().chain(map_after.keys()) {
            keys.insert(k.clone(), ());
        }

        let mut diffs = Vec::new();
        for (cat, item) in keys.into_keys() {
            let (qb, cb, ub) = map_before
                .get(&(cat.clone(), item.clone()))
                .cloned()
                .unwrap_or((0.0, 0.0, String::new()));
            let (qa, ca, ua) = map_after
                .get(&(cat.clone(), item.clone()))
                .cloned()
                .unwrap_or((0.0, 0.0, ub.clone()));
            if (qa - qb).abs() > 0.05 || (ca - cb).abs() > 1.0 {
                diffs.push(BomDiffLine {
                    category: cat,
                    item,
                    unit: if ua.is_empty() { ub } else { ua },
                    qty_before: qb,
                    qty_after: qa,
                    cost_delta_usd: ca - cb,
                });
            }
        }
        diffs
    }

    pub fn to_csv(&self) -> String {
        let mut s = String::from("Category,Item,Specification,Quantity,Unit,UnitCostUSD,TotalUSD\n");
        for cat in &self.categories {
            for it in &cat.items {
                s.push_str(&format!(
                    "\"{}\",\"{}\",\"{}\",{:.2},\"{}\",{:.2},{:.2}\n",
                    it.category,
                    it.item,
                    it.spec.replace('"', "'"),
                    it.quantity,
                    it.unit,
                    it.unit_cost_usd,
                    it.total_usd()
                ));
            }
        }
        s.push_str(&format!("\"TOTAL\",\"\",\"\",,, ,{:.2}\n", self.grand_total_usd));
        s
    }
}
