use crate::bg_pattern::PanningHexBackground;
use crate::icons::{
    AcornsIcon, ArchiveIcon, DayNightSlider, DegenIcon, GitHubIcon, HedgehogIcon, InfiniteSumIcon,
    QuipIcon, XIcon,
};
use crate::media::MediaSection;
use crate::orrery::QuantumOrrery;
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
pub fn Home() -> Element {
    let mut night_mode = use_signal(load_saved_night);
    let mut bg_clicks = use_signal(|| 0_u64);
    // Track pointerdown on the background itself so dragging from the 3D Bloch sphere
    // onto the background never triggers a pattern advance on release.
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

            // Automatic slow-cycling + click-to-advance Tiffany Stained-Glass Engineering Mosaic
            PanningHexBackground {
                dark: is_night,
                advance_clicks: *bg_clicks.read(),
            }

            div { class: "page-frame",
                // Minimal Top Bar
                nav {
                    class: "nav-bar",
                    aria_label: "Primary",
                    onpointerdown: move |e| e.stop_propagation(),
                    onclick: move |e| e.stop_propagation(),
                    a { class: "nav-brand", href: "#top",
                        span { class: "nav-name", "Colton Dillion" }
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
                        Link {
                            class: "ghost-btn accent",
                            to: Route::Playground {},
                            "Playground"
                        }
                    }
                }

                // Clean Hero + Interactive 3D Bloch Sphere Qubit Array Centerpiece
                header { id: "top", class: "hero",
                    div {
                        h1 { class: "hero-title", "Colton Dillion" }
                        p { class: "hero-subtitle",
                            "Engineer and founder. Distributed systems, quantum, cryptography, markets, fabs, and farms."
                        }
                        div {
                            class: "cta-row",
                            onpointerdown: move |e| e.stop_propagation(),
                            onclick: move |e| e.stop_propagation(),
                            div { class: "icon-bar",
                                a {
                                    class: "icon-link",
                                    href: "https://quip.network",
                                    target: "_blank",
                                    rel: "noopener",
                                    title: "Quip Network",
                                    aria_label: "Quip Network",
                                    QuipIcon { size: 18 }
                                }
                                a {
                                    class: "icon-link",
                                    href: "https://degen.tips",
                                    target: "_blank",
                                    rel: "noopener",
                                    title: "Degen",
                                    aria_label: "Degen",
                                    DegenIcon { size: 18 }
                                }
                                a {
                                    class: "icon-link",
                                    href: "https://hedgehog.app",
                                    target: "_blank",
                                    rel: "noopener",
                                    title: "Hedgehog",
                                    aria_label: "Hedgehog",
                                    HedgehogIcon { size: 18 }
                                }
                                a {
                                    class: "icon-link",
                                    href: "https://infinitesumltd.com",
                                    target: "_blank",
                                    rel: "noopener",
                                    title: "Infinite Sum Ltd.",
                                    aria_label: "Infinite Sum Ltd.",
                                    InfiniteSumIcon { size: 18 }
                                }
                                a {
                                    class: "icon-link",
                                    href: "https://acorns.com",
                                    target: "_blank",
                                    rel: "noopener",
                                    title: "Acorns",
                                    aria_label: "Acorns",
                                    AcornsIcon { size: 18 }
                                }
                                a {
                                    class: "icon-link",
                                    href: "https://github.com/cadillion",
                                    target: "_blank",
                                    rel: "noopener",
                                    title: "GitHub",
                                    aria_label: "GitHub",
                                    GitHubIcon { size: 18 }
                                }
                                a {
                                    class: "icon-link",
                                    href: "https://x.com/cadillion",
                                    target: "_blank",
                                    rel: "noopener",
                                    title: "X",
                                    aria_label: "X",
                                    XIcon { size: 16 }
                                }
                            }
                        }
                    }

                    QuantumOrrery { dark: is_night }
                }

                // Selected Work & Verified Outcomes
                section { id: "work", class: "section-block",
                    div { class: "section-head",
                        div { class: "section-head-left",
                            span { class: "section-index", "01" }
                            h2 { class: "section-title", "Selected Work" }
                        }
                    }

                    div {
                        class: "work-list",
                        onpointerdown: move |e| e.stop_propagation(),
                        onclick: move |e| e.stop_propagation(),

                        div { class: "work-row",
                            div { class: "work-link-col",
                                a {
                                    class: "icon-link subtle",
                                    href: "https://quip.network",
                                    target: "_blank",
                                    rel: "noopener",
                                    title: "Quip Network",
                                    aria_label: "Quip Network",
                                    QuipIcon { size: 18 }
                                }
                            }
                            div {
                                h3 { class: "work-name",
                                    a { href: "https://quip.network", target: "_blank", rel: "noopener", "Quip Network" }
                                }
                                div { class: "work-role", "Co-Founder & CEO · Postquant Labs" }
                            }
                            div { class: "work-metric",
                                "The worldwide quantum computer. A decentralized hybrid quantum-HPC protocol & post-quantum security layer."
                            }
                        }

                        div { class: "work-row",
                            div { class: "work-link-col",
                                a {
                                    class: "icon-link subtle",
                                    href: "https://degen.tips",
                                    target: "_blank",
                                    rel: "noopener",
                                    title: "Degen",
                                    aria_label: "Degen",
                                    DegenIcon { size: 18 }
                                }
                            }
                            div {
                                h3 { class: "work-name",
                                    a { href: "https://degen.tips", target: "_blank", rel: "noopener", "Degen" }
                                }
                                div { class: "work-role", "Co-Founder & COO · Gentlemen Labs" }
                            }
                            div { class: "work-metric",
                                "$3B ATH FDV · Farcaster tipping economy deployed as a Base L3 which drove $480M in payments for 1M+ micro-content creators."
                            }
                        }

                        div { class: "work-row",
                            div { class: "work-link-col",
                                a {
                                    class: "icon-link subtle",
                                    href: "https://hedgehog.app",
                                    target: "_blank",
                                    rel: "noopener",
                                    title: "Hedgehog",
                                    aria_label: "Hedgehog",
                                    HedgehogIcon { size: 18 }
                                }
                            }
                            div {
                                h3 { class: "work-name",
                                    a { href: "https://hedgehog.app", target: "_blank", rel: "noopener", "Hedgehog" }
                                }
                                div { class: "work-role", "Co-Founder, CEO & CTO" }
                            }
                            div { class: "work-metric",
                                "Backed by Y Combinator (S21), Dragonfly Capital & Offline VC · shipped the first regulated crypto robo-advisor operating through non-custodial MPC wallets and exchange APIs."
                            }
                        }

                        div { class: "work-row",
                            div { class: "work-link-col",
                                a {
                                    class: "icon-link subtle",
                                    href: "https://infinitesumltd.com",
                                    target: "_blank",
                                    rel: "noopener",
                                    title: "Infinite Sum Ltd.",
                                    aria_label: "Infinite Sum Ltd.",
                                    InfiniteSumIcon { size: 18 }
                                }
                            }
                            div {
                                h3 { class: "work-name",
                                    a { href: "https://infinitesumltd.com", target: "_blank", rel: "noopener", "Infinite Sum Ltd." }
                                }
                                div { class: "work-role", "Product Design & Venture Studio" }
                            }
                            div { class: "work-metric",
                                "Zero-to-one product, identity, media, and capital-raising consultancy for the Fortune 500 & early-stage startups. (Hyliion, ASQ:HYLN · $3.4B ATH cap)"
                            }
                        }

                        div { class: "work-row",
                            div { class: "work-link-col",
                                a {
                                    class: "icon-link subtle",
                                    href: "https://acorns.com",
                                    target: "_blank",
                                    rel: "noopener",
                                    title: "Acorns",
                                    aria_label: "Acorns",
                                    AcornsIcon { size: 18 }
                                }
                            }
                            div {
                                h3 { class: "work-name",
                                    a { href: "https://acorns.com", target: "_blank", rel: "noopener", "Acorns" }
                                }
                                div { class: "work-role", "Global Director & CMO" }
                            }
                            div { class: "work-metric",
                                "$2.2B ATH cap · Core early team responsible for first 2M+ downloads, U.S. broker-dealer & RIA formation, Australian joint venture (Raiz, ASX:RZI · $227M ATH cap)."
                            }
                        }

                        div { class: "work-row",
                            div { class: "work-link-col",
                                Link {
                                    class: "icon-link subtle",
                                    to: Route::Archive {},
                                    title: "Portfolio Archive",
                                    aria_label: "Portfolio Archive",
                                    ArchiveIcon { size: 18 }
                                }
                            }
                            div {
                                h3 { class: "work-name",
                                    Link { to: Route::Archive {}, "Portfolio Archive" }
                                }
                                div { class: "work-role", "Past Projects and Hobbies" }
                            }
                            div { class: "work-metric",
                                "Early product, hardware & stage portfolio — Procter & Gamble (Tampax Radiant), General Motors (PACE vehicle), Nike+ (TuneUp), Intel, Wrigley, and more."
                            }
                        }
                    }
                }

                // Media: Podcasts, Talks & Conference Appearances
                MediaSection {}

                // Clean CC0 Footer
                footer {
                    id: "links",
                    class: "footer",
                    onpointerdown: move |e| e.stop_propagation(),
                    onclick: move |e| e.stop_propagation(),
                    div { class: "footer-meta", "CC0 cadillion 2026" }
                }
            }
        }
    }
}
