use crate::icons::DayNightSlider;
use crate::Route;
use dioxus::prelude::*;

const SITE_CSS: &str = include_str!("../assets/site.css");
const ARCHIVE_2012_DIR: Asset = asset!("/assets/archive-2012");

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

/// Archived 2012 portfolio site (mirrored directly from coltondillion.com)
#[component]
pub fn ArchivePage() -> Element {
    let mut night_mode = use_signal(load_saved_night);
    let is_night = *night_mode.read();
    let theme_attr = if is_night { "dusk" } else { "paper" };
    let archive_src = format!("{ARCHIVE_2012_DIR}/index.html");

    rsx! {
        style { "{SITE_CSS}" }
        div { class: "site-root archive-shell", "data-theme": "{theme_attr}",
            nav { class: "archive-topbar", aria_label: "Archive navigation",
                div { class: "nav-brand",
                    Link { class: "ghost-btn", to: Route::Home {}, "← Home" }
                    span { class: "archive-bar-title", "2012 Portfolio Archive" }
                }
                div { class: "nav-actions",
                    a {
                        class: "ghost-btn",
                        href: "{archive_src}",
                        target: "_blank",
                        rel: "noopener",
                        "Standalone ↗"
                    }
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

            iframe {
                class: "archive-iframe",
                src: "{archive_src}",
                title: "2012 Portfolio Archive — Colton Dillion",
            }
        }
    }
}
