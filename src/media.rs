use dioxus::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum MediaFilter {
    All,
    Talks,
    Podcasts,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum MediaKind {
    Talk,
    Panel,
    Podcast,
    Interview,
}

impl MediaKind {
    fn label(self) -> &'static str {
        match self {
            MediaKind::Talk => "Talk",
            MediaKind::Panel => "Panel",
            MediaKind::Podcast => "Podcast",
            MediaKind::Interview => "Interview",
        }
    }

    fn matches(self, filter: MediaFilter) -> bool {
        match filter {
            MediaFilter::All => true,
            MediaFilter::Talks => matches!(self, MediaKind::Talk | MediaKind::Panel),
            MediaFilter::Podcasts => matches!(self, MediaKind::Podcast | MediaKind::Interview),
        }
    }
}

struct MediaAppearance {
    date: &'static str,
    duration: &'static str,
    title: &'static str,
    venue: &'static str,
    kind: MediaKind,
    url: &'static str,
}

const APPEARANCES: &[MediaAppearance] = &[
    MediaAppearance {
        date: "Nov 2026",
        duration: "11:15",
        title: "How close quantum is to breaking today's cryptography",
        venue: "Korea Blockchain Week, Seoul",
        kind: MediaKind::Interview,
        url: "https://www.youtube.com/watch?v=lV72dNZlN5I",
    },
    MediaAppearance {
        date: "Oct 2026",
        duration: "57:13",
        title: "The quantum security threat",
        venue: "CypherTalk Podcast",
        kind: MediaKind::Podcast,
        url: "https://podcasts.apple.com/us/podcast/the-quantum-security-threat-with-colton-dillion-dr/id1874536913?i=1000797747888",
    },
    MediaAppearance {
        date: "Oct 2026",
        duration: "18:35",
        title: "The reinvention of finance: AI, global payments and digital trust",
        venue: "Money20/20 USA, Las Vegas",
        kind: MediaKind::Interview,
        url: "https://www.youtube.com/watch?v=xUClT8R8ok8&t=1381s",
    },
    MediaAppearance {
        date: "Oct 2026",
        duration: "27:32",
        title: "Bringing PQC to production",
        venue: "Quantum & Privacy Day 2026",
        kind: MediaKind::Panel,
        url: "https://www.youtube.com/watch?v=aX_9HJ5oMoo",
    },
    MediaAppearance {
        date: "Sep 2026",
        duration: "38:41",
        title: "Crypto, quantum and the open compute marketplace",
        venue: "Entangled Things Podcast",
        kind: MediaKind::Podcast,
        url: "https://podcasts.apple.com/us/podcast/episode-150-colton-dillion-and-rick-carback-on-crypto/id1552714727?i=1000792129362",
    },
    MediaAppearance {
        date: "Sep 2026",
        duration: "50:58",
        title: "Q-Day, quantum and the impact on Bitcoin",
        venue: "Quantus Podcast",
        kind: MediaKind::Podcast,
        url: "https://www.youtube.com/watch?v=qXvgN8GY_NY",
    },
    MediaAppearance {
        date: "Sep 2026",
        duration: "54:27",
        title: "Building the worldwide quantum computer",
        venue: "NaoX Protocol",
        kind: MediaKind::Interview,
        url: "https://www.youtube.com/watch?v=QtkgTjDls_U",
    },
    MediaAppearance {
        date: "Aug 2026",
        duration: "63:50",
        title: "What Bitcoiners should know about quantum",
        venue: "Denver BitDevs",
        kind: MediaKind::Talk,
        url: "https://www.youtube.com/watch?v=fxU7GYYE6TY",
    },
    MediaAppearance {
        date: "Jul 2026",
        duration: "1:26",
        title: "How Postquant is building the worldwide quantum computer",
        venue: "Unchained Podcast",
        kind: MediaKind::Podcast,
        url: "https://www.youtube.com/watch?v=tQXZLsFmCzM",
    },
    MediaAppearance {
        date: "Jul 2026",
        duration: "21:00",
        title: "The Worldwide Quantum Computer",
        venue: "Quantum.Tech World 2026",
        kind: MediaKind::Talk,
        url: "https://www.youtube.com/watch?v=t5ebcB-2xL4",
    },
    MediaAppearance {
        date: "Jun 2026",
        duration: "31:40",
        title: "Blockchain meets quantum",
        venue: "D-Wave · Quantum Matters Podcast",
        kind: MediaKind::Podcast,
        url: "https://www.youtube.com/watch?v=fxzXYigY0_0",
    },
    MediaAppearance {
        date: "Apr 2026",
        duration: "21:56",
        title: "Quantum is closer than you think",
        venue: "CCN",
        kind: MediaKind::Interview,
        url: "https://www.youtube.com/watch?v=PkVIzFaHWno",
    },
    MediaAppearance {
        date: "Apr 2026",
        duration: "2:55",
        title: "Google's quantum warning: crypto threat closer than expected",
        venue: "CNET · What the Future",
        kind: MediaKind::Interview,
        url: "https://www.youtube.com/watch?v=mrLVk7RW5mA",
    },
    MediaAppearance {
        date: "Feb 2026",
        duration: "14:03",
        title: "The world's shared quantum computer",
        venue: "ETHDenver 2026",
        kind: MediaKind::Talk,
        url: "https://www.youtube.com/watch?v=8n6NrVBAQuo",
    },
    MediaAppearance {
        date: "Feb 2025",
        duration: "8:07",
        title: "L3s? …But Why?",
        venue: "ETHDenver 2025 · DEGEN",
        kind: MediaKind::Talk,
        url: "https://youtu.be/HaCr8MqMmUU",
    },
    MediaAppearance {
        date: "Feb 2022",
        duration: "15:24",
        title: "How to Compare Cryptocurrency Protocols",
        venue: "ETHDenver 2022",
        kind: MediaKind::Talk,
        url: "https://youtu.be/C3adVleZ-Gs",
    },
];

