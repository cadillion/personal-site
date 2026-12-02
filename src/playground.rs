use crate::bg_pattern::PanningHexBackground;
use crate::icons::DayNightSlider;
use crate::Route;
use dioxus::prelude::*;

const SITE_CSS: &str = include_str!("../assets/site.css");

fn load_saved_night() -> bool {
    web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .and_then(|s| s.get_item("cadillion-theme").ok().flatten())
        .map(|v| v == "dusk" || v == "night")
        .unwrap_or(false)
}

fn save_night(night: bool) {
    if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
        let _ = storage.set_item("cadillion-theme", if night { "night" } else { "day" });
    }
}

#[component]
pub fn PlaygroundPage() -> Element {
    let mut night_mode = use_signal(load_saved_night);
    let mut bg_clicks = use_signal(|| 0_u64);
    let mut bg_down_pos = use_signal(|| Option::<(f64, f64)>::None);

    let is_night = *night_mode.read();
    let theme_attr = if is_night { "dusk" } else { "paper" };

    rsx! {
        style { "{SITE_CSS}" }
        div {
            class: "site-root",
            "data-theme": "{theme_attr}",
            onpointerdown: move |e| {
                let c = e.client_coordinates();
                bg_down_pos.set(Some((c.x, c.y)));
            },
            onclick: move |e| {
                if let Some((dx0, dy0)) = *bg_down_pos.read() {
                    let c = e.client_coordinates();
                    if (c.x - dx0).hypot(c.y - dy0) < 6.0 {
                        let next = *bg_clicks.read() + 1;
                        bg_clicks.set(next);
                    }
                }
                bg_down_pos.set(None);
            },

            PanningHexBackground {
                dark: is_night,
                advance_clicks: *bg_clicks.read(),
            }

            div { class: "page-frame",
                nav {
                    class: "nav-bar",
                    aria_label: "Playground navigation",
                    onpointerdown: move |e| e.stop_propagation(),
                    onclick: move |e| e.stop_propagation(),
                    div { class: "nav-brand",
                        Link { class: "ghost-btn", to: Route::Home {}, "← Home" }
                        span { class: "nav-name", "Playground" }
                    }
                    div { class: "nav-actions",
                        DayNightSlider {
                            dark: is_night,
                            on_toggle: move |_| {
                                let next = !*night_mode.read();
                                night_mode.set(next);
                                save_night(next);
                            }
                        }
                    }
                }

                header { class: "playground-header",
                    h1 { class: "hero-title", "Playground" }
                    p { class: "hero-subtitle",
                        "Interactive sketches, spatial viewers, and computational experiments built in Rust & WebAssembly."
                    }
                }

                section { class: "section-block",
                    div { class: "section-head",
                        div { class: "section-head-left",
                            span { class: "section-index", "01" }
                            h2 { class: "section-title", "Experiments" }
                        }
                    }

                    div {
                        class: "work-list",
                        onpointerdown: move |e| e.stop_propagation(),
                        onclick: move |e| e.stop_propagation(),

                        Link {
                            class: "playground-row",
                            to: Route::GooseCreek {},
                            div { class: "playground-idx", "01" }
                            div {
                                h3 { class: "work-name", "Goose Creek 3D" }
                                div { class: "work-role", "WebGL · GIS Terrain · Rust / WASM" }
                            }
                            div { class: "work-metric",
                                "Interactive 3D topographic terrain, aerial orthophoto, solar study, BOM, and versioned site-planning sandbox for Goose Creek (20.0 ac, Casper, WY)."
                            }
                            div { class: "playground-cta",
                                span { class: "ghost-btn accent", "Open ↗" }
                            }
                        }
                    }
                }

                footer {
                    class: "footer",
                    onpointerdown: move |e| e.stop_propagation(),
                    onclick: move |e| e.stop_propagation(),
                    div { class: "footer-meta", "CC0 cadillion 2026" }
                }
            }
        }
    }
}
