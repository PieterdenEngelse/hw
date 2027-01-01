use crate::app::Route;
use crate::components::ThemeToggle;
use dioxus::prelude::*;
use dioxus_router::Link;

#[component]
pub fn Header() -> Element {
    rsx! {
        // min-h-0 py-1.5: daisyUI's navbar holds 4rem whatever it contains;
        // this sizes the bar to its tallest item, the 2rem theme button.
        header { class: "navbar sticky top-0 z-10 min-h-0 gap-6 border-b border-base-300 bg-base-100 px-4 py-1.5",
            div { class: "flex flex-1 items-center gap-3",
                Link { class: "text-lg font-semibold", to: Route::Home {}, "HW" }
                nav { class: "ml-6 flex gap-4 whitespace-nowrap",
                    Link { class: "link link-hover", to: Route::ProcessorPage {}, "Processor" }
                    Link { class: "link link-hover", to: Route::Assem {}, "Assem" }
                    Link { class: "link link-hover", to: Route::RegistersPage {}, "Registers" }
                    Menu {
                        label: "Exercises",
                        items: vec![
                            ("x86-64", Route::ExercisesCoursePage { course: "intel".into() }),
                            ("Arm", Route::ExercisesCoursePage { course: "arm".into() }),
                        ],
                    }
                    Menu {
                        label: "Sec",
                        items: vec![
                            ("Linux", Route::SecSystemPage { system: "linux".into() }),
                            ("Windows", Route::SecSystemPage { system: "windows".into() }),
                        ],
                    }
                }
            }
            // Right flank: justify-end keeps its contents against the edge.
            div { class: "flex flex-1 items-center justify-end gap-3", ThemeToggle {} }
        }
    }
}

/// A header entry that opens a menu on click ("Exercises": one page per
/// course; "Sec": the security pages, one per system). Picking an item, or
/// clicking anywhere else, closes it.
#[component]
fn Menu(label: &'static str, items: Vec<(&'static str, Route)>) -> Element {
    let mut open = use_signal(|| false);
    let item = "block rounded px-3 py-1.5 text-sm hover:bg-base-200";
    rsx! {
        div { class: "relative",
            button {
                class: "link link-hover",
                "aria-haspopup": "true",
                "aria-expanded": "{open}",
                onclick: move |_| open.toggle(),
                "{label} ▾"
            }
            if open() {
                // Full-window catcher behind the menu: a click outside closes it.
                div { class: "fixed inset-0 z-10", onclick: move |_| open.set(false) }
                div { class: "absolute left-0 top-full z-20 mt-2 flex min-w-36 flex-col rounded-box border border-base-300 bg-base-100 p-1 shadow",
                    for (text , to) in items {
                        Link {
                            key: "{text}",
                            class: item,
                            to,
                            onclick: move |_| open.set(false),
                            "{text}"
                        }
                    }
                }
            }
        }
    }
}
