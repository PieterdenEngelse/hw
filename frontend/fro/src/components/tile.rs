use crate::app::Route;
use crate::components::InfoButton;
use dioxus::prelude::*;
use dioxus_router::Link;

/// A card with a title and its info button in the header. Every tile gets
/// one (CLAUDE.md), so the info text is a required prop. With `to`, the
/// title links to the tile's own page.
#[component]
pub fn Tile(
    title: String,
    info: String,
    #[props(default)] to: Option<Route>,
    /// Shown right after the title, in the header (the Diagram link on /processor).
    #[props(default = VNode::empty())]
    after_title: Element,
    #[props(default)] children: Element,
) -> Element {
    rsx! {
        div { class: "card border border-base-300 bg-base-100",
            div { class: "card-body gap-3",
                div { class: "flex items-center justify-between gap-3",
                    div { class: "flex flex-wrap items-baseline gap-x-3",
                        h2 { class: "card-title",
                            if let Some(to) = to {
                                Link { class: "link link-primary link-hover", to, "{title}" }
                            } else {
                                "{title}"
                            }
                        }
                        {after_title}
                    }
                    InfoButton { title: title.clone(), body: info }
                }
                {children}
            }
        }
    }
}

/// The responsive grid tiles sit in.
#[component]
pub fn TileGrid(children: Element) -> Element {
    rsx! {
        div { class: "grid grid-cols-1 gap-4 md:grid-cols-2 xl:grid-cols-3", {children} }
    }
}