#[component]
pub fn MediaSection() -> Element {
    let mut filter = use_signal(|| MediaFilter::All);
    let active_filter = *filter.read();

    let total_count = APPEARANCES.len();
    let talks_count = APPEARANCES
        .iter()
        .filter(|a| a.kind.matches(MediaFilter::Talks))
        .count();
    let podcasts_count = APPEARANCES
        .iter()
        .filter(|a| a.kind.matches(MediaFilter::Podcasts))
        .count();

    rsx! {
        section { id: "media", class: "section-block",
            div {
                class: "section-head media-head",
                onpointerdown: move |e| e.stop_propagation(),
                onclick: move |e| e.stop_propagation(),
                div { class: "section-head-left",
                    span { class: "section-index", "02" }
                    h2 { class: "section-title", "Media" }
                }
                div { class: "media-filters", role: "group", aria_label: "Filter media appearances",
                    button {
                        class: if active_filter == MediaFilter::All { "circuit-btn is-active" } else { "circuit-btn" },
                        onclick: move |_| filter.set(MediaFilter::All),
                        "All ({total_count})"
                    }
                    button {
                        class: if active_filter == MediaFilter::Talks { "circuit-btn is-active" } else { "circuit-btn" },
                        onclick: move |_| filter.set(MediaFilter::Talks),
                        "Talks & Panels ({talks_count})"
                    }
                    button {
                        class: if active_filter == MediaFilter::Podcasts { "circuit-btn is-active" } else { "circuit-btn" },
                        onclick: move |_| filter.set(MediaFilter::Podcasts),
                        "Podcasts & Interviews ({podcasts_count})"
                    }
                }
            }

            div {
                class: "work-list",
                onpointerdown: move |e| e.stop_propagation(),
                onclick: move |e| e.stop_propagation(),
                for item in APPEARANCES.iter().filter(|a| a.kind.matches(active_filter)) {
                    a {
                        class: "media-row",
                        href: "{item.url}",
                        target: "_blank",
                        rel: "noopener",
                        div { class: "media-date-col",
                            span { class: "media-date", "{item.date}" }
                            span { class: "media-dur", "{item.duration}" }
                        }
                        div { class: "media-main",
                            div { class: "media-title", "{item.title}" }
                            div { class: "media-venue", "{item.venue}" }
                        }
                        div { class: "media-meta-col",
                            span { class: "media-badge", "{item.kind.label()}" }
                            span { class: "media-arrow", "↗" }
                        }
                    }
                }
            }
        }
    }
}
