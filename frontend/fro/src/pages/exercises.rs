//! /exercises, from the header: every lesson's exercise, both courses, a
//! tile each. A tile's title opens the lesson, where the exercise sits
//! beside the example with Run and Show solution.
use crate::app::Route;
use crate::components::{Tile, TileGrid, NOTE_CLASS};
use crate::course::{self, Os};
use crate::pages::lesson::use_host;
use dioxus::prelude::*;
use dioxus_router::Link;

const INTRO: &str = "Every lesson ends with an exercise: a small program to write yourself. A tile's title opens its lesson; there the exercise stands next to the example, in an editor with Run, which assembles, links and runs it on this computer and checks the result, and Show solution.";

#[component]
pub fn ExercisesPage() -> Element {
    // Each course asks the backend which OS it runs on: the tasks shown are
    // that version's, Linux until it answers.
    let arm = use_host("arm").map_or(Os::Linux, |h| h.0);
    let intel = use_host("intel").map_or(Os::Linux, |h| h.0);
    rsx! {
        div { class: "flex flex-col gap-4",
            h1 { class: "text-2xl font-semibold", "Exercises" }
            p { class: NOTE_CLASS, "{INTRO}" }
            for c in course::COURSES.iter() {
                section { key: "{c.slug}", class: "flex flex-col gap-3",
                    h2 { class: "text-xl font-semibold",
                        Link {
                            class: "link link-primary link-hover",
                            to: Route::CoursePage { course: c.slug.to_string() },
                            "{c.title}"
                        }
                    }
                    TileGrid {
                        for (i , l) in c.lessons.iter().enumerate() {
                            {
                                let os = if c.slug == "arm" { arm } else { intel };
                                let task = l.version(os).task;
                                let info = format!(
                                    "The exercise of {} lesson {}, {}: {}\n\nThe lesson explains what it needs. Its title opens the lesson, where the exercise sits beside the example, with Run and Show solution.",
                                    c.title,
                                    i + 1,
                                    l.title,
                                    crate::components::plain(task),
                                );
                                rsx! {
                                    Tile {
                                        key: "{l.slug}",
                                        title: format!("{}. {}", i + 1, l.title),
                                        info,
                                        to: Route::LessonPage { course: c.slug.to_string(), lesson: l.slug.to_string() },
                                        p { class: NOTE_CLASS, "{crate::components::plain(task)}" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
