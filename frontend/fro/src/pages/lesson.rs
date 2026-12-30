use crate::api;
use crate::app::Route;
use crate::components::{CodeRunner, InfoButton, RichText, NOTE_CLASS};
use crate::course::{self, Os};
use crate::pages::PageNotFound;
use dioxus::prelude::*;
use dioxus_router::Link;

/// The OS the backend runs on - whose programs Run can run - and what
/// guards a run there; None while loading or when the backend does not
/// answer (Run then reports that itself).
pub fn use_host(arch: &'static str) -> Option<(Os, Option<String>)> {
    let tools = use_resource(move || api::run_tools(arch));
    let t = tools.read();
    match &*t {
        Some(Ok(t)) => {
            t.os.as_deref()
                .and_then(Os::parse)
                .map(|os| (os, t.isolation.clone()))
        }
        _ => None,
    }
}

/// One lesson: the text in columns, then the example and the exercise side
/// by side, each editable and runnable.
#[component]
pub fn LessonPage(course: String, lesson: String) -> Element {
    let found = course::course(&course).and_then(|c| c.lesson(&lesson).map(|l| (c, l)));
    let Some((c, (i, l))) = found else {
        return rsx! { PageNotFound { segments: vec!["assem".into(), course, lesson] } };
    };
    let host = use_host(c.slug);
    // The reader's choice of version, kept from lesson to lesson.
    let mut chosen = use_signal(|| None::<Os>);
    let view = chosen().or(host.as_ref().map(|h| h.0)).unwrap_or(Os::Linux);
    let v = l.version(view);
    let blocked = host.as_ref().filter(|h| h.0 != view).map(|h| {
        format!(
            "This is the {} version; the app runs on {}, so Run works for the {} version only.",
            view.name(),
            h.0.name(),
            h.0.name()
        )
    });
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
            div { class: "flex flex-wrap items-center gap-3",
                div { class: "join",
                    for os in [Os::Linux, Os::Windows] {
                        button {
                            key: "{os.name()}",
                            class: if view == os { "btn btn-sm join-item btn-active" } else { "btn btn-sm join-item" },
                            onclick: move |_| chosen.set(Some(os)),
                            "{os.name()}"
                        }
                    }
                }
                match host.as_ref() {
                    Some((h, _)) if *h == view => rsx! {
                        p { class: NOTE_CLASS, "The {view.name()} version: the app runs on {h.name()}, so Run runs it here." }
                    },
                    Some((h, _)) => rsx! {
                        p { class: NOTE_CLASS, "The {view.name()} version, to read: the app runs on {h.name()}, so Run works for the {h.name()} version." }
                    },
                    None => rsx! {
                        p { class: NOTE_CLASS, "The {view.name()} version." }
                    },
                }
            }
            div { class: "gap-8 md:columns-2 xl:columns-3",
                for s in v.sections {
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
                        initial: course::shown(v.example),
                        expect: None,
                        blocked: blocked.clone(),
                    }
                }
                div { class: "flex flex-col gap-2 rounded-box border border-base-300 bg-base-100 p-4",
                    div { class: "flex items-center justify-between gap-3",
                        h2 { class: "text-lg font-semibold", "Exercise" }
                        if i == 0 {
                            RunInfo { course: c.slug, os: view, isolation: host.as_ref().and_then(|h| h.1.clone()) }
                        }
                    }
                    p { class: "text-sm leading-relaxed", "{v.task}" }
                    CodeRunner {
                        arch: c.slug,
                        initial: course::shown(v.starter),
                        expect: course::expect(v.solution),
                        solution: course::shown(v.solution),
                        blocked,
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
fn RunInfo(course: &'static str, os: Os, isolation: Option<String>) -> Element {
    let Some(c) = course::course(course) else {
        return rsx! {};
    };
    let r = c.run_help(os);
    let here = match os {
        Os::Linux => "Edit the code in the box and press Run. The app assembles it ([[as]]), links it ([[ld]]) and runs it on the computer the app runs on, then shows each step's messages, the output and the exit code. When the exit code is right, the exercise is solved.\n\nOn Linux the program runs in a sandbox (bubblewrap): it cannot see your files or the network, and it is stopped after 5 seconds.",
        Os::Windows => "Edit the code in the box and press Run. The app assembles it ([[as]]), makes the import library for `kernel32.dll` and links it ([[ld]]) into an `.exe`, runs it on the computer the app runs on, then shows each step's messages, the output and the exit code. When the exit code is right, the exercise is solved.\n\nWindows has no sandbox like Linux's bubblewrap. The program runs in a job object: stopped after 5 seconds, limited to 256 MiB and to one process - but it can read your files. That is why the app runs exercises on Windows only once the setting `HW_APP_SANDBOX=0` says that is accepted.",
    };
    let off = isolation.as_deref() == Some("none");
    rsx! {
        InfoButton { title: "Running this program", wide: true,
            div { class: "gap-8 lg:columns-2",
                section { class: "mb-4 break-inside-avoid",
                    h3 { class: "mb-1 font-semibold", "Here, with Run" }
                    RichText { class: "mb-2 text-base-content/80", text: here }
                    if off {
                        p { class: "mb-2 text-sm text-warning", "On this machine the sandbox is switched off (HW_APP_SANDBOX=0): programs run without bubblewrap." }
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
