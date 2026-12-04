use crate::planting::{
    planting_calendar_csv, planting_zones, PlantingZoneFilter,
};
use crate::renderer::CameraState;
use crate::terrain::TerrainData;
use crate::ui::{trigger_download, ActiveDrawer};
use dioxus::prelude::*;
use std::rc::Rc;

const MONTHS: [&str; 12] = ["J", "F", "M", "A", "M", "J", "J", "A", "S", "O", "N", "D"];

#[component]
pub fn CalendarPanel(
    terrain: Rc<TerrainData>,
    mut planting_zone_filter: Signal<PlantingZoneFilter>,
    mut show_plants: Signal<bool>,
    mut camera: Signal<CameraState>,
    mut drawer: Signal<ActiveDrawer>,
) -> Element {
    let zones = planting_zones();
    let active = *planting_zone_filter.read();
    let plants_on = *show_plants.read();
    let csv_payload = planting_calendar_csv();

    rsx! {
        section { class: "drawer",
            div { class: "drawer-header",
                div {
                    div { class: "drawer-title", "Planting Calendar & Broadcast Zones" }
                    div { class: "brand-sub", "Casper WY Zone 4b · Fukuoka No-Till Schedule · Click a mix to highlight 3D terrain" }
                }
                div { class: "topbar-group",
                    button {
                        class: "btn small green",
                        onclick: move |_| trigger_download("goose-creek-planting-calendar.csv", &csv_payload, "text/csv"),
                        "CSV"
                    }
                    button {
                        class: "btn small",
                        onclick: move |_| drawer.set(ActiveDrawer::None),
                        "✕"
                    }
                }
            }

            div { class: "drawer-body",
                // Quick Controls Bar
                div { class: "section-card",
                    div { class: "section-title",
                        span { "3D Terrain Zone Overlay" }
                        span { class: "mono",
                            match active {
                                PlantingZoneFilter::None => "Hidden",
                                PlantingZoneFilter::All => "All 6 Zones Active",
                                PlantingZoneFilter::Single(_) => "1 Zone Highlighted",
                            }
                        }
                    }
                    div { class: "topbar-group", style: "flex-wrap: wrap;",
                        button {
                            class: if active == PlantingZoneFilter::All { "btn small active" } else { "btn small" },
                            onclick: move |_| planting_zone_filter.set(PlantingZoneFilter::All),
                            "Highlight All Zones"
                        }
                        button {
                            class: if active == PlantingZoneFilter::None { "btn small active" } else { "btn small" },
                            onclick: move |_| planting_zone_filter.set(PlantingZoneFilter::None),
                            "Clear Highlight"
                        }
                        button {
                            class: if plants_on { "btn small green" } else { "btn small" },
                            onclick: move |_| show_plants.set(!plants_on),
                            if plants_on { "3D Plants: ON" } else { "3D Plants: OFF" }
                        }
                        button {
                            class: "btn small",
                            onclick: move |_| camera.set(CameraState::top_down_plan()),
                            "Top-Down Map"
                        }
                    }
                }

                // 12-Month Visual Planting Schedule Matrix
                div { class: "section-card",
                    div { class: "section-title",
                        span { "12-Month Casper Planting Windows" }
                        span { class: "mono", "Now: Dec Order Window" }
                    }
                    div { class: "cal-grid-header",
                        span { class: "cal-label-col", "Mix / Phase" }
                        for m in MONTHS {
                            span { class: "cal-month-cell", "{m}" }
                        }
                    }
                    for z in zones.iter() {
                        {
                            let zid = z.id;
                            let is_sel = active.includes(zid);
                            let col = z.css_color;
                            rsx! {
                                div {
                                    class: if is_sel { "cal-grid-row active" } else { "cal-grid-row" },
                                    onclick: move |_| {
                                        let next = if *planting_zone_filter.read() == PlantingZoneFilter::Single(zid) {
                                            PlantingZoneFilter::None
                                        } else {
                                            PlantingZoneFilter::Single(zid)
                                        };
                                        planting_zone_filter.set(next);
                                    },
                                    span { class: "cal-label-col",
                                        span {
                                            class: "zone-swatch",
                                            style: "background: {col};"
                                        }
                                        "{z.code}"
                                    }
                                    for on in z.months_active {
                                        span {
                                            class: "cal-bar-cell",
                                            style: if on {
                                                format!("background: {col}; opacity: {};", if is_sel { "0.95" } else { "0.62" })
                                            } else {
                                                "background: rgba(148,163,184,0.10);".to_string()
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                // Detailed Broadcast Mix & Planting Zone Cards
                for z in zones.into_iter() {
                    {
                        let zid = z.id;
                        let is_sel = active.includes(zid);
                        let col = z.css_color;
                        let fx = z.focus_x;
                        let fz = z.focus_z;
                        let fdist = z.focus_dist;
                        let t_focus = terrain.clone();
                        rsx! {
                            div {
                                class: if is_sel { "zone-card active" } else { "zone-card" },
                                style: if is_sel {
                                    format!("border-color: {col}; box-shadow: 0 0 0 1px {col}44 inset;")
                                } else {
                                    String::new()
                                },
                                onclick: move |_| {
                                    let next = if *planting_zone_filter.read() == PlantingZoneFilter::Single(zid) {
                                        PlantingZoneFilter::None
                                    } else {
                                        PlantingZoneFilter::Single(zid)
                                    };
                                    planting_zone_filter.set(next);
                                },
                                div { class: "zone-card-head",
                                    div { style: "display: flex; align-items: center; gap: 7px; min-width: 0;",
                                        span { class: "zone-swatch lg", style: "background: {col};" }
                                        div {
                                            div { class: "zone-card-title", "{z.code} · {z.title}" }
                                            div { class: "zone-card-window", "{z.window}" }
                                        }
                                    }
                                    button {
                                        class: "btn small",
                                        onclick: move |e| {
                                            e.stop_propagation();
                                            planting_zone_filter.set(PlantingZoneFilter::Single(zid));
                                            camera.set(CameraState::focus_zone(fx, fz, fdist, &t_focus));
                                        },
                                        "Focus 3D"
                                    }
                                }
                                div { class: "zone-meta-row",
                                    strong { "Zone: " }
                                    "{z.soil_target}"
                                }
                                div { class: "zone-meta-row",
                                    strong { "Mix: " }
                                    "{z.mix_summary}"
                                }
                                div { class: "zone-meta-row",
                                    strong { "Rate: " }
                                    span { class: "mono", "{z.seeding_rate}" }
                                }
                                div { class: "zone-meta-row muted",
                                    strong { "Method: " }
                                    "{z.fukuoka_method}"
                                }
                                div { class: "zone-meta-row muted",
                                    strong { "Source: " }
                                    "{z.sourcing}"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
