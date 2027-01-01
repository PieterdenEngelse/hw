//! The page a processor family, distribution, Windows version or Windows
//! assembler tile opens:
//! what it is (the tile's info text) and its body text, under the kind's
//! own heading (`TileLink`). Windows versions and assemblers share
//! /assem/windows/:entry, families and distributions /assem/linux/:entry;
//! their names do not collide.
use crate::app::Route;
use crate::components::{InfoButton, RichText};
use crate::pages::distros::{find, Distro, TileLink};
use crate::pages::variants::{self, Variant};
use crate::pages::PageNotFound;
use dioxus::prelude::*;
use dioxus_router::Link;

#[component]
pub fn LinuxEntryPage(entry: String) -> Element {
    if let Some(v) = variants::find(&entry) {
        return rsx! { VariantPage { v } };
    }
    lookup(&[TileLink::LinuxDistro], "linux", entry)
}

/// A processor family: what it is, its registers and tools, and a whole
/// program (run under qemu-user when it was written, see variants.rs).
#[component]
fn VariantPage(v: &'static Variant) -> Element {
    rsx! {
        div { class: "flex flex-col gap-4",
            div { class: "text-sm",
                Link { class: "link link-primary link-hover", to: Route::Assem {}, "Assem" }
                " / "
                Link { class: "link link-primary link-hover", to: Route::LinuxPage {}, "Linux" }
                " / {v.name}"
            }
            h1 { class: "text-2xl font-semibold", "{v.name}" }
            div { class: "gap-8 md:columns-2 xl:columns-3",
                section { class: "mb-4 break-inside-avoid",
                    h2 { class: "mb-1 text-lg font-semibold", "What it is" }
                    RichText { text: v.info }
                }
                section { class: "mb-4 break-inside-avoid",
                    h2 { class: "mb-1 text-lg font-semibold",
                        if let Some(parts) = v.parts {
                            for (i , (label , text)) in ["Registers", "system calls", "tools"].into_iter().zip(parts.iter()).enumerate() {
                                span { key: "{label}",
                                    if i > 0 {
                                        ", "
                                    }
                                    InfoButton {
                                        title: format!("{}: {}", v.name, label),
                                        label,
                                        wide: true,
                                        RichText { text: *text, class: "text-base-content/80" }
                                    }
                                }
                            }
                        } else {
                            "Registers, system calls, tools"
                        }
                    }
                    RichText { text: v.body, class: "mb-2" }
                }
                section { class: "mb-4 break-inside-avoid",
                    h2 { class: "mb-1 text-lg font-semibold", "A whole program" }
                    p { class: "mb-2 text-sm leading-relaxed", "It ends at once with exit code 42." }
                    pre { class: "rounded bg-base-200 p-2 font-mono text-xs", "{v.exit}" }
                }
            }
        }
    }
}

#[component]
pub fn WindowsEntryPage(entry: String) -> Element {
    lookup(
        &[
            TileLink::WindowsAssembler,
            TileLink::WindowsVersion,
            TileLink::WslDistro,
        ],
        "windows",
        entry,
    )
}

fn lookup(kinds: &[TileLink], system: &str, entry: String) -> Element {
    let found = kinds
        .iter()
        .find_map(|&k| find(k.items(), &entry).map(|d| (k, d)));
    match found {
        Some((kind, d)) => rsx! { EntryPage { kind, d } },
        None => rsx! { PageNotFound { segments: vec!["assem".into(), system.into(), entry] } },
    }
}

#[component]
fn EntryPage(kind: TileLink, d: &'static Distro) -> Element {
    let (parent, parent_route) = kind.parent();
    rsx! {
        div { class: "flex flex-col gap-4",
            div { class: "text-sm",
                Link { class: "link link-primary link-hover", to: Route::Assem {}, "Assem" }
                " / "
                Link { class: "link link-primary link-hover", to: parent_route, "{parent}" }
                " / {d.name}"
            }
            h1 { class: "text-2xl font-semibold", "{d.name}" }
            div { class: "gap-8 md:columns-2 xl:columns-3",
                section { class: "mb-4 break-inside-avoid",
                    h2 { class: "mb-1 text-lg font-semibold", "What it is" }
                    RichText { text: d.info }
                }
                section { class: "mb-4 break-inside-avoid",
                    h2 { class: "mb-1 text-lg font-semibold", "{kind.body_heading()}" }
                    RichText { text: d.body, class: "mb-2" }
                }
            }
        }
    }
}
