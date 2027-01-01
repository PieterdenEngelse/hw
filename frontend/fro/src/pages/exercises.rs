//! /exercises: every lesson's exercise, both courses, a tile each;
//! /exercises/:course (the header's Exercises menu): one course's groups
//! (Start); /exercises/:course/:group: that group's lesson tiles. A tile's title opens the lesson, where the exercise sits
//! beside the example with Run and Show solution.
use crate::app::Route;
use crate::components::{Tile, TileGrid, NOTE_CLASS};
use crate::course::{self, Os};
use crate::pages::lesson::use_host;
use crate::pages::PageNotFound;
use dioxus::prelude::*;
use dioxus_router::Link;

const INTRO: &str = "Every lesson ends with an exercise: a small program to write yourself. A tile's title opens its lesson; there the exercise stands next to the example, in an editor with Run, which assembles, links and runs it on this computer and checks the result, and Show solution.";

#[component]
pub fn ExercisesPage() -> Element {
    rsx! {
        div { class: "flex flex-col gap-4",
            h1 { class: "text-2xl font-semibold", "Exercises" }
            p { class: NOTE_CLASS, "{INTRO}" }
            for c in course::COURSES.iter() {
                section { key: "{c.slug}", class: "flex flex-col gap-3",
                    h2 { class: "text-xl font-semibold",
                        Link {
                            class: "link link-primary link-hover",
                            to: Route::ExercisesCoursePage { course: c.slug.to_string() },
                            "{c.title}"
                        }
                    }
                    CourseExercises { slug: c.slug }
                }
            }
        }
    }
}

/// A group of a course's exercises: a tile on /exercises/:course, whose
/// title opens /exercises/:course/:group with the lesson tiles.
struct Group {
    slug: &'static str,
    title: &'static str,
    summary: &'static str,
    info: &'static str,
    /// The courses that show it; empty for every course.
    courses: &'static [&'static str],
    /// Whether its page holds the lesson exercise tiles.
    lessons: bool,
}

impl Group {
    fn in_course(&self, slug: &str) -> bool {
        self.courses.is_empty() || self.courses.contains(&slug)
    }
}

const GROUPS: [Group; 2] = [
    Group {
        slug: "start",
        title: "Start",
        summary: "The exercises of the course's lessons, one per lesson, in lesson order.",
        info: "The exercises that go with the course's lessons, a tile each. A tile's title opens its lesson, where the exercise stands next to the example, in an editor with Run and Show solution.",
        courses: &[],
        lessons: true,
    },
    Group {
        slug: "laurie",
        title: "Laurie",
        summary: "Arm 32-bit programs from terminal sessions, explained line by line.",
        info: "A group of Arm exercises: terminal sessions with small 32-bit Arm programs, each explained in full - the instructions, the system calls, the tools and their errors - with things to try.",
        courses: &["arm"],
        lessons: false,
    },
];

/// /exercises/:course, from the header's Exercises menu: a tile per group
/// of the course's exercises.
#[component]
pub fn ExercisesCoursePage(course: String) -> Element {
    let Some(c) = course::course(&course) else {
        return rsx! { PageNotFound { segments: vec!["exercises".into(), course] } };
    };
    rsx! {
        div { class: "flex flex-col gap-4",
            div { class: "text-sm",
                Link { class: "link link-primary link-hover", to: Route::ExercisesPage {}, "Exercises" }
                " / {c.title}"
            }
            h1 { class: "text-2xl font-semibold", "{c.title} exercises" }
            p { class: NOTE_CLASS,
                "{INTRO} The lessons themselves are on the "
                Link {
                    class: "link link-primary link-hover",
                    to: Route::CoursePage { course: c.slug.to_string() },
                    "{c.title} course page"
                }
                "."
            }
            TileGrid {
                for g in GROUPS.iter().filter(|g| g.in_course(c.slug)) {
                    Tile {
                        key: "{g.slug}",
                        title: g.title.to_string(),
                        info: g.info.to_string(),
                        to: Route::ExercisesGroupPage { course: c.slug.to_string(), group: g.slug.to_string() },
                        p { class: NOTE_CLASS, "{g.summary}" }
                    }
                }
            }
        }
    }
}

/// /exercises/:course/:group: the lesson tiles of one group.
#[component]
pub fn ExercisesGroupPage(course: String, group: String) -> Element {
    let (Some(c), Some(g)) = (
        course::course(&course),
        GROUPS
            .iter()
            .find(|g| g.slug == group && g.in_course(&course)),
    ) else {
        return rsx! { PageNotFound { segments: vec!["exercises".into(), course, group] } };
    };
    rsx! {
        div { class: "flex flex-col gap-4",
            div { class: "text-sm",
                Link { class: "link link-primary link-hover", to: Route::ExercisesPage {}, "Exercises" }
                " / "
                Link {
                    class: "link link-primary link-hover",
                    to: Route::ExercisesCoursePage { course: c.slug.to_string() },
                    "{c.title}"
                }
                " / {g.title}"
            }
            h1 { class: "text-2xl font-semibold", "{c.title} exercises: {g.title}" }
            p { class: NOTE_CLASS, "{g.summary}" }
            if g.lessons {
                CourseExercises { slug: c.slug }
            }
            if g.slug == "laurie" {
                crate::pages::laurie::LaurieTiles { course: c.slug }
            }
        }
    }
}

/// A tile per lesson of one course, with that lesson's task.
#[component]
fn CourseExercises(slug: &'static str) -> Element {
    let Some(c) = course::course(slug) else {
        return rsx! {};
    };
    // The course asks the backend which OS it runs on: the tasks shown are
    // that version's, Linux until it answers.
    let os = use_host(c.slug).map_or(Os::Linux, |h| h.0);
    rsx! {
        TileGrid {
            for (i , l) in c.lessons.iter().enumerate() {
                {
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
