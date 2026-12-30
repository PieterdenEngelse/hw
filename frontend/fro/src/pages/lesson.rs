use crate::app::Route;
use crate::components::{CodeRunner, InfoButton, RichText};
use crate::course;
use crate::pages::PageNotFound;
use dioxus::prelude::*;
use dioxus_router::Link;

/// One lesson: the text in columns, then the example and the exercise side
/// by side, each editable and runnable.
#[component]
pub fn LessonPage(course: String, lesson: String) -> Element {
    let found = course::course(&course).and_then(|c| c.lesson(&lesson).map(|l| (c, l)));
    let Some((c, (i, l))) = found else {
        return rsx! { PageNotFound { segments: vec!["assem".into(), course, lesson] } };
    };
    let prev = i.checked_sub(1).map(|p| &c.lessons[p]);
    let next = c.lessons.get(i + 1);
    let link = |slug: &str| Route::LessonPage {
        course: c.slug.to_string(),
        lesson: slug.to_string(),
    };

    rsx! {
        div { class: "flex flex-col gap-4",
            div { class: "text-sm",
                Link { class: "link link-primary link-hover", to: Route::Assem {}, "Assem" }
                " / "
                Link { class: "link link-primary link-hover", to: Route::CoursePage { course: c.slug.to_string() }, "{c.title}" }
                " / lesson {i + 1} of {c.lessons.len()}"
            }
            h1 { class: "text-2xl font-semibold", "{i + 1}. {l.title}" }
            div { class: "gap-8 md:columns-2 xl:columns-3",
                for s in l.sections {
                    section { key: "{s.heading}", class: "mb-4 break-inside-avoid",
                        h2 { class: "mb-1 text-lg font-semibold", "{s.heading}" }
                        RichText { text: s.body, class: "mb-2" }
                    }
                }
            }
            div { class: "grid grid-cols-1 gap-4 xl:grid-cols-2",
                div { class: "flex flex-col gap-2 rounded-box border border-base-300 bg-base-100 p-4",
                    h2 { class: "text-lg font-semibold", "Example" }
                    p { class: "text-sm leading-relaxed text-base-content/80", "Run it, then change it and run it again." }
                    CodeRunner {
                        arch: c.slug,
                        initial: course::shown(l.example),
                        expect: None,
                    }
                }
                div { class: "flex flex-col gap-2 rounded-box border border-base-300 bg-base-100 p-4",
                    div { class: "flex items-center justify-between gap-3",
                        h2 { class: "text-lg font-semibold", "Exercise" }
                        if i == 0 {
                            RunInfo { course: c.slug }
                        }
                    }
                    p { class: "text-sm leading-relaxed", "{l.task}" }
                    CodeRunner {
                        arch: c.slug,
                        initial: course::shown(l.starter),
                        expect: course::expect(l.solution),
                        solution: course::shown(l.solution),
                    }
                }
            }
            div { class: "flex justify-between gap-4 text-sm",
                if let Some(p) = prev {
                    Link { class: "link link-primary link-hover", to: link(p.slug), "← {p.title}" }
                } else {
                    span {}
                }
                if let Some(n) = next {
                    Link { class: "link link-primary link-hover", to: link(n.slug), "{n.title} →" }
                }
            }
        }
    }
}

/// Where and how to run a program: here with Run, or on one's own computer
/// with the course's `run` commands. On the first lesson's exercise only.
#[component]
fn RunInfo(course: &'static str) -> Element {
    let Some(c) = course::course(course) else {
        return rsx! {};
    };
    let r = &c.run;
    rsx! {
        InfoButton { title: "Running this program", wide: true,
            div { class: "gap-8 lg:columns-2",
                section { class: "mb-4 break-inside-avoid",
                    h3 { class: "mb-1 font-semibold", "Here, with Run" }
                    RichText {
                        class: "mb-2 text-base-content/80",
                        text: "Edit the code in the box and press Run. The app assembles it ([[as]]), links it ([[ld]]) and runs it on the computer the app runs on, then shows each step's messages, the output and the exit code. When the exit code is right, the exercise is solved.\n\nThe program runs in a sandbox (bubblewrap): it cannot see your files or the network, and it is stopped after 5 seconds.",
                    }
                }
                section { class: "mb-4 break-inside-avoid",
                    h3 { class: "mb-1 font-semibold", "On your own computer" }
                    RichText { class: "mb-2 text-base-content/80", text: "Save the code as `first.s`, then in a terminal:" }
                    pre { class: "mb-2 rounded bg-base-200 p-2 font-mono text-xs",
                        for (k , step) in r.steps.iter().enumerate() {
                            div { key: "{k}", "{step}" }
                        }
                    }
                    RichText { class: "mb-2 text-base-content/80", text: r.note }
                }
            }
            h3 { class: "mb-1 font-semibold", "What to install" }
            table { class: "table table-sm",
                tbody {
                    for (os , what) in r.install.iter() {
                        tr { key: "{os}",
                            td { class: "align-top text-sm font-semibold whitespace-nowrap", "{os}" }
                            td { RichText { text: *what } }
                        }
                    }
                }
            }
        }
    }
}
