use crate::app::Route;
use crate::components::RichText;
use crate::course::Os;
use crate::pages::assem::ToolsLine;
use crate::pages::lesson::use_host;
use crate::pages::PageNotFound;
use dioxus::prelude::*;
use dioxus_router::Link;

/// A course: its introduction and the lessons as linked headings, flowing
/// in columns.
#[component]
pub fn CoursePage(course: String) -> Element {
    let Some(c) = crate::course::course(&course) else {
        return rsx! { PageNotFound { segments: vec!["assem".into(), course] } };
    };
    // The version for the OS the backend runs on; Linux until it answers.
    let os = use_host(c.slug).map_or(Os::Linux, |h| h.0);
    rsx! {
        div { class: "flex flex-col gap-4",
            div { class: "text-sm",
                Link { class: "link link-primary link-hover", to: Route::Assem {}, "Assem" }
                " / {c.title}"
            }
            h1 { class: "text-2xl font-semibold", "{c.title} assembly" }
            RichText { text: c.intro(os) }
            ToolsLine { arch: c.slug }
            div { class: "gap-8 md:columns-2 xl:columns-3",
                for (i , l) in c.lessons.iter().enumerate() {
                    div { key: "{l.slug}", class: "mb-4 break-inside-avoid rounded-box border border-base-300 bg-base-100 p-4",
                        h2 { class: "text-lg font-semibold",
                            Link {
                                class: "link link-primary link-hover",
                                to: Route::LessonPage { course: c.slug.to_string(), lesson: l.slug.to_string() },
                                "{i + 1}. {l.title}"
                            }
                        }
                        p { class: "mt-1 text-sm leading-relaxed text-base-content/80", "{l.version(os).summary}" }
                    }
                }
            }
        }
    }
}
