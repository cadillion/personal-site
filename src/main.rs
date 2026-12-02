mod archive;
mod bg_pattern;
mod home;
mod icons;
mod media;
mod orrery;
mod playground;

use archive::ArchivePage;
use dioxus::prelude::*;
use goose_creek_3d::GooseCreekApp;
use home::Home;
use playground::PlaygroundPage;

fn main() {
    dioxus::launch(App);
}

#[derive(Clone, Routable, Debug, PartialEq)]
pub enum Route {
    #[route("/")]
    Home {},
    #[route("/archive")]
    Archive {},
    #[route("/playground")]
    Playground {},
    #[route("/goose-creek-3d")]
    GooseCreek {},
    #[route("/:..segments")]
    Fallback { segments: Vec<String> },
}

#[component]
fn Archive() -> Element {
    rsx! { ArchivePage {} }
}

#[component]
fn Playground() -> Element {
    rsx! { PlaygroundPage {} }
}

#[component]
fn GooseCreek() -> Element {
    rsx! { GooseCreekApp {} }
}

#[component]
fn Fallback(segments: Vec<String>) -> Element {
    match segments.first().map(|s| s.as_str()) {
        Some("goose-creek-3d") => rsx! { GooseCreekApp {} },
        Some("playground") => rsx! { PlaygroundPage {} },
        Some("archive") => rsx! { ArchivePage {} },
        _ => rsx! { Home {} },
    }
}

#[component]
fn App() -> Element {
    rsx! {
        document::Link { rel: "preconnect", href: "https://fonts.googleapis.com" }
        document::Link { rel: "preconnect", href: "https://fonts.gstatic.com" }
        document::Link {
            rel: "stylesheet",
            href: "https://fonts.googleapis.com/css2?family=JetBrains+Mono:wght@400;500&family=Space+Grotesk:wght@400;500;600;700&family=Zilla+Slab:ital,wght@0,400;0,500;0,600;1,400&display=swap",
        }
        Router::<Route> {}
    }
}
