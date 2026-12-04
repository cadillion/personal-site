use crate::bom::BomReport;
use crate::planting::PlantingZoneFilter;
use crate::renderer::RenderSettings;
use crate::ui::{format_usd, ActiveDrawer, ToolMode};
use crate::vcs::DesignVcs;
use dioxus::prelude::*;

#[component]
pub fn TopBar(
    mut vcs: Signal<DesignVcs>,
    mut tool_mode: Signal<ToolMode>,
    mut drawer: Signal<ActiveDrawer>,
    mut render_settings: Signal<RenderSettings>,
    mut planting_zone_filter: Signal<PlantingZoneFilter>,
    mut measure_pts: Signal<[Option<glam::Vec3>; 2]>,
    bom: BomReport,
) -> Element {
    let vcs_read = vcs.read();
    let active_branch = vcs_read.active_branch.clone();
    let dirty = vcs_read.is_dirty();
    let branch_names: Vec<String> = vcs_read.branches.keys().cloned().collect();
    drop(vcs_read);

    let current_tool = *tool_mode.read();
    let current_drawer = *drawer.read();
    let cutaway = render_settings.read().cutaway_mode;
    let cal_btn_class = if current_drawer == ActiveDrawer::Calendar {
        "btn green active"
    } else if *planting_zone_filter.read() != PlantingZoneFilter::None {
        "btn warn-active"
    } else {
        "btn"
    };

    rsx! {
        header { class: "topbar",
            div { class: "brand",
                a {
                    href: "/playground",
                    class: "btn small",
                    style: "text-decoration: none;",
                    title: "Back to Playground",
                    "← Playground"
                }
                span { class: "brand-title", "Goose Creek" }
                span { class: "brand-sub", "Casper, WY · 20.0 ac" }
            }

            div { class: "topbar-group",
                span { class: "brand-sub", "branch:" }
                select {
                    class: "select-input",
                    value: "{active_branch}",
                    onchange: move |ev| {
                        let name = ev.value();
                        vcs.write().checkout_branch(&name);
                    },
                    for b in branch_names {
                        option { value: "{b}", selected: b == active_branch, "{b}" }
                    }
                }
                if dirty {
                    span { class: "dirty-dot", title: "Uncommitted modifications" }
                }
            }

            div { class: "topbar-group",
                button {
                    class: if current_tool == ToolMode::OrbitSelect { "btn active" } else { "btn" },
                    onclick: move |_| tool_mode.set(ToolMode::OrbitSelect),
                    "Select / Orbit"
                }
                button {
                    class: if current_tool == ToolMode::AddBund { "btn active" } else { "btn" },
                    onclick: move |_| tool_mode.set(ToolMode::AddBund),
                    "+ Place Bund"
                }
                button {
                    class: if current_tool == ToolMode::Measure { "btn active" } else { "btn" },
                    onclick: move |_| {
                        measure_pts.set([None, None]);
                        tool_mode.set(ToolMode::Measure);
                    },
                    "Measure"
                }
                button {
                    class: if cutaway { "btn warn-active" } else { "btn" },
                    title: "Toggle X-Ray Terrain & Interior Cutaway (inspect Underground Rabbit Den & floor plans)",
                    onclick: move |_| {
                        let cur = render_settings.read().cutaway_mode;
                        render_settings.write().cutaway_mode = !cur;
                    },
                    if cutaway { "Cutaway: ON" } else { "Underground / Cutaway" }
                }
            }

            div { class: "topbar-group",
                button {
                    class: "{cal_btn_class}",
                    title: "Open Planting Calendar & highlight 3D broadcast mix zones",
                    onclick: move |_| {
                        if current_drawer == ActiveDrawer::Calendar {
                            drawer.set(ActiveDrawer::None);
                        } else {
                            if *planting_zone_filter.read() == PlantingZoneFilter::None {
                                planting_zone_filter.set(PlantingZoneFilter::All);
                            }
                            drawer.set(ActiveDrawer::Calendar);
                        }
                    },
                    "Planting Calendar"
                }
                button {
                    class: if current_drawer == ActiveDrawer::Bom { "btn green active" } else { "btn green" },
                    onclick: move |_| {
                        let next = if current_drawer == ActiveDrawer::Bom { ActiveDrawer::None } else { ActiveDrawer::Bom };
                        drawer.set(next);
                    },
                    "BOM: {format_usd(bom.grand_total_usd)}"
                }
                button {
                    class: if current_drawer == ActiveDrawer::Git { "btn active" } else { "btn" },
                    onclick: move |_| {
                        let next = if current_drawer == ActiveDrawer::Git { ActiveDrawer::None } else { ActiveDrawer::Git };
                        drawer.set(next);
                    },
                    "Git Fork / Merge"
                }
            }
        }
    }
}
