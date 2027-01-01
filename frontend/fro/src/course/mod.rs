//! The two assembly courses: lesson texts here and in intel.rs / arm.rs,
//! the programs in files/<course>/ - NN-slug.s (the example),
//! NN-slug.ex.s (the exercise's starting point) and NN-slug.sol.s (its
//! solution). backend/tests/courses.rs assembles and runs every file and
//! checks the `expect-exit` / `expect-out` header, so a program shown here
//! is known to work.
//!
//! Every lesson comes in two versions: Linux (system calls) and Windows
//! (calls into kernel32.dll), the Windows programs in files/<course>/windows/
//! with the same names. A lesson page shows the version for the OS the
//! backend runs on, with a switch to read the other.

mod arm;
pub mod arm32_terms;
pub mod gas_terms;
mod intel;
pub mod laurie_terms;
pub mod regs;
pub mod sec_terms;
pub mod terms;

/// One part of a lesson's text. `body` is split into paragraphs on a blank
/// line; `backticks` mark code.
pub struct Section {
    pub heading: &'static str,
    pub body: &'static str,
}

/// The operating system a lesson's version is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Os {
    Linux,
    Windows,
}

impl Os {
    /// The backend's `os` field: "windows" or "linux".
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "linux" => Some(Self::Linux),
            "windows" => Some(Self::Windows),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Linux => "Linux",
            Self::Windows => "Windows",
        }
    }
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
    pub windows: WinLesson,
}

/// A lesson's Windows version. `None` fields are the same as on Linux.
pub struct WinLesson {
    pub summary: Option<&'static str>,
    /// All of the lesson's sections, when any differs from Linux.
    pub sections: Option<&'static [Section]>,
    pub task: Option<&'static str>,
    pub example: &'static str,
    pub starter: &'static str,
    pub solution: &'static str,
}

/// One version of a lesson, for one OS.
pub struct Version {
    pub summary: &'static str,
    pub sections: &'static [Section],
    pub task: &'static str,
    pub example: &'static str,
    pub starter: &'static str,
    pub solution: &'static str,
}

impl Lesson {
    pub fn version(&self, os: Os) -> Version {
        match os {
            Os::Linux => Version {
                summary: self.summary,
                sections: self.sections,
                task: self.task,
                example: self.example,
                starter: self.starter,
                solution: self.solution,
            },
            Os::Windows => {
                let w = &self.windows;
                Version {
                    summary: w.summary.unwrap_or(self.summary),
                    sections: w.sections.unwrap_or(self.sections),
                    task: w.task.unwrap_or(self.task),
                    example: w.example,
                    starter: w.starter,
                    solution: w.solution,
                }
            }
        }
    }
}

pub struct Course {
    /// "intel" or "arm": the route and the backend's /api/run/{arch}.
    pub slug: &'static str,
    pub title: &'static str,
    /// The course page's introduction, for Linux.
    pub intro: &'static str,
    /// One line on the course's tile on the Assem page: what it is, for
    /// both systems.
    pub summary: &'static str,
    pub lessons: &'static [Lesson],
    /// How to run a program outside this app, on Linux: the first lesson's
    /// exercise info button.
    pub run: RunHelp,
    pub windows: WinCourse,
}

/// The course's Windows introduction and run help.
pub struct WinCourse {
    pub intro: &'static str,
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
    pub fn intro(&self, os: Os) -> &'static str {
        match os {
            Os::Linux => self.intro,
            Os::Windows => self.windows.intro,
        }
    }

    pub fn run_help(&self, os: Os) -> &RunHelp {
        match os {
            Os::Linux => &self.run,
            Os::Windows => &self.windows.run,
        }
    }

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
