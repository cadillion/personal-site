use crate::bom::{BomDiffLine, BomReport};
use crate::model::{BundSpec, PropertyDesign};
use std::collections::BTreeMap;

include!(concat!(env!("OUT_DIR"), "/git_meta.rs"));

#[derive(Clone, Debug, PartialEq)]
pub struct DesignCommit {
    pub id: String,
    pub parent: Option<String>,
    pub merge_parent: Option<String>,
    pub author: String,
    pub timestamp: String,
    pub message: String,
    pub snapshot: PropertyDesign,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FieldDiff {
    pub section: String,
    pub summary: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MergeConflict {
    pub section: String,
    pub ours_summary: String,
    pub theirs_summary: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MergeOutcome {
    pub merged_design: PropertyDesign,
    pub auto_merged_sections: Vec<String>,
    pub conflicts: Vec<MergeConflict>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DesignVcs {
    pub commits: BTreeMap<String, DesignCommit>,
    pub commit_order: Vec<String>,
    pub branches: BTreeMap<String, String>,
    pub active_branch: String,
    pub working_design: PropertyDesign,
}

impl DesignVcs {
    pub fn initialize() -> Self {
        let mut commits = BTreeMap::new();
        let mut commit_order = Vec::new();
        let mut branches = BTreeMap::new();

        // Commit 1: Existing As-Built Property (2008 Log Home + 40x60 Shop)
        let baseline = PropertyDesign::existing_as_built();
        let c1_id = format!("b{}", baseline.short_fingerprint());
        commits.insert(
            c1_id.clone(),
            DesignCommit {
                id: c1_id.clone(),
                parent: None,
                merge_parent: None,
                author: "cadillion".into(),
                timestamp: "2026-11-30 01:30".into(),
                message: "Initial baseline: Goose Creek as-built (log home + 40x60 shop)"
                    .into(),
                snapshot: baseline.clone(),
            },
        );
        commit_order.push(c1_id.clone());
        branches.insert("existing-as-built".into(), c1_id.clone());

        // Commit 2: Phase 1 — Deck-to-Solarium + Walipini Greenhouse + Underground Rabbit Den
        let mut phase1 = PropertyDesign::from_repo_design();
        phase1.roundpen.enabled = false;
        phase1.agrisolar_pool.enabled = false;
        phase1.jungle_gym.enabled = false;
        phase1.prairie_bunds.enabled = false;
        let c2_id = format!("p{}", phase1.short_fingerprint());
        commits.insert(
            c2_id.clone(),
            DesignCommit {
                id: c2_id.clone(),
                parent: Some(c1_id.clone()),
                merge_parent: None,
                author: "cadillion".into(),
                timestamp: "2026-11-30 01:35".into(),
                message: "feat(homestead): deck->solarium, walipini greenhouse, underground rabbit den"
                    .into(),
                snapshot: phase1,
            },
        );
        commit_order.push(c2_id.clone());

        // Commit 3: Full Master Plan (from design/*.toml)
        let master = PropertyDesign::from_repo_design();
        let c3_id = format!("m{}", master.short_fingerprint());
        commits.insert(
            c3_id.clone(),
            DesignCommit {
                id: c3_id.clone(),
                parent: Some(c2_id.clone()),
                merge_parent: None,
                author: "cadillion".into(),
                timestamp: "2026-11-30 01:40".into(),
                message: "feat(master-plan): agrisolar natural pool, jungle gym, roundpen & 18 contour bunds"
                    .into(),
                snapshot: master.clone(),
            },
        );
        commit_order.push(c3_id.clone());
        branches.insert("main".into(), c3_id.clone());

        // Example Fork Branch 1: Expanded Agrisolar + Extra Prairie Re-Greening Bunds (ready to diff & merge!)
        let mut exp_bunds = master.clone();
        exp_bunds.agrisolar_pool.panel_rows = 4;
        exp_bunds.agrisolar_pool.panels_per_row = 10;
        exp_bunds.prairie_bunds.bunds.extend_from_slice(&[
            BundSpec { x: -55.0, z: 22.0, radius_m: 5.5, berm_height_m: 0.65 },
            BundSpec { x: -32.0, z: 18.0, radius_m: 5.5, berm_height_m: 0.65 },
            BundSpec { x: -10.0, z: 16.0, radius_m: 5.5, berm_height_m: 0.65 },
            BundSpec { x: 68.0, z: -12.0, radius_m: 5.5, berm_height_m: 0.65 },
            BundSpec { x: -12.0, z: -8.0, radius_m: 5.0, berm_height_m: 0.60 },
            BundSpec { x: 35.0, z: -26.0, radius_m: 5.0, berm_height_m: 0.60 },
        ]);
        let c4_id = format!("f{}", exp_bunds.short_fingerprint());
        commits.insert(
            c4_id.clone(),
            DesignCommit {
                id: c4_id.clone(),
                parent: Some(c3_id.clone()),
                merge_parent: None,
                author: "cadillion".into(),
                timestamp: "2026-11-30 01:45".into(),
                message: "exp(prairie+solar): +6 lower-slope bunds & 40-panel (16.8 kW) agrisolar array"
                    .into(),
                snapshot: exp_bunds,
            },
        );
        commit_order.push(c4_id.clone());
        branches.insert("fork/max-regreen-solar".into(), c4_id);

        // Example Fork Branch 2: Larger Solarium + Triple-Bay Greenhouse
        let mut exp_sol = master.clone();
        exp_sol.base.house.deck_width_m = 4.5;
        exp_sol.solarium.operable_roof_vents = 6;
        exp_sol.greenhouse.length_m = 14.5;
        exp_sol.greenhouse.thermal_water_barrels = 18;
        let c5_id = format!("s{}", exp_sol.short_fingerprint());
        commits.insert(
            c5_id.clone(),
            DesignCommit {
                id: c5_id.clone(),
                parent: Some(c3_id),
                merge_parent: None,
                author: "cadillion".into(),
                timestamp: "2026-11-30 01:48".into(),
                message: "exp(winter-grow): 15-ft wide solarium deck + 48-ft passive greenhouse".into(),
                snapshot: exp_sol,
            },
        );
        commit_order.push(c5_id.clone());
        branches.insert("fork/winter-solarium-plus".into(), c5_id);

        Self {
            commits,
            commit_order,
            branches,
            active_branch: "main".into(),
            working_design: master,
        }
    }

    pub fn head_commit(&self) -> Option<&DesignCommit> {
        let id = self.branches.get(&self.active_branch)?;
        self.commits.get(id)
    }

    pub fn is_dirty(&self) -> bool {
        self.head_commit()
            .map(|c| c.snapshot != self.working_design)
            .unwrap_or(false)
    }

    pub fn checkout_branch(&mut self, branch: &str) -> bool {
        if let Some(cid) = self.branches.get(branch).cloned() {
            if let Some(commit) = self.commits.get(&cid) {
                self.active_branch = branch.to_string();
                self.working_design = commit.snapshot.clone();
                return true;
            }
        }
        false
    }

    pub fn fork_branch(&mut self, new_name: &str) -> Result<(), String> {
        let clean = new_name.trim().replace(' ', "-");
        if clean.is_empty() {
            return Err("Branch name cannot be empty".into());
        }
        if self.branches.contains_key(&clean) {
            return Err(format!("Branch '{}' already exists", clean));
        }
        let head_id = self
            .branches
            .get(&self.active_branch)
            .cloned()
            .ok_or("No active branch")?;
        self.branches.insert(clean.clone(), head_id);
        self.active_branch = clean;
        Ok(())
    }

    pub fn commit(&mut self, message: &str, author: &str) -> Result<String, String> {
        let msg = message.trim();
        if msg.is_empty() {
            return Err("Commit message required".into());
        }
        let parent = self.branches.get(&self.active_branch).cloned();
        let fp = self.working_design.short_fingerprint();
        let id = format!("c{}_{}", self.commit_order.len() + 1, &fp[..5]);
        let commit = DesignCommit {
            id: id.clone(),
            parent,
            merge_parent: None,
            author: author.to_string(),
            timestamp: "working-session".into(),
            message: msg.to_string(),
            snapshot: self.working_design.clone(),
        };
        self.commits.insert(id.clone(), commit);
        self.commit_order.push(id.clone());
        self.branches.insert(self.active_branch.clone(), id.clone());
        Ok(id)
    }

    /// Find lowest common ancestor between two commits.
    pub fn find_lca(&self, a: &str, b: &str) -> Option<String> {
        let mut ancestors_a = std::collections::HashSet::new();
        let mut stack = vec![a.to_string()];
        while let Some(cur) = stack.pop() {
            if ancestors_a.insert(cur.clone()) {
                if let Some(c) = self.commits.get(&cur) {
                    if let Some(p) = &c.parent {
                        stack.push(p.clone());
                    }
                    if let Some(mp) = &c.merge_parent {
                        stack.push(mp.clone());
                    }
                }
            }
        }
        let mut queue = std::collections::VecDeque::new();
        queue.push_back(b.to_string());
        while let Some(cur) = queue.pop_front() {
            if ancestors_a.contains(&cur) {
                return Some(cur);
            }
            if let Some(c) = self.commits.get(&cur) {
                if let Some(p) = &c.parent {
                    queue.push_back(p.clone());
                }
                if let Some(mp) = &c.merge_parent {
                    queue.push_back(mp.clone());
                }
            }
        }
        None
    }

    /// Structural section-by-section 3-way merge of `source_branch` into `active_branch`.
    pub fn preview_merge(&self, source_branch: &str, prefer_theirs: bool) -> Result<MergeOutcome, String> {
        if source_branch == self.active_branch {
            return Err("Cannot merge a branch into itself".into());
        }
        let ours_id = self
            .branches
            .get(&self.active_branch)
            .ok_or("Missing active branch")?;
        let theirs_id = self
            .branches
            .get(source_branch)
            .ok_or("Missing source branch")?;
        let ours = &self.working_design;
        let theirs = &self.commits.get(theirs_id).ok_or("Missing target commit")?.snapshot;
        let base = self
            .find_lca(ours_id, theirs_id)
            .and_then(|id| self.commits.get(&id))
            .map(|c| c.snapshot.clone())
            .unwrap_or_else(PropertyDesign::existing_as_built);

        let mut merged = ours.clone();
        let mut auto_merged = Vec::new();
        let mut conflicts = Vec::new();

        macro_rules! merge_section {
            ($field:ident, $label:expr) => {
                let ours_changed = ours.$field != base.$field;
                let theirs_changed = theirs.$field != base.$field;
                if theirs_changed && !ours_changed {
                    merged.$field = theirs.$field.clone();
                    auto_merged.push($label.to_string());
                } else if theirs_changed && ours_changed && ours.$field != theirs.$field {
                    conflicts.push(MergeConflict {
                        section: $label.to_string(),
                        ours_summary: format!("Modified on '{}'", self.active_branch),
                        theirs_summary: format!("Modified on '{}'", source_branch),
                    });
                    if prefer_theirs {
                        merged.$field = theirs.$field.clone();
                    }
                }
            };
        }

        merge_section!(base, "Base Property / House Deck");
        merge_section!(solarium, "Deck → Solarium");
        merge_section!(greenhouse, "Passive-Solar Greenhouse");
        merge_section!(roundpen, "Roundpen");
        merge_section!(rabbit_den, "Underground Rabbit Den");
        merge_section!(agrisolar_pool, "Permaculture Pool + Agrisolar");
        merge_section!(jungle_gym, "Outdoor Jungle Gym");
        merge_section!(prairie_bunds, "Prairie Re-Greening Bunds");

        Ok(MergeOutcome {
            merged_design: merged,
            auto_merged_sections: auto_merged,
            conflicts,
        })
    }

    pub fn execute_merge(&mut self, source_branch: &str, prefer_theirs: bool) -> Result<String, String> {
        let outcome = self.preview_merge(source_branch, prefer_theirs)?;
        let ours_id = self.branches.get(&self.active_branch).cloned();
        let theirs_id = self.branches.get(source_branch).cloned();
        self.working_design = outcome.merged_design;
        let fp = self.working_design.short_fingerprint();
        let id = format!("m{}_{}", self.commit_order.len() + 1, &fp[..5]);
        let msg = format!("Merge branch '{}' into '{}'", source_branch, self.active_branch);
        self.commits.insert(
            id.clone(),
            DesignCommit {
                id: id.clone(),
                parent: ours_id,
                merge_parent: theirs_id,
                author: "cadillion".into(),
                timestamp: "working-session".into(),
                message: msg,
                snapshot: self.working_design.clone(),
            },
        );
        self.commit_order.push(id.clone());
        self.branches.insert(self.active_branch.clone(), id.clone());
        Ok(id)
    }

    pub fn diff_designs(a: &PropertyDesign, b: &PropertyDesign) -> (Vec<FieldDiff>, Vec<BomDiffLine>, f32) {
        let mut diffs = Vec::new();
        if a.base != b.base {
            diffs.push(FieldDiff {
                section: "Base Property".into(),
                summary: format!(
                    "House deck width {:.1}ft -> {:.1}ft",
                    a.base.house.deck_width_m * 3.28084,
                    b.base.house.deck_width_m * 3.28084
                ),
            });
        }
        if a.solarium != b.solarium {
            diffs.push(FieldDiff {
                section: "Deck → Solarium".into(),
                summary: format!(
                    "enabled: {} -> {}, vents: {} -> {}",
                    a.solarium.enabled,
                    b.solarium.enabled,
                    a.solarium.operable_roof_vents,
                    b.solarium.operable_roof_vents
                ),
            });
        }
        if a.greenhouse != b.greenhouse {
            diffs.push(FieldDiff {
                section: "Passive-Solar Greenhouse".into(),
                summary: format!(
                    "enabled: {} -> {}, size: {:.0}x{:.0}ft -> {:.0}x{:.0}ft",
                    a.greenhouse.enabled,
                    b.greenhouse.enabled,
                    a.greenhouse.length_m * 3.28084,
                    a.greenhouse.width_m * 3.28084,
                    b.greenhouse.length_m * 3.28084,
                    b.greenhouse.width_m * 3.28084
                ),
            });
        }
        if a.roundpen != b.roundpen {
            diffs.push(FieldDiff {
                section: "Roundpen".into(),
                summary: format!(
                    "enabled: {} -> {}, diameter: {:.0}ft -> {:.0}ft",
                    a.roundpen.enabled,
                    b.roundpen.enabled,
                    a.roundpen.diameter_m * 3.28084,
                    b.roundpen.diameter_m * 3.28084
                ),
            });
        }
        if a.rabbit_den != b.rabbit_den {
            diffs.push(FieldDiff {
                section: "Underground Rabbit Den".into(),
                summary: format!(
                    "enabled: {} -> {}, cover: {:.1}ft -> {:.1}ft, bays: {} -> {}",
                    a.rabbit_den.enabled,
                    b.rabbit_den.enabled,
                    a.rabbit_den.earth_cover_m * 3.28084,
                    b.rabbit_den.earth_cover_m * 3.28084,
                    a.rabbit_den.nesting_bays,
                    b.rabbit_den.nesting_bays
                ),
            });
        }
        if a.agrisolar_pool != b.agrisolar_pool {
            diffs.push(FieldDiff {
                section: "Permaculture Pool + Agrisolar".into(),
                summary: format!(
                    "enabled: {} -> {}, panels: {} -> {}",
                    a.agrisolar_pool.enabled,
                    b.agrisolar_pool.enabled,
                    a.agrisolar_pool.panel_rows * a.agrisolar_pool.panels_per_row,
                    b.agrisolar_pool.panel_rows * b.agrisolar_pool.panels_per_row
                ),
            });
        }
        if a.jungle_gym != b.jungle_gym {
            diffs.push(FieldDiff {
                section: "Outdoor Jungle Gym".into(),
                summary: format!("enabled: {} -> {}", a.jungle_gym.enabled, b.jungle_gym.enabled),
            });
        }
        if a.prairie_bunds != b.prairie_bunds {
            diffs.push(FieldDiff {
                section: "Prairie Re-Greening Bunds".into(),
                summary: format!(
                    "enabled: {} -> {}, bunds: {} -> {}",
                    a.prairie_bunds.enabled,
                    b.prairie_bunds.enabled,
                    a.prairie_bunds.bunds.len(),
                    b.prairie_bunds.bunds.len()
                ),
            });
        }

        let bom_a = BomReport::compute(a);
        let bom_b = BomReport::compute(b);
        let bom_diffs = BomReport::diff(&bom_a, &bom_b);
        let total_delta = bom_b.grand_total_usd - bom_a.grand_total_usd;
        (diffs, bom_diffs, total_delta)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terrain::TerrainData;

    #[test]
    fn repo_design_and_real_terrain_load_cleanly() {
        let design = PropertyDesign::from_repo_design();
        assert_eq!(design.base.apn, "goose-creek");
        assert!(design.solarium.enabled);
        assert!(design.greenhouse.enabled);
        assert!(design.roundpen.enabled);
        assert!(design.rabbit_den.enabled);
        assert!(design.agrisolar_pool.enabled);
        assert!(design.jungle_gym.enabled);
        assert!(design.prairie_bunds.enabled);
        assert_eq!(design.prairie_bunds.bunds.len(), 22);

        let terrain = TerrainData::load_embedded();
        let h_house = terrain.raw_elevation_m(design.base.house.x, design.base.house.z);
        let h_shop = terrain.raw_elevation_m(design.base.shop.x, design.base.shop.z);
        assert!(h_house > 1610.0 && h_house < 1625.0, "house elev={h_house}");
        assert!(h_shop > 1598.0 && h_shop < 1610.0, "shop elev={h_shop}");
        assert!(h_house > h_shop + 8.0, "house sits uphill of shop");
    }

    #[test]
    fn automated_bom_computes_all_mods_and_diffs() {
        let base = PropertyDesign::existing_as_built();
        let master = PropertyDesign::from_repo_design();
        let bom_base = BomReport::compute(&base);
        let bom_master = BomReport::compute(&master);

        assert_eq!(bom_base.grand_total_usd, 0.0);
        assert!(bom_master.grand_total_usd > 80_000.0);
        assert!(bom_master.agrisolar_kw_dc > 10.0);
        assert!(bom_master.agrisolar_kwh_yr > 15_000.0);
        assert!(bom_master.bund_capture_gallons_storm > 10_000.0);

        let csv = bom_master.to_csv();
        assert!(csv.contains("Deck → Solarium"));
        assert!(csv.contains("Underground Rabbit Den"));
        assert!(csv.contains("Prairie Re-Greening Bunds"));
    }

    #[test]
    fn git_fork_commit_and_three_way_merge_work() {
        let mut vcs = DesignVcs::initialize();
        assert!(vcs.checkout_branch("fork/winter-solarium-plus"));
        let preview = vcs.preview_merge("fork/max-regreen-solar", false).unwrap();
        // Non-overlapping edits (solarium+greenhouse vs. agrisolar+bunds) should auto-merge cleanly!
        assert!(preview.conflicts.is_empty(), "conflicts: {:?}", preview.conflicts);
        assert!(preview.auto_merged_sections.len() >= 2);

        let merge_id = vcs.execute_merge("fork/max-regreen-solar", false).unwrap();
        assert!(vcs.commits.contains_key(&merge_id));
        assert_eq!(vcs.working_design.prairie_bunds.bunds.len(), 28);
        assert_eq!(vcs.working_design.agrisolar_pool.panel_rows, 4);
        assert!((vcs.working_design.greenhouse.length_m - 14.5).abs() < 0.01);
    }

    #[test]
    fn masterplan_sync_plants_and_calendar_zones_build_cleanly() {
        use crate::geometry::{build_scene, SceneBuildOptions};
        use crate::planting::{
            generate_masterplan_plants, planting_calendar_csv, planting_zones, point_in_polygon,
            PlantingZoneFilter,
        };

        let design = PropertyDesign::from_repo_design();
        let terrain = TerrainData::load_embedded();

        // Tightened parcel boundary checks: stays north of South road (z <= 152), south of North creek easement (z >= -145),
        // and inside neighbor field fences on both SW and SE corners
        for pt in &terrain.gis.parcel_polygon_m {
            assert!(pt[1] <= 152.0 && pt[1] >= -145.0, "parcel vertex {:?} crosses road or creek easement!", pt);
        }

        // Synced coordinates & orientation checks
        assert!((design.greenhouse.yaw_deg - design.base.shop.yaw_deg).abs() < 0.01);
        assert!((design.greenhouse.length_m - design.base.shop.length_m).abs() < 0.05);
        assert!(design.rabbit_den.x > design.base.shop.x && design.rabbit_den.z < design.base.shop.z);
        assert!(design.roundpen.x > design.base.shop.x + 20.0);
        // Agrisolar Bio-Pool sits East of House near electrical hookup & well inside SE fence
        assert!(design.agrisolar_pool.x > design.base.house.x + 25.0);
        assert!(design.agrisolar_pool.z < 135.0);
        assert!(point_in_polygon(design.agrisolar_pool.x, design.agrisolar_pool.z, &terrain.gis.parcel_polygon_m));
        // Playground sits in sandy spot directly North of House, east of shop road & west of leach field
        assert!(design.jungle_gym.z < design.base.house.z - 15.0 && design.jungle_gym.x > 25.0 && design.jungle_gym.x < 48.0);
        // Every SW-facing bund sits strictly inside the tightened parcel boundary
        for b in &design.prairie_bunds.bunds {
            assert!(
                point_in_polygon(b.x, b.z, &terrain.gis.parcel_polygon_m),
                "bund at ({}, {}) outside tightened parcel!",
                b.x,
                b.z
            );
        }

        // Every procedural plant sits strictly inside the corrected parcel boundary
        let plants = generate_masterplan_plants(&terrain, &design);
        assert!(plants.len() >= 100, "expected >=100 masterplan plants, got {}", plants.len());
        for p in &plants {
            assert!(
                point_in_polygon(p.x, p.z, &terrain.gis.parcel_polygon_m),
                "plant at ({}, {}) outside parcel!",
                p.x,
                p.z
            );
        }

        // Planting calendar has all 6 zones and builds 3D terrain overlays within lean WebGL2 budget
        assert_eq!(planting_zones().len(), 6);
        assert!(planting_calendar_csv().contains("Ericameria nauseosa"));

        let geom = build_scene(
            &terrain,
            &design,
            SceneBuildOptions {
                cutaway_mode: false,
                show_parcel_boundary: true,
                show_regional_mountains: true,
                show_plants: true,
                planting_zone_filter: PlantingZoneFilter::All,
                selected: None,
                measure_points: [None, None],
            },
        );
        assert!(geom.opaque_verts.len() > 20_000 && geom.opaque_verts.len() < 180_000, "opaque_verts={}", geom.opaque_verts.len());
        assert!(geom.transparent_verts.len() > 2_000 && geom.transparent_verts.len() < 80_000, "transparent_verts={}", geom.transparent_verts.len());
    }
}

