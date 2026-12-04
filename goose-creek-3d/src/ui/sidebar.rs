use crate::bom::BomReport;
use crate::model::{BundSpec, EntityId};
use crate::renderer::{CameraState, RenderSettings};
use crate::solar::SunState;
use crate::terrain::TerrainData;
use crate::ui::format_usd;
use crate::vcs::DesignVcs;
use dioxus::prelude::*;
use std::rc::Rc;

#[component]
pub fn Sidebar(
    terrain: Rc<TerrainData>,
    mut vcs: Signal<DesignVcs>,
    mut selected: Signal<Option<EntityId>>,
    mut camera: Signal<CameraState>,
    mut render_settings: Signal<RenderSettings>,
    mut show_parcel: Signal<bool>,
    mut show_mountains: Signal<bool>,
    mut show_plants: Signal<bool>,
    mut day_of_year: Signal<u32>,
    mut local_hour: Signal<f32>,
    bom: BomReport,
) -> Element {
    let sun = SunState::compute(*day_of_year.read(), *local_hour.read());
    let sel = *selected.read();
    let d = vcs.read().working_design.clone();

    let cat_cost = |name: &str| -> f32 {
        bom.categories
            .iter()
            .find(|c| c.category == name)
            .map(|c| c.subtotal_usd)
            .unwrap_or(0.0)
    };

    let t1 = terrain.clone();
    let t2 = terrain.clone();
    let t3 = terrain.clone();
    let t4 = terrain.clone();
    let t5 = terrain.clone();
    let t6 = terrain.clone();

    rsx! {
        aside { class: "sidebar",
            // 1. Camera & Sightline Presets
            div { class: "section-card",
                div { class: "section-title",
                    span { "Camera & Sightlines" }
                    span { class: "mono", "5,243–5,339 ft" }
                }
                div { class: "preset-grid",
                    button { class: "btn small", onclick: move |_| { render_settings.write().cutaway_mode = false; camera.set(CameraState::overview_20_acres()); }, "20-Acre Overview" }
                    button { class: "btn small", onclick: move |_| { render_settings.write().cutaway_mode = false; camera.set(CameraState::house_solarium_view(&t1)); }, "House & Solarium" }
                    button { class: "btn small", onclick: move |_| { render_settings.write().cutaway_mode = false; camera.set(CameraState::casper_mountain_sightline(&t2)); }, "Casper Mtn View" }
                    button { class: "btn small", onclick: move |_| { render_settings.write().cutaway_mode = false; camera.set(CameraState::agrisolar_pool_view(&t3)); }, "Agrisolar Pool" }
                    button { class: "btn small", onclick: move |_| { render_settings.write().cutaway_mode = true; camera.set(CameraState::rabbit_den_cutaway_view(&t4)); selected.set(Some(EntityId::RabbitDen)); }, "Rabbit Den (X-Ray)" }
                    button { class: "btn small", onclick: move |_| { render_settings.write().cutaway_mode = false; camera.set(CameraState::prairie_bunds_view(&t5)); }, "Prairie Bunds" }
                    button { class: "btn small", onclick: move |_| { render_settings.write().cutaway_mode = false; camera.set(CameraState::shop_roundpen_view(&t6)); }, "Shop, Walipini & Pen" }
                    button { class: "btn small", onclick: move |_| { render_settings.write().cutaway_mode = false; camera.set(CameraState::top_down_plan()); }, "Top-Down Plan" }
                }
            }

            // 2. Casper Sun & Shadow Simulator
            div { class: "section-card",
                div { class: "section-title",
                    span { "Casper Sun & Shadows" }
                    span { class: "mono", "{sun.elevation_deg:.0}° alt · {sun.azimuth_deg:.0}° az" }
                }
                div { class: "slider-row",
                    div { class: "slider-header",
                        span { "Date" }
                        strong { "{sun.date_label()}" }
                    }
                    input {
                        r#type: "range", min: "1", max: "365",
                        value: "{*day_of_year.read()}",
                        oninput: move |e| {
                            if let Ok(v) = e.value().parse::<u32>() { day_of_year.set(v); }
                        }
                    }
                }
                div { class: "slider-row",
                    div { class: "slider-header",
                        span { "Local Solar Time" }
                        strong { "{sun.time_label()}" }
                    }
                    input {
                        r#type: "range", min: "5.5", max: "20.5", step: "0.25",
                        value: "{*local_hour.read()}",
                        oninput: move |e| {
                            if let Ok(v) = e.value().parse::<f32>() { local_hour.set(v); }
                        }
                    }
                }
                div { class: "topbar-group",
                    button { class: "btn small", onclick: move |_| { day_of_year.set(172); local_hour.set(13.5); }, "Summer Sol." }
                    button { class: "btn small", onclick: move |_| { day_of_year.set(80); local_hour.set(12.0); }, "Equinox" }
                    button { class: "btn small", onclick: move |_| { day_of_year.set(355); local_hour.set(12.5); }, "Winter Sol." }
                }
            }

            // 3. Layers
            div { class: "section-card",
                div { class: "section-title", span { "Map & Terrain Layers" } }
                div { class: "toggle-grid",
                    label { class: "check-label",
                        input {
                            r#type: "checkbox",
                            checked: render_settings.read().show_aerial,
                            onchange: move |e| render_settings.write().show_aerial = e.checked(),
                        }
                        "Satellite Ortho"
                    }
                    label { class: "check-label",
                        input {
                            r#type: "checkbox",
                            checked: render_settings.read().show_contours,
                            onchange: move |e| render_settings.write().show_contours = e.checked(),
                        }
                        "5-ft Contours"
                    }
                    label { class: "check-label",
                        input {
                            r#type: "checkbox",
                            checked: *show_parcel.read(),
                            onchange: move |e| show_parcel.set(e.checked()),
                        }
                        "20-ac Parcel Line"
                    }
                    label { class: "check-label",
                        input {
                            r#type: "checkbox",
                            checked: *show_mountains.read(),
                            onchange: move |e| show_mountains.set(e.checked()),
                        }
                        "Casper Mtn Ring"
                    }
                    label { class: "check-label",
                        input {
                            r#type: "checkbox",
                            checked: render_settings.read().shadows_enabled,
                            onchange: move |e| render_settings.write().shadows_enabled = e.checked(),
                        }
                        "Sun Shadows"
                    }
                    label { class: "check-label",
                        input {
                            r#type: "checkbox",
                            checked: render_settings.read().cutaway_mode,
                            onchange: move |e| render_settings.write().cutaway_mode = e.checked(),
                        }
                        "Cutaway / X-Ray"
                    }
                    label { class: "check-label",
                        input {
                            r#type: "checkbox",
                            checked: *show_plants.read(),
                            onchange: move |e| show_plants.set(e.checked()),
                        }
                        "3D Plants & Guilds"
                    }
                }
            }

            // 4. Planned Property Modifications Checklist
            div { class: "section-card",
                div { class: "section-title",
                    span { "Property & Planned Mods" }
                    span { class: "mono", "click to edit" }
                }

                // Existing Structures
                div {
                    class: if sel == Some(EntityId::House) { "mod-row selected" } else { "mod-row" },
                    onclick: move |_| selected.set(Some(EntityId::House)),
                    div { class: "mod-row-left", span { class: "mod-label", "2008 Log Home (Existing)" } }
                    span { class: "brand-sub", "3,680 sf" }
                }
                div {
                    class: if sel == Some(EntityId::Shop) { "mod-row selected" } else { "mod-row" },
                    onclick: move |_| selected.set(Some(EntityId::Shop)),
                    div { class: "mod-row-left", span { class: "mod-label", "40x60 Workshop (Existing)" } }
                    span { class: "brand-sub", "2,400 sf" }
                }

                // Planned Modifications
                div {
                    class: if sel == Some(EntityId::Solarium) { "mod-row selected" } else { "mod-row" },
                    onclick: move |_| selected.set(Some(EntityId::Solarium)),
                    div { class: "mod-row-left",
                        input {
                            r#type: "checkbox",
                            checked: d.solarium.enabled,
                            onclick: move |e| e.stop_propagation(),
                            onchange: move |e| vcs.write().working_design.solarium.enabled = e.checked(),
                        }
                        span { class: "mod-label", "Deck → Solarium" }
                    }
                    span { class: "mod-cost", "{format_usd(cat_cost(\"Deck → Solarium\"))}" }
                }
                div {
                    class: if sel == Some(EntityId::Greenhouse) { "mod-row selected" } else { "mod-row" },
                    onclick: move |_| selected.set(Some(EntityId::Greenhouse)),
                    div { class: "mod-row-left",
                        input {
                            r#type: "checkbox",
                            checked: d.greenhouse.enabled,
                            onclick: move |e| e.stop_propagation(),
                            onchange: move |e| vcs.write().working_design.greenhouse.enabled = e.checked(),
                        }
                        span { class: "mod-label", "60-ft Geodesic Walipini" }
                    }
                    span { class: "mod-cost", "{format_usd(cat_cost(\"Passive-Solar Greenhouse\"))}" }
                }
                div {
                    class: if sel == Some(EntityId::AgrisolarPool) { "mod-row selected" } else { "mod-row" },
                    onclick: move |_| selected.set(Some(EntityId::AgrisolarPool)),
                    div { class: "mod-row-left",
                        input {
                            r#type: "checkbox",
                            checked: d.agrisolar_pool.enabled,
                            onclick: move |e| e.stop_propagation(),
                            onchange: move |e| vcs.write().working_design.agrisolar_pool.enabled = e.checked(),
                        }
                        span { class: "mod-label", "Permaculture Pool + Agrisolar" }
                    }
                    span { class: "mod-cost", "{format_usd(cat_cost(\"Permaculture Pool + Agrisolar\"))}" }
                }
                div {
                    class: if sel == Some(EntityId::RabbitDen) { "mod-row selected" } else { "mod-row" },
                    onclick: move |_| selected.set(Some(EntityId::RabbitDen)),
                    div { class: "mod-row-left",
                        input {
                            r#type: "checkbox",
                            checked: d.rabbit_den.enabled,
                            onclick: move |e| e.stop_propagation(),
                            onchange: move |e| vcs.write().working_design.rabbit_den.enabled = e.checked(),
                        }
                        span { class: "mod-label", "Underground Rabbit Den" }
                    }
                    span { class: "mod-cost", "{format_usd(cat_cost(\"Underground Rabbit Den\"))}" }
                }
                div {
                    class: if sel == Some(EntityId::Roundpen) { "mod-row selected" } else { "mod-row" },
                    onclick: move |_| selected.set(Some(EntityId::Roundpen)),
                    div { class: "mod-row-left",
                        input {
                            r#type: "checkbox",
                            checked: d.roundpen.enabled,
                            onclick: move |e| e.stop_propagation(),
                            onchange: move |e| vcs.write().working_design.roundpen.enabled = e.checked(),
                        }
                        span { class: "mod-label", "60-ft Roundpen" }
                    }
                    span { class: "mod-cost", "{format_usd(cat_cost(\"Roundpen\"))}" }
                }
                div {
                    class: if sel == Some(EntityId::JungleGym) { "mod-row selected" } else { "mod-row" },
                    onclick: move |_| selected.set(Some(EntityId::JungleGym)),
                    div { class: "mod-row-left",
                        input {
                            r#type: "checkbox",
                            checked: d.jungle_gym.enabled,
                            onclick: move |e| e.stop_propagation(),
                            onchange: move |e| vcs.write().working_design.jungle_gym.enabled = e.checked(),
                        }
                        span { class: "mod-label", "Outdoor Jungle Gym" }
                    }
                    span { class: "mod-cost", "{format_usd(cat_cost(\"Outdoor Jungle Gym\"))}" }
                }
                div {
                    class: if sel == Some(EntityId::PrairieBunds) { "mod-row selected" } else { "mod-row" },
                    onclick: move |_| selected.set(Some(EntityId::PrairieBunds)),
                    div { class: "mod-row-left",
                        input {
                            r#type: "checkbox",
                            checked: d.prairie_bunds.enabled,
                            onclick: move |e| e.stop_propagation(),
                            onchange: move |e| vcs.write().working_design.prairie_bunds.enabled = e.checked(),
                        }
                        span { class: "mod-label", "SW-Facing Bunds ({d.prairie_bunds.bunds.len()})" }
                    }
                    span { class: "mod-cost", "{format_usd(cat_cost(\"Prairie Re-Greening Bunds\"))}" }
                }
            }

            // 5. Contextual Parametric Editor for Selected Entity
            if let Some(entity) = sel {
                div { class: "section-card",
                    div { class: "section-title",
                        span { "Inspector: {entity.label()}" }
                    }
                    match entity {
                        EntityId::House => rsx! {
                            div { class: "slider-row",
                                div { class: "slider-header", span { "Deck Depth (ft)" } strong { "{d.base.house.deck_width_m * 3.28084:.1} ft" } }
                                input {
                                    r#type: "range", min: "2.4", max: "6.0", step: "0.2",
                                    value: "{d.base.house.deck_width_m}",
                                    oninput: move |e| if let Ok(v) = e.value().parse() { vcs.write().working_design.base.house.deck_width_m = v; }
                                }
                            }
                            div { class: "slider-row",
                                div { class: "slider-header", span { "West Wrap Deck (ft)" } strong { "{d.base.house.deck_wrap_west_m * 3.28084:.1} ft" } }
                                input {
                                    r#type: "range", min: "1.5", max: "5.5", step: "0.2",
                                    value: "{d.base.house.deck_wrap_west_m}",
                                    oninput: move |e| if let Ok(v) = e.value().parse() { vcs.write().working_design.base.house.deck_wrap_west_m = v; }
                                }
                            }
                            p { class: "brand-sub", "Tip: Toggle 'Cutaway / X-Ray' to inspect the walk-out basement & main-floor interior partitions." }
                        },
                        EntityId::Shop => rsx! {
                            p { class: "brand-sub", "Existing 40x60 shop (-27.4m, -10.1m). Toggle 'Cutaway / X-Ray' to inspect the main bay, meat processing room, freezer, and chicken coop wing." }
                        },
                        EntityId::Solarium => rsx! {
                            label { class: "check-label",
                                input { r#type: "checkbox", checked: d.solarium.triple_pane_low_e, onchange: move |e| vcs.write().working_design.solarium.triple_pane_low_e = e.checked() }
                                "Triple-Pane Low-E Glazing"
                            }
                            label { class: "check-label",
                                input { r#type: "checkbox", checked: d.solarium.thermal_mass_tile, onchange: move |e| vcs.write().working_design.solarium.thermal_mass_tile = e.checked() }
                                "Dark Slate Thermal-Mass Floor"
                            }
                            label { class: "check-label",
                                input { r#type: "checkbox", checked: d.solarium.enclose_west_return, onchange: move |e| vcs.write().working_design.solarium.enclose_west_return = e.checked() }
                                "Enclose West Deck Return"
                            }
                            div { class: "slider-row",
                                div { class: "slider-header", span { "Deck / Solarium Depth" } strong { "{d.base.house.deck_width_m * 3.28084:.1} ft" } }
                                input { r#type: "range", min: "2.4", max: "5.8", step: "0.2", value: "{d.base.house.deck_width_m}", oninput: move |e| if let Ok(v) = e.value().parse() { vcs.write().working_design.base.house.deck_width_m = v; } }
                            }
                            div { class: "slider-row",
                                div { class: "slider-header", span { "Auto-Operable Roof Vents" } strong { "{d.solarium.operable_roof_vents}" } }
                                input { r#type: "range", min: "0", max: "8", step: "1", value: "{d.solarium.operable_roof_vents}", oninput: move |e| if let Ok(v) = e.value().parse() { vcs.write().working_design.solarium.operable_roof_vents = v; } }
                            }
                        },
                        EntityId::Greenhouse => rsx! {
                            div { class: "slider-row",
                                div { class: "slider-header", span { "Position East/West (m)" } strong { "{d.greenhouse.x:.1} m" } }
                                input { r#type: "range", min: "-80", max: "80", step: "1", value: "{d.greenhouse.x}", oninput: move |e| if let Ok(v) = e.value().parse() { vcs.write().working_design.greenhouse.x = v; } }
                            }
                            div { class: "slider-row",
                                div { class: "slider-header", span { "Position North/South (m)" } strong { "{d.greenhouse.z:.1} m" } }
                                input { r#type: "range", min: "-40", max: "145", step: "1", value: "{d.greenhouse.z}", oninput: move |e| if let Ok(v) = e.value().parse() { vcs.write().working_design.greenhouse.z = v; } }
                            }
                            div { class: "slider-row",
                                div { class: "slider-header", span { "Length (ft)" } strong { "{d.greenhouse.length_m * 3.28084:.0} ft" } }
                                input { r#type: "range", min: "6", max: "22", step: "0.5", value: "{d.greenhouse.length_m}", oninput: move |e| if let Ok(v) = e.value().parse() { vcs.write().working_design.greenhouse.length_m = v; } }
                            }
                            div { class: "slider-row",
                                div { class: "slider-header", span { "Aquaponic Heatsink (×100 gal)" } strong { "{d.greenhouse.thermal_water_barrels * 100} gal" } }
                                input { r#type: "range", min: "5", max: "24", step: "1", value: "{d.greenhouse.thermal_water_barrels}", oninput: move |e| if let Ok(v) = e.value().parse() { vcs.write().working_design.greenhouse.thermal_water_barrels = v; } }
                            }
                        },
                        EntityId::AgrisolarPool => rsx! {
                            div { class: "slider-row",
                                div { class: "slider-header", span { "Position East/West (m)" } strong { "{d.agrisolar_pool.x:.1} m" } }
                                input { r#type: "range", min: "-60", max: "95", step: "1", value: "{d.agrisolar_pool.x}", oninput: move |e| if let Ok(v) = e.value().parse() { vcs.write().working_design.agrisolar_pool.x = v; } }
                            }
                            div { class: "slider-row",
                                div { class: "slider-header", span { "Position North/South (m)" } strong { "{d.agrisolar_pool.z:.1} m" } }
                                input { r#type: "range", min: "10", max: "145", step: "1", value: "{d.agrisolar_pool.z}", oninput: move |e| if let Ok(v) = e.value().parse() { vcs.write().working_design.agrisolar_pool.z = v; } }
                            }
                            div { class: "slider-row",
                                div { class: "slider-header", span { "Agrisolar Panel Rows" } strong { "{d.agrisolar_pool.panel_rows} rows" } }
                                input { r#type: "range", min: "1", max: "5", step: "1", value: "{d.agrisolar_pool.panel_rows}", oninput: move |e| if let Ok(v) = e.value().parse() { vcs.write().working_design.agrisolar_pool.panel_rows = v; } }
                            }
                            div { class: "slider-row",
                                div { class: "slider-header", span { "Panels Per Row" } strong { "{d.agrisolar_pool.panels_per_row} ({d.agrisolar_pool.panel_rows * d.agrisolar_pool.panels_per_row} total)" } }
                                input { r#type: "range", min: "4", max: "14", step: "1", value: "{d.agrisolar_pool.panels_per_row}", oninput: move |e| if let Ok(v) = e.value().parse() { vcs.write().working_design.agrisolar_pool.panels_per_row = v; } }
                            }
                            div { class: "slider-row",
                                div { class: "slider-header", span { "PV Tilt Angle (Casper)" } strong { "{d.agrisolar_pool.panel_tilt_deg:.0}°" } }
                                input { r#type: "range", min: "10", max: "45", step: "1", value: "{d.agrisolar_pool.panel_tilt_deg}", oninput: move |e| if let Ok(v) = e.value().parse() { vcs.write().working_design.agrisolar_pool.panel_tilt_deg = v; } }
                            }
                            p { class: "brand-sub", "Yield: {bom.agrisolar_kw_dc:.2} kW DC · ~{bom.agrisolar_kwh_yr / 1000.0:.1} MWh/yr" }
                        },
                        EntityId::RabbitDen => rsx! {
                            div { class: "slider-row",
                                div { class: "slider-header", span { "Position East/West (m)" } strong { "{d.rabbit_den.x:.1} m" } }
                                input { r#type: "range", min: "-80", max: "80", step: "1", value: "{d.rabbit_den.x}", oninput: move |e| if let Ok(v) = e.value().parse() { vcs.write().working_design.rabbit_den.x = v; } }
                            }
                            div { class: "slider-row",
                                div { class: "slider-header", span { "Position North/South (m)" } strong { "{d.rabbit_den.z:.1} m" } }
                                input { r#type: "range", min: "-50", max: "130", step: "1", value: "{d.rabbit_den.z}", oninput: move |e| if let Ok(v) = e.value().parse() { vcs.write().working_design.rabbit_den.z = v; } }
                            }
                            div { class: "slider-row",
                                div { class: "slider-header", span { "Earth Overburden Cover" } strong { "{d.rabbit_den.earth_cover_m * 3.28084:.1} ft" } }
                                input { r#type: "range", min: "0.6", max: "2.2", step: "0.1", value: "{d.rabbit_den.earth_cover_m}", oninput: move |e| if let Ok(v) = e.value().parse() { vcs.write().working_design.rabbit_den.earth_cover_m = v; } }
                            }
                            div { class: "slider-row",
                                div { class: "slider-header", span { "Colony Nesting Bays" } strong { "{d.rabbit_den.nesting_bays} bays" } }
                                input { r#type: "range", min: "6", max: "20", step: "2", value: "{d.rabbit_den.nesting_bays}", oninput: move |e| if let Ok(v) = e.value().parse() { vcs.write().working_design.rabbit_den.nesting_bays = v; } }
                            }
                        },
                        EntityId::Roundpen => rsx! {
                            div { class: "slider-row",
                                div { class: "slider-header", span { "Position East/West (m)" } strong { "{d.roundpen.x:.1} m" } }
                                input { r#type: "range", min: "-115", max: "70", step: "1", value: "{d.roundpen.x}", oninput: move |e| if let Ok(v) = e.value().parse() { vcs.write().working_design.roundpen.x = v; } }
                            }
                            div { class: "slider-row",
                                div { class: "slider-header", span { "Position North/South (m)" } strong { "{d.roundpen.z:.1} m" } }
                                input { r#type: "range", min: "-60", max: "95", step: "1", value: "{d.roundpen.z}", oninput: move |e| if let Ok(v) = e.value().parse() { vcs.write().working_design.roundpen.z = v; } }
                            }
                            div { class: "slider-row",
                                div { class: "slider-header", span { "Diameter (ft)" } strong { "{d.roundpen.diameter_m * 3.28084:.0} ft" } }
                                input { r#type: "range", min: "12.2", max: "24.4", step: "0.6", value: "{d.roundpen.diameter_m}", oninput: move |e| if let Ok(v) = e.value().parse() { vcs.write().working_design.roundpen.diameter_m = v; } }
                            }
                        },
                        EntityId::JungleGym => rsx! {
                            div { class: "slider-row",
                                div { class: "slider-header", span { "Position East/West (m)" } strong { "{d.jungle_gym.x:.1} m" } }
                                input { r#type: "range", min: "-50", max: "90", step: "1", value: "{d.jungle_gym.x}", oninput: move |e| if let Ok(v) = e.value().parse() { vcs.write().working_design.jungle_gym.x = v; } }
                            }
                            div { class: "slider-row",
                                div { class: "slider-header", span { "Position North/South (m)" } strong { "{d.jungle_gym.z:.1} m" } }
                                input { r#type: "range", min: "20", max: "140", step: "1", value: "{d.jungle_gym.z}", oninput: move |e| if let Ok(v) = e.value().parse() { vcs.write().working_design.jungle_gym.z = v; } }
                            }
                            div { class: "slider-row",
                                div { class: "slider-header", span { "Calisthenics Rig Height" } strong { "{d.jungle_gym.calisthenics_height_m * 3.28084:.1} ft" } }
                                input { r#type: "range", min: "2.4", max: "4.0", step: "0.1", value: "{d.jungle_gym.calisthenics_height_m}", oninput: move |e| if let Ok(v) = e.value().parse() { vcs.write().working_design.jungle_gym.calisthenics_height_m = v; } }
                            }
                        },
                        EntityId::PrairieBunds => rsx! {
                            label { class: "check-label",
                                input { r#type: "checkbox", checked: d.prairie_bunds.auto_align_contours, onchange: move |e| vcs.write().working_design.prairie_bunds.auto_align_contours = e.checked() }
                                "Blend SW Walls to USGS Contours"
                            }
                            label { class: "check-label",
                                input { r#type: "checkbox", checked: d.prairie_bunds.show_moisture_plumes, onchange: move |e| vcs.write().working_design.prairie_bunds.show_moisture_plumes = e.checked() }
                                "Show Re-Greening Moisture Plumes"
                            }
                            div { class: "topbar-group", style: "margin-top: 8px;",
                                button {
                                    class: "btn small green",
                                    onclick: move |_| {
                                        let mut v = vcs.write();
                                        let n = v.working_design.prairie_bunds.bunds.len();
                                        let x = -35.0 + ((n % 6) as f32) * 22.0;
                                        let z = -18.0 + ((n / 6) as f32) * 20.0;
                                        v.working_design.prairie_bunds.bunds.push(BundSpec { x, z, radius_m: 5.0, berm_height_m: 0.60 });
                                    },
                                    "+ Add Row Bund"
                                }
                                button {
                                    class: "btn small",
                                    onclick: move |_| {
                                        vcs.write().working_design.prairie_bunds.bunds.pop();
                                    },
                                    "Undo Last Bund"
                                }
                            }
                            p { class: "brand-sub", "Storm capture: {bom.bund_capture_gallons_storm:.0} gal · Re-greening: {bom.bund_regreened_sqft / 43560.0:.2} ac. Or use '+ Place Bund' in top bar to click terrain directly!" }
                        },
                    }
                }
            }
        }
    }
}
