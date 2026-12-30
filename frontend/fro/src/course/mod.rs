//! The two assembly courses: lesson texts here and in intel.rs / arm.rs,
//! the programs in files/<course>/ - NN-slug.s (the example),
//! NN-slug.ex.s (the exercise's starting point) and NN-slug.sol.s (its
//! solution). backend/tests/courses.rs assembles and runs every file and
//! checks the `expect-exit` / `expect-out` header, so a program shown here
//! is known to work.

mod arm;
mod intel;
pub mod regs;
pub mod sec_terms;
pub mod terms;

/// One part of a lesson's text. `body` is split into paragraphs on a blank
/// line; `backticks` mark code.
pub struct Section {
    pub heading: &'static str,
    pub body: &'static str,
}

pub struct Lesson {
    pub slug: &'static str,
    pub title: &'static str,
    /// One line for the course's lesson list.
    pub summary: &'static str,
    pub sections: &'static [Section],
    pub example: &'static str,
    pub task: &'static str,
    pub starter: &'static str,
    pub solution: &'static str,
}

pub struct Course {
    /// "intel" or "arm": the route and the backend's /api/run/{arch}.
    pub slug: &'static str,
    pub title: &'static str,
    pub intro: &'static str,
    /// One line on the course's tile on the Assem page: what it is.
    pub summary: &'static str,
    pub lessons: &'static [Lesson],
    /// How to run a program outside this app: the first lesson's exercise
    /// info button.
    pub run: RunHelp,
}

/// Running a course program on one's own computer. `steps` are shell
/// commands for `first.s`; `install` is (platform, packages) per row.
pub struct RunHelp {
    pub steps: &'static [&'static str],
    pub note: &'static str,
    pub install: &'static [(&'static str, &'static str)],
}

pub static COURSES: [&Course; 2] = [&arm::COURSE, &intel::COURSE];

pub fn course(slug: &str) -> Option<&'static Course> {
    COURSES.iter().copied().find(|c| c.slug == slug)
}

impl Course {
    pub fn lesson(&self, slug: &str) -> Option<(usize, &'static Lesson)> {
        self.lessons
            .iter()
            .enumerate()
            .find(|(_, l)| l.slug == slug)
    }
}

/// What a program should do, from its header comments.
#[derive(Clone, Debug, PartialEq)]
pub struct Expect {
    pub exit: Option<i32>,
    pub out: Option<String>,
}

pub fn expect(src: &str) -> Option<Expect> {
    let header = |key: &str| -> Option<String> {
        let start = src.find(&format!("/* {key}: "))? + key.len() + 5;
        let end = src[start..].find(" */")? + start;
        Some(src[start..end].replace("\\n", "\n"))
    };
    let e = Expect {
        exit: header("expect-exit").and_then(|v| v.parse().ok()),
        out: header("expect-out"),
    };
    (e.exit.is_some() || e.out.is_some()).then_some(e)
}

/// A program without its `expect-` header lines: what the learner sees.
pub fn shown(src: &str) -> String {
    src.lines()
        .filter(|l| !l.trim_start().starts_with("/* expect-"))
        .collect::<Vec<_>>()
        .join("\n")
        + "\n"
}
