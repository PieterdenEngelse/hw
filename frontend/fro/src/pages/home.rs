use crate::api;
use crate::app::Route;
use crate::components::{Tile, TileGrid, NOTE_CLASS};
use dioxus::prelude::*;
use dioxus_router::Link;

const APP_INFO: &str = "Whether the app is running, and which version answers.\n\nNot reachable means nothing answers on its address: start it with just run, or just deploy for the installed copy.";

#[component]
pub fn Home() -> Element {
    rsx! {
        TileGrid {
            Tile { title: "App", info: APP_INFO, to: Route::AppPage {},
                p { class: NOTE_CLASS, "Whether the app is running, which version answers, and how it was started." }
            }
        }
    }
}

/// The App tile's page: the backend's answer to /api/health. "Asking",
/// "not reachable" and an answer stay three distinct states (CLAUDE.md).
#[component]
pub fn AppPage() -> Element {
    let health = use_resource(api::health);
    rsx! {
        div { class: "flex flex-col gap-4",
            div { class: "text-sm",
                Link { class: "link link-primary link-hover", to: Route::Home {}, "HW" }
                " / App"
            }
            h1 { class: "text-2xl font-semibold", "App" }
            match &*health.read() {
                None => rsx! {
                    p { class: NOTE_CLASS, "Asking…" }
                },
                Some(Err(e)) => rsx! {
                    p { class: "text-sm text-error", "Not reachable: {e}" }
                    p { class: NOTE_CLASS, "Nothing answers on the app's address: start it with just run, or just deploy for the installed copy." }
                },
                Some(Ok(h)) => rsx! {
                    p { class: "text-sm",
                        span { class: "badge badge-success badge-sm mr-2", "{h.status.clone().unwrap_or_default()}" }
                        "version {h.version.clone().unwrap_or_default()}"
                    }
                    p { class: NOTE_CLASS,
                        if h.systemd == Some(true) {
                            "Started by systemd (hw.service)."
                        } else {
                            "Started by hand (just run), not by systemd."
                        }
                    }
                },
            }
        }
    }
}
