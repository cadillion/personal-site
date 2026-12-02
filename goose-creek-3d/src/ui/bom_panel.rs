use crate::bom::BomReport;
use crate::ui::{format_usd, trigger_download, ActiveDrawer};
use dioxus::prelude::*;

#[component]
pub fn BomPanel(
    bom: BomReport,
    active_branch: String,
    mut drawer: Signal<ActiveDrawer>,
) -> Element {
    let csv_payload = bom.to_csv();
    let json_payload = serde_json::to_string_pretty(&bom).unwrap_or_default();

    rsx! {
        section { class: "drawer",
            div { class: "drawer-header",
                div {
                    div { class: "drawer-title", "Automated Bill of Materials (BOM)" }
                    div { class: "brand-sub", "Live parametric estimate for branch '{active_branch}'" }
                }
                div { class: "topbar-group",
                    button {
                        class: "btn small green",
                        onclick: move |_| trigger_download("goose-creek-bom.csv", &csv_payload, "text/csv"),
                        "Export CSV"
                    }
                    button {
                        class: "btn small",
                        onclick: move |_| trigger_download("goose-creek-bom.json", &json_payload, "application/json"),
                        "JSON"
                    }
                    button {
                        class: "btn small",
                        onclick: move |_| drawer.set(ActiveDrawer::None),
                        "✕"
                    }
                }
            }

            div { class: "drawer-body",
                div { class: "kpi-grid",
                    div { class: "kpi-box",
                        div { class: "kpi-label", "Total Estimated Cost" }
                        div { class: "kpi-value", "{format_usd(bom.grand_total_usd)}" }
                        div { class: "kpi-sub", "Materials & earthwork estimate" }
                    }
                    div { class: "kpi-box",
                        div { class: "kpi-label", "Agrisolar Generation" }
                        div { class: "kpi-value", "{bom.agrisolar_kw_dc:.2} kW" }
                        div { class: "kpi-sub", "~{bom.agrisolar_kwh_yr / 1000.0:.1} MWh/yr (Casper 5.45 PSH)" }
                    }
                    div { class: "kpi-box",
                        div { class: "kpi-label", "Prairie Bund Runoff Capture" }
                        div { class: "kpi-value", "{bom.bund_capture_gallons_storm:.0} gal" }
                        div { class: "kpi-sub", "{bom.bund_regreened_sqft / 43560.0:.2} acres re-greening zone" }
                    }
                    div { class: "kpi-box",
                        div { class: "kpi-label", "Total Earthwork Volume" }
                        div { class: "kpi-value", "{bom.total_excavation_cy:.0} cu yd" }
                        div { class: "kpi-sub", "Pool, rabbit den, greenhouse & bunds" }
                    }
                }

                for cat in bom.categories.iter() {
                    div { class: "section-card",
                        div { class: "section-title",
                            span {
                                "{cat.category}"
                                if !cat.enabled { " (Disabled)" }
                            }
                            span { class: "mod-cost", "{format_usd(cat.subtotal_usd)}" }
                        }
                        div { class: "brand-sub", style: "margin-bottom: 6px;", "{cat.highlight_metric}" }
                        if !cat.items.is_empty() {
                            table { class: "bom-table",
                                thead {
                                    tr {
                                        th { "Material / Scope" }
                                        th { class: "num", "Qty" }
                                        th { class: "num", "Unit $" }
                                        th { class: "num", "Total" }
                                    }
                                }
                                tbody {
                                    for item in cat.items.iter() {
                                        tr {
                                            td {
                                                div { style: "font-weight: 500;", "{item.item}" }
                                                div { style: "font-size: 10.5px; color: var(--text-muted);", "{item.spec}" }
                                            }
                                            td { class: "num", "{item.quantity:.0} {item.unit}" }
                                            td { class: "num", "{format_usd(item.unit_cost_usd)}" }
                                            td { class: "num", "{format_usd(item.total_usd())}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
